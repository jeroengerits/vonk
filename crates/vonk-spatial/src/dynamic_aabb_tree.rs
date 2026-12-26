//! Height-balanced binary hierarchy for moving boxes.
//!
//! Padding gives a moving leaf room to change its tight box without
//! reinsertion. Queries still test the tight bounds, so increasing padding does
//! not add contacts.

use crate::SpatialError;
use crate::region_trees::Envelope;
use std::collections::HashMap;
use vonk_geometry::{Aabb2, Aabb3};

/// A mutable 2D or 3D box index that tolerates small movements within padded leaves.
///
/// Padding affects tree maintenance only. Queries and pairs always test the
/// last supplied boxes. If padding would overflow, that leaf uses its tight box.
///
/// # Examples
///
/// ```
/// use vonk_geometry::Aabb2;
/// use vonk_math::Point2;
/// use vonk_spatial::{DynamicAabbTree, SpatialError};
/// let mut tree = DynamicAabbTree::<2>::try_new(1.)?;
/// let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).ok_or(SpatialError::InvalidInput)?;
/// tree.insert(5, bounds)?;
/// tree.insert(2, bounds)?;
/// assert_eq!(tree.overlapping_pairs(), [(2, 5)]);
/// # Ok::<(), SpatialError>(())
/// ```
///
/// ```compile_fail,E0599
/// let tree = vonk_spatial::DynamicAabbTree::<4>::try_new(0.);
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct DynamicAabbTree<const D: usize> {
    padding: f32,
    root: Option<usize>,
    leaves: HashMap<u64, usize>,
    nodes: Vec<Node<D>>,
    free: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
enum Contents<const D: usize> {
    Leaf { id: u64, tight: Envelope<D> },
    Branch([usize; 2]),
}

#[derive(Clone, Copy, Debug)]
struct Node<const D: usize> {
    parent: Option<usize>,
    height: usize,
    bounds: Envelope<D>,
    contents: Contents<D>,
}

impl<const D: usize> Node<D> {
    /// Returns the original object bounds; the node must be a leaf.
    fn tight(&self) -> Envelope<D> {
        let Contents::Leaf { tight, .. } = self.contents else {
            unreachable!("only leaves are indexed by ID")
        };
        tight
    }

    /// Returns both child indices; the node must be a branch.
    fn children(&self) -> [usize; 2] {
        let Contents::Branch(children) = self.contents else {
            unreachable!("only branches have children")
        };
        children
    }
}

/// Computes the perimeter or surface measure used to compare insertion costs.
fn surface<const D: usize>(bounds: Envelope<D>) -> f64 {
    let s = bounds.lengths();
    if D == 2 {
        2. * (s[0] + s[1])
    } else {
        2. * (s[0] * s[1] + s[1] * s[2] + s[2] * s[0])
    }
}

impl<const D: usize> DynamicAabbTree<D> {
    /// Places a node in reusable or fresh storage and returns its index.
    fn allocate(&mut self, node: Node<D>) -> usize {
        if let Some(i) = self.free.pop() {
            self.nodes[i] = node;
            i
        } else {
            self.nodes.push(node);
            self.nodes.len() - 1
        }
    }

    /// Selects a sibling leaf for insertion by comparing bounding-envelope costs.
    fn sibling(&self, mut i: usize, bounds: Envelope<D>) -> usize {
        let growth = |j: usize| {
            let current = self.nodes[j].bounds;
            surface(current.union(bounds)) - surface(current)
        };
        while let Contents::Branch([a, b]) = self.nodes[i].contents {
            i = if growth(a) <= growth(b) { a } else { b };
        }
        i
    }

    /// Redirects an existing parent link, or the tree root, to the replacement node.
    fn replace(&mut self, old: usize, new: usize) {
        let parent = self.nodes[old].parent;
        if let Some(p) = parent {
            let [a, b] = self.nodes[p].children();
            self.nodes[p].contents = Contents::Branch(if a == old { [new, b] } else { [a, new] });
        } else {
            self.root = Some(new);
        }
        self.nodes[new].parent = parent;
    }

    /// Makes two nodes siblings and refits the parent's height and bounds.
    fn join(&mut self, i: usize, a: usize, b: usize) {
        self.nodes[a].parent = Some(i);
        self.nodes[b].parent = Some(i);
        self.nodes[i].contents = Contents::Branch([a, b]);
        self.nodes[i].height = 1 + self.nodes[a].height.max(self.nodes[b].height);
        self.nodes[i].bounds = self.nodes[a].bounds.union(self.nodes[b].bounds);
    }

    /// Orders a branch's children from shorter to taller.
    fn by_height(&self, i: usize) -> [usize; 2] {
        let [a, b] = self.nodes[i].children();
        if self.nodes[a].height <= self.nodes[b].height {
            [a, b]
        } else {
            [b, a]
        }
    }

    /// Restores enclosing bounds and balanced heights along the ancestor chain.
    fn refit(&mut self, mut ancestor: Option<usize>) {
        while let Some(i) = ancestor {
            ancestor = self.nodes[i].parent;
            let [short, tall] = self.by_height(i);
            if self.nodes[tall].height > self.nodes[short].height + 1 {
                // Children have no key order, so either grandchild can move down.
                let [lower, higher] = self.by_height(tall);
                self.replace(i, tall);
                self.join(i, short, lower);
                self.join(tall, i, higher);
            } else {
                self.join(i, short, tall);
            }
        }
    }

    /// Inserts an allocated leaf into the hierarchy and repairs its ancestors.
    fn attach(&mut self, leaf: usize) {
        let Some(root) = self.root else {
            self.root = Some(leaf);
            return;
        };
        let sibling = self.sibling(root, self.nodes[leaf].bounds);
        let branch = self.allocate(self.nodes[sibling]);
        self.replace(sibling, branch);
        self.join(branch, sibling, leaf);
        self.refit(self.nodes[branch].parent);
    }

    /// Removes a leaf from the hierarchy without destroying its object data.
    fn detach(&mut self, leaf: usize) {
        let Some(parent) = self.nodes[leaf].parent else {
            self.root = None;
            return;
        };
        let [a, b] = self.nodes[parent].children();
        self.replace(parent, if a == leaf { b } else { a });
        self.refit(self.nodes[parent].parent);
        self.free.push(parent);
    }

    /// Reports matching leaf candidates with their original object bounds.
    fn visit(&self, i: usize, query: Envelope<D>, candidate: &mut impl FnMut(u64, Envelope<D>)) {
        let node = &self.nodes[i];
        if node.bounds.overlaps(query) {
            match node.contents {
                Contents::Leaf { id, tight } => candidate(id, tight),
                Contents::Branch(children) => {
                    for child in children {
                        self.visit(child, query, candidate);
                    }
                }
            }
        }
    }

    /// Visits potentially overlapping leaf pairs from two subtrees.
    fn pairs(
        &self,
        a: usize,
        b: usize,
        hits: &mut Vec<(u64, u64)>,
        intersects: fn(Envelope<D>, Envelope<D>) -> bool,
    ) {
        let left = &self.nodes[a];
        let right = &self.nodes[b];
        if a == b {
            // Each pair first crosses between children at its lowest common ancestor.
            if let Contents::Branch([x, y]) = left.contents {
                self.pairs(x, x, hits, intersects);
                self.pairs(y, y, hits, intersects);
                self.pairs(x, y, hits, intersects);
            }
        } else if left.bounds.overlaps(right.bounds) {
            if let (Contents::Leaf { id: x, tight: u }, Contents::Leaf { id: y, tight: v }) =
                (left.contents, right.contents)
            {
                if intersects(u, v) {
                    hits.push((x.min(y), x.max(y)));
                }
            } else {
                let (branch, other) = if left.height >= right.height {
                    (left, b)
                } else {
                    (right, a)
                };
                for child in branch.children() {
                    self.pairs(child, other, hits, intersects);
                }
            }
        }
    }

    /// Validates parent links, bounds and height invariants and counts descendant leaves.
    fn check(&self, i: usize, parent: Option<usize>) -> usize {
        let node = &self.nodes[i];
        debug_assert_eq!(node.parent, parent);
        match node.contents {
            Contents::Leaf { id, tight } => {
                debug_assert_eq!(self.leaves.get(&id), Some(&i));
                debug_assert_eq!(node.height, 0);
                debug_assert!(node.bounds.encloses(tight));
                1
            }
            Contents::Branch([a, b]) => {
                let (x, y) = (&self.nodes[a], &self.nodes[b]);
                debug_assert_ne!(a, b);
                debug_assert!(x.height.abs_diff(y.height) <= 1);
                debug_assert_eq!(node.height, 1 + x.height.max(y.height));
                debug_assert_eq!(node.bounds, x.bounds.union(y.bounds));
                self.check(a, Some(i)) + self.check(b, Some(i))
            }
        }
    }

    /// Checks that the root and live leaves agree with the object index.
    fn check_tree(&self) {
        debug_assert_eq!(
            self.root.map_or_default(|i| self.check(i, None)),
            self.leaves.len()
        );
        debug_assert_eq!(
            self.nodes.len() - self.free.len(),
            (2 * self.leaves.len()).saturating_sub(1)
        );
    }
}

macro_rules! dynamic_tree {
    ($d:literal, $aabb:ident) => {
        impl DynamicAabbTree<$d> {
            /// Creates an empty tree with `padding` added to each face of a new leaf.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::InvalidInput`] for negative or nonfinite padding.
            pub fn try_new(padding: f32) -> Result<Self, SpatialError> {
                if !padding.is_finite() || padding < 0. {
                    return Err(SpatialError::InvalidInput);
                }
                Ok(Self {
                    padding,
                    root: None,
                    leaves: HashMap::new(),
                    nodes: Vec::new(),
                    free: Vec::new(),
                })
            }

            /// Returns the number of indexed IDs.
            pub fn len(&self) -> usize {
                self.leaves.len()
            }

            /// Returns whether there are no indexed IDs.
            pub fn is_empty(&self) -> bool {
                self.root.is_none()
            }

            /// Returns the last tight box, or `None` for an unknown ID.
            pub fn bounds(&self, id: u64) -> Option<$aabb> {
                self.leaves.get(&id).map(|&i| self.nodes[i].tight().into())
            }

            /// Creates an unattached leaf, retaining tight bounds if padding would overflow.
            fn leaf(&self, id: u64, tight: $aabb) -> Node<$d> {
                let bounds = tight.try_expanded(f64::from(self.padding)).unwrap_or(tight);
                Node {
                    parent: None,
                    height: 0,
                    bounds: bounds.into(),
                    contents: Contents::Leaf {
                        id,
                        tight: tight.into(),
                    },
                }
            }

            /// Adds a box with a caller-assigned ID.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::DuplicateId`] if the ID already exists.
            pub fn insert(&mut self, id: u64, bounds: $aabb) -> Result<(), SpatialError> {
                if self.leaves.contains_key(&id) {
                    return Err(SpatialError::DuplicateId);
                }
                let leaf = self.allocate(self.leaf(id, bounds));
                self.leaves.insert(id, leaf);
                self.attach(leaf);
                self.check_tree();
                Ok(())
            }

            /// Replaces the tight box, reinserting the leaf only if it escapes its padding.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::MissingId`] for an unknown ID.
            pub fn update(&mut self, id: u64, bounds: $aabb) -> Result<(), SpatialError> {
                let &i = self.leaves.get(&id).ok_or(SpatialError::MissingId)?;
                let tight = bounds.into();
                if self.nodes[i].bounds.encloses(tight) {
                    self.nodes[i].contents = Contents::Leaf { id, tight };
                } else {
                    self.detach(i);
                    self.nodes[i] = self.leaf(id, bounds);
                    self.attach(i);
                }
                self.check_tree();
                Ok(())
            }

            /// Removes an ID and returns its last tight box.
            ///
            /// # Errors
            ///
            /// Returns [`SpatialError::MissingId`] for an unknown ID.
            pub fn remove(&mut self, id: u64) -> Result<$aabb, SpatialError> {
                let i = self.leaves.remove(&id).ok_or(SpatialError::MissingId)?;
                self.detach(i);
                self.free.push(i);
                self.check_tree();
                Ok(self.nodes[i].tight().into())
            }

            /// Returns each ID whose tight box touches or overlaps `query` once, in arbitrary order.
            ///
            /// Test candidate shapes separately for exact contact.
            pub fn query_aabb(&self, query: $aabb) -> Vec<u64> {
                let mut hits = Vec::new();
                if let Some(root) = self.root {
                    self.visit(root, query.into(), &mut |id, tight| {
                        if query.intersects(tight.into()) {
                            hits.push(id);
                        }
                    });
                }
                hits
            }

            /// Returns each touching or overlapping tight-box pair once, smaller ID first.
            ///
            /// Pair order is unspecified. Test candidate shapes separately for exact contact.
            pub fn overlapping_pairs(&self) -> Vec<(u64, u64)> {
                let mut hits = Vec::new();
                if let Some(root) = self.root {
                    self.pairs(root, root, &mut hits, |a, b| {
                        $aabb::from(a).intersects(b.into())
                    });
                }
                hits
            }
        }
    };
}
dynamic_tree!(2, Aabb2);
dynamic_tree!(3, Aabb3);
