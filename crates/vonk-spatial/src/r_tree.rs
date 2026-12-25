//! Quadratic-split R-tree for boxes of mixed sizes.
//!
//! Use an R-tree when a fixed world boundary is inconvenient. Insertions can
//! split a node, while removals can merge the remaining hierarchy into a
//! smaller root.

use crate::SpatialError;
use crate::region_trees::Envelope;
use std::collections::{HashMap, hash_map::Entry as MapEntry};
use vonk_geometry::{Aabb2, Aabb3};

const CAPACITY: usize = 8;
const MIN_FILL: usize = 4;

/// A mutable 2D or 3D box index with all objects at the same leaf depth.
///
/// Each non-root node holds four to eight entries. Insertion minimizes area
/// or volume enlargement. Quadratic splits choose the pair with the greatest
/// wasted space, breaking ties in storage order. Deletion reinserts entries
/// from underfilled nodes at their original height.
///
/// # Examples
///
/// ```
/// use vonk_geometry::Aabb3;
/// use vonk_math::Point3;
/// use vonk_spatial::{RTree, SpatialError};
/// let mut tree = RTree::<3>::new();
/// let origin = Aabb3::try_new(Point3::ORIGIN, Point3::ORIGIN).ok_or(SpatialError::InvalidInput)?;
/// tree.insert(12, origin)?;
/// assert_eq!(tree.query_aabb(origin), [12]);
/// # Ok::<(), SpatialError>(())
/// ```
///
/// ```compile_fail,E0599
/// let tree = vonk_spatial::RTree::<1>::new();
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct RTree<const D: usize> {
    root: Node<D>,
    height: usize,
    objects: HashMap<u64, Envelope<D>>,
}

#[derive(Clone, Debug, Default)]
struct Node<const D: usize> {
    entries: Vec<Entry<D>>,
}

#[derive(Clone, Debug)]
struct Entry<const D: usize> {
    bounds: Envelope<D>,
    target: Target<D>,
}

#[derive(Clone, Debug)]
enum Target<const D: usize> {
    Object(u64),
    Child(Node<D>),
}

impl<const D: usize> Entry<D> {
    /// Wraps a child with the enclosing bounds used by its parent.
    fn branch(child: Node<D>) -> Self {
        Self {
            bounds: child.cover(),
            target: Target::Child(child),
        }
    }
}

/// Computes envelope area or volume for insertion and split decisions.
fn measure<const D: usize>(bounds: Envelope<D>) -> f64 {
    bounds.lengths().into_iter().product()
}

/// Returns the additional measure needed to enclose a second envelope.
fn enlargement<const D: usize>(current: Envelope<D>, added: Envelope<D>) -> f64 {
    measure(current.union(added)) - measure(current)
}

impl<const D: usize> Node<D> {
    /// Returns the enclosing bounds of a nonempty node.
    fn cover(&self) -> Envelope<D> {
        self.entries
            .iter()
            .map(|e| e.bounds)
            .reduce(Envelope::union)
            .expect("only a leaf root can be empty")
    }

    /// Inserts at the requested depth and returns the sibling if the node splits.
    fn insert(&mut self, entry: Entry<D>, levels: usize) -> Option<Self> {
        if levels == 0 {
            self.entries.push(entry);
        } else {
            let best = self
                .entries
                .iter_mut()
                .min_by(|a, b| {
                    enlargement(a.bounds, entry.bounds)
                        .total_cmp(&enlargement(b.bounds, entry.bounds))
                        .then_with(|| measure(a.bounds).total_cmp(&measure(b.bounds)))
                })
                .expect("internal nodes have children");
            let Target::Child(child) = &mut best.target else {
                unreachable!("only internal nodes are above the insertion level")
            };
            let sibling = child.insert(entry, levels - 1);
            best.bounds = child.cover();
            if let Some(other) = sibling {
                self.entries.push(Entry::branch(other));
            }
        }
        (self.entries.len() > CAPACITY).then(|| self.split())
    }

