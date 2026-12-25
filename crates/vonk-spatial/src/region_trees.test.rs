//! Straddling boxes must appear once through repeated splits and merges.
//! Coincident points test termination when subdivision stops separating
//! entries.

use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};
use vonk_spatial::{Octree, QuadTree, SpatialError};

macro_rules! region_tests {
    ($module:ident, $tree:ident, $box:ident, $point:ident, $d:literal) => {
        mod $module {
            use super::*;

            /// Builds an axis-aligned fixture with the same extent on each axis.
            fn cube(lo: f32, hi: f32) -> $box {
                $box::try_new($point::from_array([lo; $d]), $point::from_array([hi; $d])).unwrap()
            }

            /// Checks invalid configuration and the state visible after a failed mutation.
            #[test]
            fn rejects_bad_configuration_and_preserves_entries_on_error() {
                let root = cube(-2., 2.);
                for (capacity, depth) in [(0, 4), (1, 65), (1, usize::MAX)] {
                    assert_eq!(
                        $tree::try_new(root, capacity, depth).unwrap_err(),
                        SpatialError::InvalidInput
                    );
                }
                let mut tree = $tree::try_new(root, 1, 4).unwrap();
                let outside = cube(2., 3.);
                assert!(tree.is_empty());
                assert_eq!(tree.insert(2, outside), Err(SpatialError::OutOfDomain));
                tree.insert(1, root).unwrap();
                assert_eq!(tree.insert(1, cube(0., 0.)), Err(SpatialError::DuplicateId));
                assert_eq!(tree.update(1, outside), Err(SpatialError::OutOfDomain));
                assert_eq!(tree.update(2, root), Err(SpatialError::MissingId));
                assert_eq!(tree.remove(2), Err(SpatialError::MissingId));
                assert_eq!(tree.bounds(1), Some(root));
                assert_eq!(tree.bounds(2), None);
                assert_eq!(tree.len(), 1);
                assert_eq!(tree.query_aabb(outside), [1]);
            }

            /// Places entries on and across splitting planes, checking uniqueness after splits and merges.
            #[test]
            fn split_contacts_and_straddlers_are_returned_once_across_merge_cycles() {
                let root = cube(-4., 4.);
                let mut tree = $tree::try_new(root, 1, 6).unwrap();
                tree.insert(0, cube(-1., 1.)).unwrap();
                for _ in 0..3 {
                    let mut expected = vec![0];
                    for mask in 0..(1u64 << $d) {
                        let corner = $point::from_array(std::array::from_fn(|i| {
                            if mask & (1 << i) == 0 { -4. } else { 4. }
                        }));
                        let bounds = $box::from_points(&[$point::ORIGIN, corner]).unwrap();
                        let id = mask + 1;
                        tree.insert(id, bounds).unwrap();
                        assert_eq!(
                            tree.query_aabb($box::try_new(corner, corner).unwrap()),
                            [id]
                        );
                        expected.push(id);
                    }
                    tree.insert(u64::MAX, cube(0., 0.)).unwrap();
                    expected.push(u64::MAX);
                    let mut actual = tree.query_aabb(cube(0., 0.));
                    actual.sort_unstable();
                    assert_eq!(actual, expected);
                    tree.update(u64::MAX, cube(4., 4.)).unwrap();
                    assert_eq!(tree.remove(u64::MAX), Ok(cube(4., 4.)));
                    for &id in &expected[1..expected.len() - 1] {
                        let old = tree.bounds(id).unwrap();
                        assert_eq!(tree.remove(id), Ok(old));
                    }
                    assert_eq!(tree.query_aabb(root), [0]);
                }
                assert_eq!(tree.remove(0), Ok(cube(-1., 1.)));
                assert!(tree.is_empty());
            }

            /// Exercises termination when coincident points cannot be separated by a useful split.
            #[test]
            fn coincident_points_stop_at_depth_limit_or_adjacent_endpoints() {
                for (root, depth) in [
                    (cube(0., 1.), 0),
                    (cube(-f32::MAX, f32::MAX), 64),
                    (cube(1., 1f32.next_up()), 32),
                    (cube(1., 1.), 2),
                ] {
                    let mut tree = $tree::try_new(root, 1, depth).unwrap();
                    let p = cube(1., 1.);
                    for id in 0..40 {
                        tree.insert(id, p).unwrap();
                    }
                    let mut actual = tree.query_aabb(p);
                    actual.sort_unstable();
                    assert_eq!(actual, (0..40).collect::<Vec<_>>());
                    assert!(tree.query_aabb(cube(2., 3.)).is_empty());
                }
            }
        }
    };
}
region_tests!(quad_tree, QuadTree, Aabb2, Point2, 2);
region_tests!(octree, Octree, Aabb3, Point3, 3);
