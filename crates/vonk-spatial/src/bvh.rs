//! Static broad-phase searches on closed axis-aligned boxes.
//!
//! Store object IDs beside their enclosing boxes. For mesh picking, intersect
//! every candidate triangle and compare hit distances because traversal order
//! does not imply proximity.

use crate::SpatialError;
use crate::kd_tree::partition;
use std::array::from_fn;
use std::collections::HashMap;
use vonk_geometry::{Aabb2, Aabb3, Ray2, Ray3};
use vonk_math::{Point2, Point3, Scalar};

/// A packed bounding volume hierarchy for static 2D or 3D objects.
///
/// Queries match the indexed boxes. Test each candidate against its original
/// shape for an exact hit. Rebuild the hierarchy when the boxes change.
///
/// # Examples
///
/// ```
/// use vonk_geometry::Aabb3;
/// use vonk_math::Point3;
/// use vonk_spatial::{Bvh, SpatialError};
/// let p = Point3::ORIGIN;
/// let b = Aabb3::try_new(p, p).ok_or(SpatialError::InvalidInput)?;
/// let tree = Bvh::<3>::try_new(&[(17, b)])?;
/// assert_eq!(tree.query_aabb(b), [17]);
/// # Ok::<(), SpatialError>(())
/// ```
#[derive(Debug)]
pub struct Bvh<const D: usize> {
    nodes: Vec<Node<D>>,
    by_id: HashMap<u64, usize>,
}

#[derive(Debug)]
struct Node<const D: usize> {
    bounds: Bounds<D>,
    contents: Contents,
}

#[derive(Debug)]
enum Contents {
    Leaf(u64),
    Branch(usize, usize),
}

#[derive(Clone, Copy, Debug)]
struct Bounds<const D: usize> {
    min: [Scalar; D],
    max: [Scalar; D],
}

impl<const D: usize> Bounds<D> {
    /// Computes the box center in working precision for median partitioning.
    fn centroid(self) -> [f64; D] {
        from_fn(|i| (f64::from(self.min[i]) + f64::from(self.max[i])) * 0.5)
    }

    /// Returns the smallest axis-aligned envelope containing both inputs.
    fn union(self, other: Self) -> Self {
        Self {
            min: from_fn(|i| self.min[i].min(other.min[i])),
            max: from_fn(|i| self.max[i].max(other.max[i])),
        }
    }
}

impl<const D: usize> Bvh<D> {
    /// Builds a subtree from nonempty entries and returns its root index.
    fn build(&mut self, entries: &mut [(u64, Bounds<D>)]) -> usize {
        let node = if let [(id, bounds)] = entries {
            self.by_id.insert(*id, self.nodes.len());
            Node {
                bounds: *bounds,
                contents: Contents::Leaf(*id),
            }
        } else {
            partition(entries, |(id, b)| (b.centroid(), *id));
            let (left, right) = entries.split_at_mut(entries.len() / 2);
            let a = self.build(left);
            let b = self.build(right);
            let bounds = self.nodes[a].bounds.union(self.nodes[b].bounds);
            debug_assert!([a, b].iter().all(|&child| {
                (0..D).all(|i| {
                    bounds.min[i] <= self.nodes[child].bounds.min[i]
                        && bounds.max[i] >= self.nodes[child].bounds.max[i]
                })
            }));
            Node {
                bounds,
                contents: Contents::Branch(a, b),
            }
        };
        let index = self.nodes.len();
        self.nodes.push(node);
        index
    }

    /// Returns IDs of matching leaves; rejecting a parent prunes all descendants.
    fn query(&self, matches: impl Fn(Bounds<D>) -> bool) -> Vec<u64> {
        let mut ids = Vec::new();
        if let Some(root) = self.nodes.last() {
            self.visit(root, &matches, &mut ids);
        }
        ids
    }

    /// Appends matching leaf IDs beneath a node whose ancestors passed the predicate.
    fn visit(&self, node: &Node<D>, matches: &impl Fn(Bounds<D>) -> bool, ids: &mut Vec<u64>) {
        if !matches(node.bounds) {
            return;
        }
        match node.contents {
            Contents::Leaf(id) => ids.push(id),
            Contents::Branch(a, b) => {
                self.visit(&self.nodes[a], matches, ids);
                self.visit(&self.nodes[b], matches, ids);
            }
        }
    }
}

macro_rules! bvh {
    ($d:literal,$point:ident,$bounds:ident,$ray:ident) => {
        impl Bounds<$d> {
            /// Converts validated hierarchy endpoints into a geometry box for exact query tests.
            fn aabb(self) -> $bounds {
                $bounds::try_new($point::from_array(self.min), $point::from_array(self.max))
                    .expect("unions of valid boxes preserve finite ordered endpoints")
            }
        }

        impl Bvh<$d> {
            /// Copies the boxes and their IDs, accepting an empty slice.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::DuplicateId`] for repeated IDs or
            /// [`SpatialError::SizeOverflow`] if the packed nodes cannot be allocated.
            pub fn try_new(entries: &[(u64, $bounds)]) -> Result<Self, SpatialError> {
                let mut by_id = HashMap::with_capacity(entries.len());
                let mut leaves = Vec::with_capacity(entries.len());
                for &(id, b) in entries {
                    if by_id.insert(id, leaves.len()).is_some() {
                        return Err(SpatialError::DuplicateId);
                    }
                    leaves.push((
                        id,
                        Bounds {
                            min: b.min().to_array(),
                            max: b.max().to_array(),
                        },
                    ));
                }
                let mut tree = Self {
                    nodes: Vec::new(),
                    by_id,
                };
                if !leaves.is_empty() {
                    let size = leaves
                        .len()
                        .checked_mul(2)
                        .ok_or(SpatialError::SizeOverflow)?
                        - 1;
                    tree.nodes
                        .try_reserve_exact(size)
                        .map_err(|_| SpatialError::SizeOverflow)?;
                    tree.build(&mut leaves);
                    debug_assert_eq!(tree.nodes.len(), size);
                }
                Ok(tree)
            }

            /// Counts indexed boxes, including coincident boxes with distinct IDs.
            pub fn len(&self) -> usize {
                self.by_id.len()
            }

            /// Returns whether there are no indexed boxes.
            pub fn is_empty(&self) -> bool {
                self.by_id.is_empty()
            }

            /// Returns the original box, or `None` for an unknown ID.
            pub fn bounds(&self, id: u64) -> Option<$bounds> {
                Some(self.nodes[*self.by_id.get(&id)?].bounds.aabb())
            }

            /// Returns unordered IDs of boxes touching or overlapping the closed query box.
            pub fn query_aabb(&self, query: $bounds) -> Vec<u64> {
                self.query(|b| b.aabb().intersects(query))
            }

            /// Returns unordered IDs of boxes intersecting the forward ray.
            ///
            /// Includes tangencies, inside starts and hits beyond the range of
            /// [`Scalar`]. Test each candidate shape before selecting a closest hit.
            pub fn ray_candidates(&self, ray: $ray) -> Vec<u64> {
                self.query(|b| b.aabb().intersects_ray(ray))
            }
        }
    };
}
bvh!(2, Point2, Aabb2, Ray2);
bvh!(3, Point3, Aabb3, Ray3);