    /// Redistributes overflowing entries between this node and a new sibling.
    fn split(&mut self) -> Self {
        let mut pending = std::mem::take(&mut self.entries);
        let mut worst = f64::NEG_INFINITY;
        let mut seeds = (0, 1);
        for (i, a) in pending.iter().enumerate() {
            for (j, b) in pending.iter().enumerate().skip(i + 1) {
                let waste =
                    measure(a.bounds.union(b.bounds)) - measure(a.bounds) - measure(b.bounds);
                if waste > worst {
                    worst = waste;
                    seeds = (i, j);
                }
            }
        }
        let second = pending.remove(seeds.1);
        let first = pending.remove(seeds.0);
        let mut covers = [first.bounds, second.bounds];
        let mut groups = [vec![first], vec![second]];
        while !pending.is_empty() {
            if let Some(i) = groups
                .iter()
                .position(|g| g.len() + pending.len() == MIN_FILL)
            {
                groups[i].append(&mut pending);
                break;
            }
            let mut max_difference = f64::NEG_INFINITY;
            let mut next = 0;
            let mut destination = 0;
            for (i, entry) in pending.iter().enumerate() {
                let [a, b] = covers.map(|cover| enlargement(cover, entry.bounds));
                let difference = (a - b).abs();
                if difference > max_difference {
                    max_difference = difference;
                    next = i;
                    destination = usize::from(
                        a.total_cmp(&b)
                            .then_with(|| measure(covers[0]).total_cmp(&measure(covers[1])))
                            .then_with(|| groups[0].len().cmp(&groups[1].len()))
                            .is_gt(),
                    );
                }
            }
            let entry = pending.remove(next);
            covers[destination] = covers[destination].union(entry.bounds);
            groups[destination].push(entry);
        }
        let [left, right] = groups;
        self.entries = left;
        Self { entries: right }
    }

    /// Removes a matching object and collects orphan entries for reinsertion.
    fn detach(
        &mut self,
        id: u64,
        old: Envelope<D>,
        height: usize,
        orphans: &mut Vec<(usize, Self)>,
    ) -> bool {
        for i in 0..self.entries.len() {
            let entry = &mut self.entries[i];
            if !entry.bounds.encloses(old) {
                continue;
            }
            match &mut entry.target {
                Target::Object(key) if *key == id => {
                    self.entries.swap_remove(i);
                    return true;
                }
                Target::Object(_) => continue,
                Target::Child(child) => {
                    if !child.detach(id, old, height - 1, orphans) {
                        continue;
                    }
                    if child.entries.len() < MIN_FILL {
                        orphans.push((height - 1, std::mem::take(child)));
                        self.entries.swap_remove(i);
                    } else {
                        entry.bounds = child.cover();
                    }
                    return true;
                }
            }
        }
        false
    }

    /// Visits candidate objects in branches whose enclosing bounds overlap the query.
    fn visit(&self, query: Envelope<D>, candidate: &mut impl FnMut(u64, Envelope<D>)) {
        for entry in &self.entries {
            match &entry.target {
                Target::Object(id) => candidate(*id, entry.bounds),
                Target::Child(child) if entry.bounds.overlaps(query) => {
                    child.visit(query, candidate)
                }
                Target::Child(_) => {}
            }
        }
    }

    /// Checks occupancy, height and enclosing bounds against the object index.
    fn check(&self, objects: &HashMap<u64, Envelope<D>>, height: usize, root: bool) -> usize {
        let min = if !root {
            MIN_FILL
        } else if height == 0 {
            0
        } else {
            2
        };
        debug_assert!((min..=CAPACITY).contains(&self.entries.len()));
        let mut count = 0;
        for entry in &self.entries {
            match &entry.target {
                Target::Object(id) => {
                    debug_assert_eq!(height, 0);
                    debug_assert_eq!(objects.get(id), Some(&entry.bounds));
                    count += 1;
                }
                Target::Child(child) => {
                    debug_assert!(height > 0);
                    debug_assert_eq!(entry.bounds, child.cover());
                    count += child.check(objects, height - 1, false);
                }
            }
        }
        count
    }
}

