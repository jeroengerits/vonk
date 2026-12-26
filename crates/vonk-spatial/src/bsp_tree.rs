//! Point location and static box queries in a caller-defined 3D partition.
//!
//! A point follows one branch at each plane. A box can span both half-spaces.
//! Region IDs describe where a point lies, independently of the object IDs
//! returned by a box query.

use crate::SpatialError;
use std::collections::{HashMap, HashSet};
use vonk_geometry::{Aabb3, Plane};
use vonk_math::Point3;

/// One element of the partition slice passed to [`BspTree::try_new`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BspNode {
    /// Divides space at an oriented plane.
    Branch {
        /// The normal points into the front half-space.
        plane: Plane,
        /// Slice index for points on or in front of the plane.
        front: usize,
        /// Slice index for points strictly behind the plane.
        back: usize,
    },
    /// A unique region ID, independent of the indexed object IDs.
    Leaf(u64),
}

/// A static binary space partition with optional indexed 3D boxes.
///
/// The partition covers all space. Rebuild the tree if the partition or
/// any object bounds change.
///
/// # Examples
///
/// ```
/// use vonk_spatial::{BspNode, BspTree, SpatialError};
/// use vonk_geometry::Plane;
/// use vonk_math::{Point3, Vector3};
/// let plane = Plane::try_new(Point3::ORIGIN, Vector3::X).ok_or(SpatialError::InvalidInput)?;
/// let nodes = [
///     BspNode::Branch { plane, front: 1, back: 2 },
///     BspNode::Leaf(10),
///     BspNode::Leaf(20),
/// ];
/// let tree = BspTree::try_new(&[], &nodes)?;
/// assert_eq!(tree.locate(Point3::ORIGIN)?, 10);
/// # Ok::<(), SpatialError>(())
/// ```
#[derive(Debug)]
pub struct BspTree {
    nodes: Vec<Node>,
    by_id: HashMap<u64, (usize, usize)>,
}

#[derive(Debug)]
struct Node {
    partition: BspNode,
    entries: Vec<(u64, Aabb3)>,
}

const MAX_DEPTH: usize = 64;

/// Checks that the subdivision is a rooted tree with distinct leaf regions.
///
/// # Errors
///
/// Rejects invalid links, unreachable nodes and unsupported tree structure.
fn validate(nodes: &[BspNode]) -> Result<(), SpatialError> {
    let mut seen = vec![false; nodes.len()];
    let mut regions = HashSet::new();
    let mut stack = vec![(0, 0)];
    while let Some((index, depth)) = stack.pop() {
        let visited = seen.get_mut(index).ok_or(SpatialError::InvalidInput)?;
        if *visited || depth > MAX_DEPTH {
            return Err(SpatialError::InvalidInput);
        }
        *visited = true;
        match nodes[index] {
            BspNode::Branch { front, back, .. } => {
                stack.push((front, depth + 1));
                stack.push((back, depth + 1));
            }
            BspNode::Leaf(id) => {
                if !regions.insert(id) {
                    return Err(SpatialError::DuplicateId);
                }
            }
        }
    }
    if seen.contains(&false) {
        return Err(SpatialError::InvalidInput);
    }
    Ok(())
}

// Only descend when every corner lies strictly on the same side.
/// Selects a child only if the entire box lies strictly on one side of the plane.
fn child(plane: Plane, bounds: Aabb3, front: usize, back: usize) -> Option<usize> {
    let [min, max] = plane.signed_distance_range(bounds);
    if min > 0. {
        Some(front)
    } else if max < 0. {
        Some(back)
    } else {
        None
    }
}

impl BspTree {
    /// Copies the object boxes and the partition rooted at `nodes[0]`.
    ///
    /// A single leaf covers all space. The partition may contain at most
    /// 64 branches along any root-to-leaf path. Each child index must refer
    /// to a distinct node in the slice.
    ///
    /// # Errors
    ///
    /// Returns [`SpatialError::InvalidInput`] for a missing root, invalid
    /// reference, cycle, shared or unreachable node, or excessive depth.
    /// Returns [`SpatialError::DuplicateId`] for repeated object IDs or
    /// repeated region IDs. One object and one region may share an ID.
    pub fn try_new(entries: &[(u64, Aabb3)], nodes: &[BspNode]) -> Result<Self, SpatialError> {
        validate(nodes)?;
        let mut nodes: Vec<_> = nodes
            .iter()
            .map(|&partition| Node {
                partition,
                entries: Vec::new(),
            })
            .collect();
        let mut by_id = HashMap::with_capacity(entries.len());
        for &(id, bounds) in entries {
            let mut index = 0;
            while let BspNode::Branch { plane, front, back } = nodes[index].partition {
                let Some(next) = child(plane, bounds, front, back) else {
                    break;
                };
                index = next;
            }
            let bucket = &mut nodes[index].entries;
            if by_id.insert(id, (index, bucket.len())).is_some() {
                return Err(SpatialError::DuplicateId);
            }
            bucket.push((id, bounds));
        }
        debug_assert!(by_id.iter().all(|(&id, &(index, offset))| {
            let node = &nodes[index];
            let (stored, bounds) = node.entries[offset];
            id == stored
                && match node.partition {
                    BspNode::Leaf(_) => true,
                    BspNode::Branch { plane, front, back } => {
                        child(plane, bounds, front, back).is_none()
                    }
                }
        }));
        Ok(Self { nodes, by_id })
    }

    /// Counts indexed boxes, excluding region IDs.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Returns whether there are no indexed boxes. Point location remains available.
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// Returns the original box, or `None` for an unknown object ID.
    pub fn bounds(&self, id: u64) -> Option<Aabb3> {
        let &(index, offset) = self.by_id.get(&id)?;
        Some(self.nodes[index].entries[offset].1)
    }

    /// Returns the region containing the point, taking the front child on a plane.
    ///
    /// # Errors
    ///
    /// Returns [`SpatialError::InvalidInput`] for a nonfinite point.
    pub fn locate(&self, point: Point3) -> Result<u64, SpatialError> {
        if !point.to_vector().is_finite() {
            return Err(SpatialError::InvalidInput);
        }
        let mut index = 0;
        loop {
            match self.nodes[index].partition {
                BspNode::Leaf(id) => return Ok(id),
                BspNode::Branch { plane, front, back } => {
                    index = if plane.signed_distance_f64(point) >= 0. {
                        front
                    } else {
                        back
                    };
                }
            }
        }
    }

    /// Returns unordered object IDs whose boxes touch or overlap the closed query box.
    ///
    /// Test the candidate shapes separately when an exact intersection is required.
    pub fn query_aabb(&self, query: Aabb3) -> Vec<u64> {
        let mut ids = Vec::new();
        let mut stack = vec![0];
        while let Some(index) = stack.pop() {
            let node = &self.nodes[index];
            ids.extend(
                node.entries
                    .iter()
                    .filter_map(|&(id, b)| b.intersects(query).then_some(id)),
            );
            if let BspNode::Branch { plane, front, back } = node.partition {
                if let Some(next) = child(plane, query, front, back) {
                    stack.push(next);
                } else {
                    stack.extend([front, back]);
                }
            }
        }
        ids
    }
}
