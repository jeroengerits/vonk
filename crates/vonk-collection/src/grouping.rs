use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// Groups by key without reordering items within a group.
pub(super) fn groups<T, K: Hash + Eq>(
    items: impl Iterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> HashMap<K, Vec<T>> {
    let mut groups = HashMap::<K, Vec<T>>::new();
    for item in items {
        groups.entry(key(&item)).or_default().push(item);
    }
    groups
}

/// Groups by key in sorted key order, preserving input order within each group.
pub(super) fn ordered<T, K: Ord>(
    items: impl Iterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> BTreeMap<K, Vec<T>> {
    let mut groups = BTreeMap::<K, Vec<T>>::new();
    for item in items {
        groups.entry(key(&item)).or_default().push(item);
    }
    groups
}

/// Counts occurrences per distinct key, saturating at the largest representable count.
pub(super) fn counts<T: Eq + Hash>(keys: impl Iterator<Item = T>) -> HashMap<T, usize> {
    let mut counts = HashMap::<T, usize>::new();
    for key in keys {
        let count = counts.entry(key).or_default();
        *count = count.saturating_add(1);
    }
    counts
}
