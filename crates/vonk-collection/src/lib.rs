#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod aggregation;
mod grouping;
mod indexing;
mod selection;
mod sets;
mod uniqueness;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;

pub use selection::SelectionError;

/// Imports the iterator extension trait and selection errors.
pub mod prelude {
    pub use crate::{CollectionExt, SelectionError};
}

/// Extends owned and borrowed iterators with collection queries.
///
/// Key selectors borrow each item. Hash maps have unspecified key order.
/// See the [crate guide](crate) for allocation and complexity guarantees.
pub trait CollectionExt: Iterator + Sized {
    /// Groups items in encounter order within each key.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((0..5).group_by_key(|x| x % 2)[&0], [0, 2, 4]);
    /// ```
    fn group_by_key<K: Eq + Hash>(
        self,
        key: impl FnMut(&Self::Item) -> K,
    ) -> HashMap<K, Vec<Self::Item>> {
        grouping::groups(self, key)
    }

    /// Groups in encounter order with keys traversed in ascending order.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// let groups = (1..4).group_by_key_ordered(|x| x % 2);
    /// assert_eq!(groups.into_keys().collect::<Vec<_>>(), [0, 1]);
    /// ```
    fn group_by_key_ordered<K: Ord>(
        self,
        key: impl FnMut(&Self::Item) -> K,
    ) -> BTreeMap<K, Vec<Self::Item>> {
        grouping::ordered(self, key)
    }

    /// Counts items per key, saturating at `usize::MAX`.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..6).count_by(|x| x % 2)[&1], 3);
    /// ```
    fn count_by<K: Eq + Hash>(self, mut key: impl FnMut(&Self::Item) -> K) -> HashMap<K, usize> {
        grouping::counts(self.map(|item| key(&item)))
    }

    /// Counts equal items, saturating at `usize::MAX`.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!("apple".chars().frequencies()[&'p'], 2);
    /// ```
    fn frequencies(self) -> HashMap<Self::Item, usize>
    where
        Self::Item: Eq + Hash,
    {
        grouping::counts(self)
    }

    /// Indexes items by key, keeping the last item for each key.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((0..4).key_by(|x| x % 2)[&1], 3);
    /// ```
    fn key_by<K: Eq + Hash>(self, key: impl FnMut(&Self::Item) -> K) -> HashMap<K, Self::Item> {
        indexing::key_by(self, key)
    }

    /// Builds an index only when every key is unique.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((0..3).try_key_by(|x| x % 2), Err(0));
    /// ```
    ///
    /// # Errors
    /// Returns the first repeated key and stops consuming input.
    fn try_key_by<K: Eq + Hash>(
        self,
        key: impl FnMut(&Self::Item) -> K,
    ) -> Result<HashMap<K, Self::Item>, K> {
        indexing::checked(self, key)
    }

    /// Lazily yields the first occurrence of each value, cloning values for tracking.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!("pepper".chars().unique().collect::<String>(), "per");
    /// ```
    fn unique(self) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Eq + Hash + Clone,
    {
        self.unique_by(Clone::clone)
    }

    /// Lazily yields the first item for each key.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((3..8).unique_by(|x| x % 2).collect::<Vec<_>>(), [3, 4]);
    /// ```
    fn unique_by<K: Eq + Hash>(
        self,
        mut key: impl FnMut(&Self::Item) -> K,
    ) -> impl Iterator<Item = Self::Item> {
        let mut seen = HashSet::new();
        self.filter(move |item| seen.insert(key(item)))
    }

    /// Lazily yields each value on its second occurrence, retaining the first for tracking.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!("abbaaa".chars().duplicates().collect::<String>(), "ba");
    /// ```
    fn duplicates(self) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Eq + Hash,
    {
        let mut emitted = HashMap::new();
        self.filter_map(move |item| {
            if let Some(sent) = emitted.get_mut(&item) {
                return (!std::mem::replace(sent, true)).then_some(item);
            }
            emitted.insert(item, false);
            None
        })
    }

    /// Lazily yields the second item for each key, skipping later occurrences.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..8).duplicates_by(|x| x % 2).collect::<Vec<_>>(), [3, 4]);
    /// ```
    fn duplicates_by<K: Eq + Hash>(
        self,
        key: impl FnMut(&Self::Item) -> K,
    ) -> impl Iterator<Item = Self::Item> {
        uniqueness::seconds(self, key)
    }

    /// Stops at the first repeated value, retaining distinct items until then.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert!(!(0..3).chain([0]).all_unique());
    /// ```
    fn all_unique(mut self) -> bool
    where
        Self::Item: Eq + Hash,
    {
        let mut seen = HashSet::new();
        self.all(|item| seen.insert(item))
    }

    /// Stops at the first repeated key.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert!(!(0..5).all_unique_by(|x| x % 3));
    /// ```
    fn all_unique_by<K: Eq + Hash>(self, mut key: impl FnMut(&Self::Item) -> K) -> bool {
        self.map(|item| key(&item)).all_unique()
    }

    /// Returns the first item.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((7..).first_or_error(), Ok(7));
    /// ```
    ///
    /// # Errors
    /// Returns [`SelectionError::Empty`] if there are no items.
    fn first_or_error(mut self) -> Result<Self::Item, SelectionError> {
        self.next().ok_or(SelectionError::Empty)
    }

