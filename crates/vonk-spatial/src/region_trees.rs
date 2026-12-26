//! Fixed-root subdivisions and closed bounds for mutable box hierarchies.
//!
//! A box that straddles a split can stay in the parent. Queries must consider
//! entries at every visited level, including when a query touches a split
//! plane.

use crate::SpatialError;
use std::array::from_fn;
use std::collections::{HashMap, hash_map::Entry};
use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Envelope<const D: usize> {
    pub(crate) lo: [f32; D],
    pub(crate) hi: [f32; D],
}

impl<const D: usize> Envelope<D> {
    /// Returns the smallest envelope containing both closed boxes.
    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            lo: from_fn(|i| self.lo[i].min(other.lo[i])),
            hi: from_fn(|i| self.hi[i].max(other.hi[i])),
        }
    }

    /// Widens each side length for computing envelope measures.
    pub(crate) fn lengths(self) -> [f64; D] {
        from_fn(|i| f64::from(self.hi[i]) - f64::from(self.lo[i]))
    }

    /// Tests containment on every axis, including coincident boundaries.
    pub(crate) fn encloses(self, other: Self) -> bool {
        (0..D).all(|i| self.lo[i] <= other.lo[i] && self.hi[i] >= other.hi[i])
    }

    /// Tests for a shared point, including face and corner contact.
    pub(crate) fn overlaps(self, other: Self) -> bool {
        (0..D).all(|i| self.lo[i] <= other.hi[i] && self.hi[i] >= other.lo[i])
    }

    /// Computes the splitting coordinates between opposite envelope corners.
    fn midpoint(self) -> [f32; D] {
        from_fn(|i| f64::from(self.lo[i]).midpoint(f64::from(self.hi[i])) as f32)
    }

    /// Selects one subregion using one low-or-high bit per axis.
    fn child(self, mid: [f32; D], index: usize) -> Self {
        let low = |i: usize| index & (1 << i) == 0;
        Self {
            lo: from_fn(|i| if low(i) { self.lo[i] } else { mid[i] }),
            hi: from_fn(|i| if low(i) { mid[i] } else { self.hi[i] }),
        }
    }

    /// Returns a child index only when the box belongs entirely to that child.
    fn owner(self, mid: [f32; D]) -> Option<usize> {
        let mut index = 0;
        for (i, split) in mid.into_iter().enumerate() {
            if self.lo[i] >= split {
                index |= 1 << i;
            } else if self.hi[i] > split {
                return None;
            }
        }
        Some(index)
    }
}

#[derive(Clone, Debug)]
struct Region<const D: usize> {
    bounds: Envelope<D>,
    ids: Vec<u64>,
    children: Vec<Self>,
}

