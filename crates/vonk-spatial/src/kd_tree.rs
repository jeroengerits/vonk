//! Median partitions for nearest-neighbor and radius searches.
//!
//! Equal distances favor the smaller ID. A search must therefore consider the
//! far side of a split even when the distance to its plane equals the best
//! distance found so far.

use crate::SpatialError;
use std::collections::{BinaryHeap, HashMap};
use vonk_math::{Point2, Point3, Scalar};

/// A static index of points in two or three dimensions.
///
/// Distances use squared Euclidean distance in `f64`. Equal distances
/// favor the smaller ID. Rebuild the tree after moving any points.
///
/// # Examples
///
/// ```
/// use vonk_spatial::{KdTree, SpatialError};
/// use vonk_math::Point2;
/// let tree = KdTree::<2>::try_new(&[(5, Point2::new(1., 0.)), (2, Point2::new(-1., 0.))])?;
/// assert_eq!(tree.nearest(Point2::ORIGIN)?, Some(2));
/// # Ok::<(), SpatialError>(())
/// ```
#[derive(Debug)]
pub struct KdTree<const D: usize> {
    nodes: Vec<Node<D>>,
    by_id: HashMap<u64, usize>,
}

#[derive(Debug)]
struct Node<const D: usize> {
    id: u64,
    point: [Scalar; D],
    axis: usize,
}