    /// Requires exactly one item, inspecting at most two.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!([42].into_iter().sole(), Ok(42));
    /// ```
    ///
    /// # Errors
    /// Returns [`SelectionError::Empty`] for zero or [`SelectionError::Multiple`] for more than one.
    fn sole(mut self) -> Result<Self::Item, SelectionError> {
        let item = self.by_ref().first_or_error()?;
        if self.next().is_some() {
            Err(SelectionError::Multiple)
        } else {
            Ok(item)
        }
    }

    /// Requires exactly one match, stopping at the second match.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((0..5).sole_where(|x| *x > 3), Ok(4));
    /// ```
    ///
    /// # Errors
    /// Returns [`SelectionError::Empty`] for zero or [`SelectionError::Multiple`] for multiple matches.
    fn sole_where(
        self,
        predicate: impl FnMut(&Self::Item) -> bool,
    ) -> Result<Self::Item, SelectionError> {
        self.filter(predicate).sole()
    }

    /// Checks the lower bound without reading past the requested count.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert!((0..).at_least(5));
    /// ```
    fn at_least(mut self, count: usize) -> bool {
        count == 0 || self.nth(count - 1).is_some()
    }

    /// Checks the upper bound, stopping at the first excess item.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert!(!(0..).at_most(5));
    /// ```
    fn at_most(mut self, count: usize) -> bool {
        self.nth(count).is_none()
    }

    /// Checks the exact count, stopping at the first excess item.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert!((1..4).exactly(3));
    /// ```
    fn exactly(mut self, count: usize) -> bool {
        self.by_ref().at_least(count) && self.next().is_none()
    }

    /// Yields distinct left values absent from the right, in left order.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..4).difference([2]).collect::<Vec<_>>(), [1, 3]);
    /// ```
    fn difference(
        self,
        other: impl IntoIterator<Item = Self::Item>,
    ) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Eq + Hash + Clone,
    {
        self.difference_by(other, Clone::clone)
    }

    /// Indexes right keys, then yields the first left item per absent key.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..6).difference_by([0], |x| x % 2).next(), Some(1));
    /// ```
    fn difference_by<K: Eq + Hash>(
        self,
        other: impl IntoIterator<Item = Self::Item>,
        key: impl FnMut(&Self::Item) -> K,
    ) -> impl Iterator<Item = Self::Item> {
        sets::difference(self, other, key)
    }

    /// Yields distinct shared values in left order.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..4).intersection([3, 1]).collect::<Vec<_>>(), [1, 3]);
    /// ```
    fn intersection(
        self,
        other: impl IntoIterator<Item = Self::Item>,
    ) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Eq + Hash,
    {
        let mut remaining = HashSet::new();
        for item in other {
            remaining.insert(item);
        }
        self.filter(move |item| remaining.remove(item))
    }

    /// Indexes right keys, then yields the first left item per shared key.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..5).intersection_by([6], |x| x % 2).next(), Some(2));
    /// ```
    fn intersection_by<K: Eq + Hash>(
        self,
        other: impl IntoIterator<Item = Self::Item>,
        key: impl FnMut(&Self::Item) -> K,
    ) -> impl Iterator<Item = Self::Item> {
        sets::intersection(self, other, key)
    }

    /// Lazily yields distinct values in first-seen order across both inputs.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..3).union([2, 4]).collect::<Vec<_>>(), [1, 2, 4]);
    /// ```
    fn union(self, other: impl IntoIterator<Item = Self::Item>) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Eq + Hash + Clone,
    {
        self.chain(other).unique()
    }

    /// Yields values exclusive to one side, left first, preserving first occurrences.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..3).symmetric_difference([2, 4]).collect::<Vec<_>>(), [1, 4]);
    /// ```
    fn symmetric_difference(
        self,
        other: impl IntoIterator<Item = Self::Item>,
    ) -> impl Iterator<Item = Self::Item>
    where
        Self::Item: Eq + Hash + Clone,
    {
        sets::exclusive(self, other)
    }

    /// Returns all most frequent values in first-seen order, or an empty vector.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!("abba".chars().mode(), ['a', 'b']);
    /// ```
    fn mode(self) -> Vec<Self::Item>
    where
        Self::Item: Eq + Hash,
    {
        aggregation::modes(self)
    }

    /// Returns the lower middle item by rank, or `None` for empty input.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!([9, 1, 8, 3].into_iter().median(), Some(3));
    /// ```
    fn median(self) -> Option<Self::Item>
    where
        Self::Item: Ord,
    {
        aggregation::median(self)
    }

    /// Returns both extrema in one pass, cloning only a singleton.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!([3, 1, 2].into_iter().min_max(), Some((1, 3)));
    /// ```
    fn min_max(self) -> Option<(Self::Item, Self::Item)>
    where
        Self::Item: Ord + Clone,
    {
        aggregation::extrema(self)
    }

    /// Returns up to `k` items by descending key, preserving input order for ties.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..5).top_by(2, |x| *x), [4, 3]);
    /// ```
    fn top_by<K: Ord>(self, k: usize, mut key: impl FnMut(&Self::Item) -> K) -> Vec<Self::Item> {
        aggregation::rank(self, k, |item| std::cmp::Reverse(key(item)))
    }

    /// Returns up to `k` items by ascending key, preserving input order for ties.
    ///
    /// ```
    /// use vonk_collection::CollectionExt;
    /// assert_eq!((1..5).bottom_by(2, |x| *x), [1, 2]);
    /// ```
    fn bottom_by<K: Ord>(self, k: usize, key: impl FnMut(&Self::Item) -> K) -> Vec<Self::Item> {
        aggregation::rank(self, k, key)
    }
}

impl<I: Iterator> CollectionExt for I {}