impl<const D: usize> RTree<D> {
    /// Reinserts an entry at its original subtree height, splitting the root if needed.
    fn insert_at(&mut self, entry: Entry<D>, height: usize) {
        if let Some(right) = self.root.insert(entry, self.height - height) {
            let left = std::mem::take(&mut self.root);
            self.root.entries = vec![Entry::branch(left), Entry::branch(right)];
            self.height += 1;
        }
    }

    /// Removes an object's old entry and condenses underfilled branches.
    fn unlink(&mut self, id: u64, old: Envelope<D>) {
        let mut orphans = Vec::new();
        let removed = self.root.detach(id, old, self.height, &mut orphans);
        debug_assert!(removed);
        // Keep the original root until every detached subtree has a destination.
        for (height, node) in orphans.into_iter().rev() {
            for entry in node.entries {
                self.insert_at(entry, height);
            }
        }
        if self.height > 0 && self.root.entries.len() == 1 {
            let Target::Child(child) = self.root.entries.swap_remove(0).target else {
                unreachable!("internal root stores children")
            };
            self.root = child;
            self.height -= 1;
        }
    }

    /// Indexes the object bounds and inserts a corresponding leaf entry.
    fn place(&mut self, id: u64, bounds: Envelope<D>) {
        self.insert_at(
            Entry {
                bounds,
                target: Target::Object(id),
            },
            0,
        );
        debug_assert_eq!(
            self.root.check(&self.objects, self.height, true),
            self.objects.len()
        );
    }
}

macro_rules! r_tree {
    ($d:literal, $aabb:ident) => {
        impl Default for RTree<$d> {
            /// Creates an empty index with a leaf root and no registered objects.
            fn default() -> Self {
                Self::new()
            }
        }

        impl RTree<$d> {
            /// Creates an empty index with no fixed spatial domain.
            pub fn new() -> Self {
                Self {
                    root: Node::default(),
                    height: 0,
                    objects: HashMap::new(),
                }
            }

            /// Returns the number of indexed IDs.
            pub fn len(&self) -> usize {
                self.objects.len()
            }

            /// Returns whether there are no indexed IDs.
            pub fn is_empty(&self) -> bool {
                self.objects.is_empty()
            }

            /// Returns the last stored box, or `None` for an unknown ID.
            pub fn bounds(&self, id: u64) -> Option<$aabb> {
                self.objects.get(&id).copied().map(Into::into)
            }

            /// Adds a box with a caller-assigned ID.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::DuplicateId`] if the ID already exists.
            pub fn insert(&mut self, id: u64, bounds: $aabb) -> Result<(), SpatialError> {
                let MapEntry::Vacant(slot) = self.objects.entry(id) else {
                    return Err(SpatialError::DuplicateId);
                };
                let bounds = bounds.into();
                slot.insert(bounds);
                self.place(id, bounds);
                Ok(())
            }

            /// Replaces the indexed box by removing and reinserting its ID.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::MissingId`] for an unknown ID.
            pub fn update(&mut self, id: u64, bounds: $aabb) -> Result<(), SpatialError> {
                let slot = self.objects.get_mut(&id).ok_or(SpatialError::MissingId)?;
                let bounds = bounds.into();
                let old = std::mem::replace(slot, bounds);
                self.unlink(id, old);
                self.place(id, bounds);
                Ok(())
            }

            /// Removes an ID and returns its last box.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::MissingId`] for an unknown ID.
            pub fn remove(&mut self, id: u64) -> Result<$aabb, SpatialError> {
                let old = self.objects.remove(&id).ok_or(SpatialError::MissingId)?;
                self.unlink(id, old);
                debug_assert_eq!(
                    self.root.check(&self.objects, self.height, true),
                    self.len()
                );
                Ok(old.into())
            }

            /// Returns each ID whose box touches or overlaps `query` once, in arbitrary order.
            ///
            /// Test candidate shapes separately for exact contact.
            pub fn query_aabb(&self, query: $aabb) -> Vec<u64> {
                let mut hits = Vec::new();
                self.root.visit(query.into(), &mut |id, bounds| {
                    if query.intersects(bounds.into()) {
                        hits.push(id);
                    }
                });
                hits
            }
        }
    };
}
r_tree!(2, Aabb2);
r_tree!(3, Aabb3);