// Both point and centroid partitions use the first widest axis. The ID
// makes the median deterministic even when all coordinates coincide.
/// Partitions a nonempty slice at its median along the widest axis and returns that axis.
pub(crate) fn partition<T, const D: usize>(
    entries: &mut [T],
    key: impl Fn(&T) -> ([f64; D], u64),
) -> usize {
    let mut lo = [f64::INFINITY; D];
    let mut hi = [f64::NEG_INFINITY; D];
    for entry in entries.iter() {
        let (p, _) = key(entry);
        for i in 0..D {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let mut axis = 0;
    for i in 1..D {
        if hi[i] - lo[i] > hi[axis] - lo[axis] {
            axis = i;
        }
    }
    let compare = |a: &T, b: &T| {
        let (p, id) = key(a);
        let (q, other) = key(b);
        if p[axis] == q[axis] {
            id.cmp(&other)
        } else {
            p[axis].total_cmp(&q[axis])
        }
    };
    let (left, median, right) = entries.select_nth_unstable_by(entries.len() / 2, compare);
    debug_assert!(left.iter().all(|n| compare(n, median).is_lt()));
    debug_assert!(right.iter().all(|n| compare(n, median).is_gt()));
    axis
}

/// Arranges the slice into median-rooted subtrees for nearest-neighbor search.
fn build<const D: usize>(nodes: &mut [Node<D>]) {
    if nodes.is_empty() {
        return;
    }
    let axis = partition(nodes, |n| (n.point.map(f64::from), n.id));
    let (left, tail) = nodes.split_at_mut(nodes.len() / 2);
    let (node, right) = tail
        .split_first_mut()
        .expect("nonempty partition has a median");
    node.axis = axis;
    build(left);
    build(right);
}

/// Updates the best neighbor, visiting the opposite subtree only when it can compete.
fn search<const D: usize>(
    nodes: &[Node<D>],
    target: [f64; D],
    visit: &mut impl FnMut(f64, u64) -> f64,
) {
    let (left, tail) = nodes.split_at(nodes.len() / 2);
    let Some((node, right)) = tail.split_first() else {
        return;
    };
    let offset: [f64; D] = std::array::from_fn(|i| target[i] - f64::from(node.point[i]));
    let gap = offset[node.axis];
    let (near, far) = if gap < 0. {
        (left, right)
    } else {
        (right, left)
    };
    search(near, target, visit);
    let limit = visit(offset.into_iter().map(|x| x * x).sum(), node.id);
    if gap * gap <= limit {
        search(far, target, visit);
    }
}

macro_rules! kd_tree {
    ($d:literal, $point:ident) => {
        impl KdTree<$d> {
            /// Copies the points and their caller-assigned IDs, accepting an empty slice.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::InvalidInput`] for a nonfinite point or
            /// [`SpatialError::DuplicateId`] for a repeated ID.
            pub fn try_new(entries: &[(u64, $point)]) -> Result<Self, SpatialError> {
                let mut by_id = HashMap::with_capacity(entries.len());
                let mut nodes = Vec::with_capacity(entries.len());
                for &(id, point) in entries {
                    if !point.to_vector().is_finite() {
                        return Err(SpatialError::InvalidInput);
                    }
                    if by_id.insert(id, nodes.len()).is_some() {
                        return Err(SpatialError::DuplicateId);
                    }
                    nodes.push(Node {
                        id,
                        point: point.to_array(),
                        axis: 0,
                    });
                }
                build(&mut nodes);
                for (i, node) in nodes.iter().enumerate() {
                    by_id.insert(node.id, i);
                }
                Ok(Self { nodes, by_id })
            }

            /// Counts indexed IDs, including coincident points.
            pub const fn len(&self) -> usize {
                self.nodes.len()
            }

            /// Returns whether there are no indexed points.
            pub const fn is_empty(&self) -> bool {
                self.nodes.is_empty()
            }

            /// Returns the original point, or `None` for an unknown ID.
            pub fn point(&self, id: u64) -> Option<$point> {
                Some($point::from_array(self.nodes[*self.by_id.get(&id)?].point))
            }

            /// Returns the closest ID, breaking ties by ID, or `None` for an empty tree.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::InvalidInput`] for a nonfinite point.
            pub fn nearest(&self, point: $point) -> Result<Option<u64>, SpatialError> {
                if !point.to_vector().is_finite() {
                    return Err(SpatialError::InvalidInput);
                }
                let mut best = (f64::INFINITY, u64::MAX);
                search(
                    &self.nodes,
                    point.to_array().map(f64::from),
                    &mut |distance, id| {
                        if (distance, id) < best {
                            best = (distance, id);
                        }
                        best.0
                    },
                );
                Ok((!self.is_empty()).then_some(best.1))
            }

            /// Returns up to `k` IDs ordered by squared distance, then ID.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::InvalidInput`] for a nonfinite point, even when `k` is zero.
            pub fn k_nearest(&self, point: $point, k: usize) -> Result<Vec<u64>, SpatialError> {
                if !point.to_vector().is_finite() {
                    return Err(SpatialError::InvalidInput);
                }
                let k = k.min(self.len());
                if k == 0 {
                    return Ok(Vec::new());
                }
                let mut best = BinaryHeap::with_capacity(k);
                search(
                    &self.nodes,
                    point.to_array().map(f64::from),
                    &mut |distance, id| {
                        // Finite nonnegative squared distances sort in unsigned bit order.
                        let candidate = (distance.to_bits(), id);
                        if best.len() < k {
                            best.push(candidate);
                        } else if let Some(mut worst) = best.peek_mut()
                            && candidate < *worst
                        {
                            *worst = candidate;
                        }
                        if best.len() == k
                            && let Some(&(bits, _)) = best.peek()
                        {
                            f64::from_bits(bits)
                        } else {
                            f64::INFINITY
                        }
                    },
                );
                Ok(best
                    .into_sorted_vec()
                    .into_iter()
                    .map(|(_, id)| id)
                    .collect())
            }

            /// Returns unordered IDs at or within the given radius, including coincident points.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::InvalidInput`] for nonfinite input or a negative radius.
            pub fn within_radius(
                &self,
                center: $point,
                radius: Scalar,
            ) -> Result<Vec<u64>, SpatialError> {
                if !center.to_vector().is_finite() || !radius.is_finite() || radius < 0. {
                    return Err(SpatialError::InvalidInput);
                }
                let limit = f64::from(radius).powi(2);
                let mut ids = Vec::new();
                search(
                    &self.nodes,
                    center.to_array().map(f64::from),
                    &mut |distance, id| {
                        if distance <= limit {
                            ids.push(id);
                        }
                        limit
                    },
                );
                Ok(ids)
            }
        }
    };
}
kd_tree!(2, Point2);
kd_tree!(3, Point3);