impl<const D: usize> Region<D> {
    /// Creates an empty leaf covering the supplied region.
    fn new(bounds: Envelope<D>) -> Self {
        Self {
            bounds,
            ids: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Places an object in its owning subregion or retains it where it straddles a split.
    fn insert(
        &mut self,
        id: u64,
        entries: &HashMap<u64, Envelope<D>>,
        capacity: usize,
        remaining: usize,
    ) {
        debug_assert!(self.bounds.encloses(entries[&id]));
        let mid = self.bounds.midpoint();
        if self.children.is_empty() {
            self.ids.push(id);
            if self.ids.len() <= capacity
                || remaining == 0
                || (0..D).any(|i| mid[i] <= self.bounds.lo[i] || mid[i] >= self.bounds.hi[i])
            {
                return;
            }
            self.children = Vec::from_fn(1 << D, |i| Self::new(self.bounds.child(mid, i)));
            self.ids.retain(|&old| {
                if let Some(i) = entries[&old].owner(mid) {
                    self.children[i].insert(old, entries, capacity, remaining - 1);
                    false
                } else {
                    true
                }
            });
        } else if let Some(i) = entries[&id].owner(mid) {
            self.children[i].insert(id, entries, capacity, remaining - 1);
        } else {
            self.ids.push(id);
        }
    }

    /// Erases an object from the owning region using its stored bounds.
    fn remove(&mut self, id: u64, bounds: Envelope<D>, capacity: usize) {
        if !self.children.is_empty()
            && let Some(i) = bounds.owner(self.bounds.midpoint())
        {
            self.children[i].remove(id, bounds, capacity);
        } else {
            let i = self
                .ids
                .iter()
                .position(|&x| x == id)
                .expect("ID in its owning region");
            self.ids.swap_remove(i);
        }
        // A non-leaf child already contains more entries than the merge budget.
        if !self.children.is_empty()
            && self.children.iter().all(|c| c.children.is_empty())
            && self.ids.len() + self.children.iter().map(|c| c.ids.len()).sum::<usize>() <= capacity
        {
            self.ids.extend(
                std::mem::take(&mut self.children)
                    .into_iter()
                    .flat_map(|c| c.ids),
            );
        }
    }

    /// Visits candidate IDs from regions touching the query; callers test individual bounds.
    fn visit(&self, query: Envelope<D>, candidate: &mut impl FnMut(u64)) {
        if self.bounds.overlaps(query) {
            self.ids.iter().copied().for_each(&mut *candidate);
            for child in &self.children {
                child.visit(query, candidate);
            }
        }
    }

    /// Validates region ownership and returns the number of indexed entries below this node.
    fn check(&self, entries: &HashMap<u64, Envelope<D>>, capacity: usize, depth: usize) -> usize {
        let mid = self.bounds.midpoint();
        for id in &self.ids {
            debug_assert!(self.bounds.encloses(entries[id]));
            debug_assert!(self.children.is_empty() || entries[id].owner(mid).is_none());
        }
        let mut count = self.ids.len();
        if !self.children.is_empty() {
            debug_assert!(depth > 0);
            debug_assert_eq!(self.children.len(), 1 << D);
            for (i, child) in self.children.iter().enumerate() {
                debug_assert_eq!(child.bounds, self.bounds.child(mid, i));
                count += child.check(entries, capacity, depth - 1);
            }
            debug_assert!(count > capacity);
        }
        count
    }
}

macro_rules! region_tree {
    ($tree:ident, $aabb:ident, $point:ident, $d:literal, $description:literal) => {
        impl From<$aabb> for Envelope<$d> {
            /// Preserves both corners when converting a geometry box to the internal envelope.
            fn from(bounds: $aabb) -> Self {
                Self { lo: bounds.min().to_array(), hi: bounds.max().to_array() }
            }
        }

        impl From<Envelope<$d>> for $aabb {
            /// Reconstructs a validated geometry box from the stored envelope corners.
            fn from(bounds: Envelope<$d>) -> Self {
                Self::try_new($point::from_array(bounds.lo), $point::from_array(bounds.hi))
                    .expect("internal bounds have ordered finite endpoints")
            }
        }

        #[doc = $description]
        ///
        /// A box that crosses a split stays at the parent. A point on a split
        /// belongs to the high side. Queries include contacts from either side.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use vonk_geometry::", stringify!($aabb), ";")]
        #[doc = concat!("use vonk_math::", stringify!($point), ";")]
        #[doc = concat!("use vonk_spatial::{", stringify!($tree), ", SpatialError};")]
        #[doc = concat!("let root = ", stringify!($aabb), "::try_new(", stringify!($point), "::ORIGIN, ", stringify!($point), "::from_array([8.; ", stringify!($d), "])).ok_or(SpatialError::InvalidInput)?;")]
        #[doc = concat!("let mut tree = ", stringify!($tree), "::try_new(root, 4, 8)?;")]
        /// tree.insert(7, root)?;
        /// assert_eq!(tree.query_aabb(root), [7]);
        /// # Ok::<(), SpatialError>(())
        /// ```
        #[derive(Clone, Debug)]
        #[must_use]
        pub struct $tree {
            root: Region<$d>,
            entries: HashMap<u64, Envelope<$d>>,
            capacity: usize,
            max_depth: usize,
        }

        impl $tree {
            /// Creates an empty tree with a closed root and a leaf split threshold.
            ///
            /// Depth zero keeps all entries at the root. Leaves may exceed capacity
            /// at the depth limit or when a midpoint rounds to an endpoint.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::InvalidInput`] for zero capacity or a depth above 64.
            pub fn try_new(root: $aabb, capacity: usize, max_depth: usize) -> Result<Self, SpatialError> {
                if capacity == 0 || max_depth > 64 {
                    return Err(SpatialError::InvalidInput);
                }
                Ok(Self { root: Region::new(root.into()), entries: HashMap::new(), capacity, max_depth })
            }

            /// Returns the number of indexed IDs.
            pub fn len(&self) -> usize { self.entries.len() }

            /// Returns whether there are no indexed IDs.
            pub fn is_empty(&self) -> bool { self.entries.is_empty() }

            /// Returns the stored box, or `None` for an unknown ID.
            pub fn bounds(&self, id: u64) -> Option<$aabb> {
                self.entries.get(&id).copied().map(Into::into)
            }

            /// Adds a box wholly inside the root.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::DuplicateId`] for an existing ID or
            /// [`SpatialError::OutOfDomain`] if the box extends outside the root.
            pub fn insert(&mut self, id: u64, bounds: $aabb) -> Result<(), SpatialError> {
                let Entry::Vacant(slot) = self.entries.entry(id) else {
                    return Err(SpatialError::DuplicateId);
                };
                let bounds = bounds.into();
                if !self.root.bounds.encloses(bounds) {
                    return Err(SpatialError::OutOfDomain);
                }
                slot.insert(bounds);
                self.place(id);
                Ok(())
            }

            /// Replaces an indexed box, preserving the old box on failure.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::MissingId`] for an unknown ID or
            /// [`SpatialError::OutOfDomain`] if the box extends outside the root.
            pub fn update(&mut self, id: u64, bounds: $aabb) -> Result<(), SpatialError> {
                let old = self.entries.get_mut(&id).ok_or(SpatialError::MissingId)?;
                let bounds = bounds.into();
                if !self.root.bounds.encloses(bounds) {
                    return Err(SpatialError::OutOfDomain);
                }
                self.root.remove(id, *old, self.capacity);
                *old = bounds;
                self.place(id);
                Ok(())
            }

            /// Places an already registered ID using its current bounds and the tree's split limits.
            fn place(&mut self, id: u64) {
                self.root.insert(id, &self.entries, self.capacity, self.max_depth);
                debug_assert_eq!(self.root.check(&self.entries, self.capacity, self.max_depth), self.len());
            }

            /// Removes an ID and returns its last box.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::MissingId`] for an unknown ID.
            pub fn remove(&mut self, id: u64) -> Result<$aabb, SpatialError> {
                let bounds = self.entries.remove(&id).ok_or(SpatialError::MissingId)?;
                self.root.remove(id, bounds, self.capacity);
                debug_assert_eq!(self.root.check(&self.entries, self.capacity, self.max_depth), self.len());
                Ok(bounds.into())
            }

            /// Returns each ID whose box touches or overlaps `query` once, in arbitrary order.
            ///
            /// The query may extend outside the root. Test candidate shapes separately.
            pub fn query_aabb(&self, query: $aabb) -> Vec<u64> {
                let mut hits = Vec::new();
                self.root.visit(query.into(), &mut |id| {
                    if query.intersects(self.entries[&id].into()) {
                        hits.push(id);
                    }
                });
                hits
            }
        }
    };
}

region_tree!(
    QuadTree,
    Aabb2,
    Point2,
    2,
    "A fixed 2D box index with four-way subdivision."
);
region_tree!(
    Octree,
    Aabb3,
    Point3,
    3,
    "A fixed 3D box index with eight-way subdivision."
);
