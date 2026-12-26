//! Nested and coincident boxes force splits and root collapse. A separate
//! collection tracks expected results through interleaved updates and removals.

use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};
use vonk_spatial::{RTree, SpatialError};

macro_rules! r_tree_tests {
    ($module:ident, $aabb:ident, $point:ident, $d:literal) => {
        mod $module {
            use super::*;
            type Tree = RTree<$d>;

            /// Supplies equal-sided boxes for insertion, deletion and relocation.
            fn cube(lo: f32, hi: f32) -> $aabb {
                $aabb::try_new($point::from_array([lo; $d]), $point::from_array([hi; $d])).unwrap()
            }

            /// Checks that a rejected mutation preserves both lookup and range-query results.
            #[test]
            fn rejected_mutations_preserve_bounds_and_queries() {
                let mut tree = Tree::new();
                let a = cube(-2., 1.);
                let b = cube(2., 3.);
                assert!(tree.is_empty());
                assert!(tree.query_aabb(a).is_empty());
                tree.insert(u64::MAX, a).unwrap();
                assert_eq!(tree.insert(u64::MAX, b), Err(SpatialError::DuplicateId));
                assert_eq!(tree.update(2, b), Err(SpatialError::MissingId));
                assert_eq!(tree.remove(2), Err(SpatialError::MissingId));
                assert_eq!(tree.bounds(u64::MAX), Some(a));
                assert_eq!(tree.bounds(2), None);
                assert_eq!(tree.len(), 1);
                assert_eq!(tree.query_aabb(a), [u64::MAX]);
                assert!(tree.query_aabb(b).is_empty());
            }

            /// Compares all relevant indexed IDs with a reference collection of live boxes.
            fn compare(tree: &Tree, entries: &[(u64, $aabb)]) {
                assert_eq!(tree.len(), entries.len());
                for query in [
                    cube(0., 0.),
                    cube(-9., -2.),
                    cube(47., 48.),
                    cube(11., 170.),
                    cube(-f32::MAX, f32::MAX),
                ] {
                    let mut expected = entries
                        .iter()
                        .filter_map(|&(id, b)| b.intersects(query).then_some(id))
                        .collect::<Vec<_>>();
                    let mut actual = tree.query_aabb(query);
                    actual.sort_unstable();
                    expected.sort_unstable();
                    assert_eq!(actual, expected);
                }
            }

            /// Exercises overfull and underfull nodes without relying on distinct coordinates.
            #[test]
            fn identical_and_nested_boxes_split_and_collapse() {
                let mut tree = Tree::default();
                for nested in [false, true] {
                    let mut entries = Vec::new();
                    for id in 0..192 {
                        let r = if nested { id as f32 } else { 0. };
                        let b = cube(-r, r);
                        tree.insert(id, b).unwrap();
                        entries.push((id, b));
                    }
                    while let Some((id, b)) = entries.pop() {
                        assert_eq!(tree.remove(id), Ok(b));
                        if entries.len().is_multiple_of(16) {
                            compare(&tree, &entries);
                        }
                    }
                    assert!(tree.is_empty());
                }
            }

            /// Interleaves moves and removals to compare reinserted subtrees against a scan.
            #[test]
            fn cascaded_splits_and_underflow_with_interleaved_moves_match_scan() {
                let mut tree = Tree::new();
                let mut entries = Vec::new();
                for id in 0..512 {
                    let x = id as f32 * 2.;
                    let b = cube(x, x + 1.);
                    tree.insert(id, b).unwrap();
                    entries.push((id, b));
                }
                compare(&tree, &entries);
                while !entries.is_empty() {
                    let n = entries.len();
                    let (id, old) = entries.swap_remove(n / 3);
                    assert_eq!(tree.remove(id), Ok(old));
                    assert_eq!(tree.bounds(id), None);
                    if let Some((other, b)) = entries.get_mut(n / 2) {
                        *b = match n % 4 {
                            0 => cube(-f32::MAX, f32::MAX),
                            1 => cube(48., 48.),
                            2 => cube(-10., -9.),
                            _ => cube(f32::MAX, f32::MAX),
                        };
                        tree.update(*other, *b).unwrap();
                        assert_eq!(tree.bounds(*other), Some(*b));
                    }
                    if n.is_multiple_of(16) || n < 16 {
                        compare(&tree, &entries);
                    }
                }
                assert!(tree.is_empty());
                tree.insert(3, cube(1., 2.)).unwrap();
                assert_eq!(tree.query_aabb(cube(2., 2.)), [3]);
            }
        }
    };
}
r_tree_tests!(two, Aabb2, Point2, 2);
r_tree_tests!(three, Aabb3, Point3, 3);
