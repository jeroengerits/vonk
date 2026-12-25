//! A sorted scan in wide precision provides the nearest-neighbor reference.
//! Ties across the median can require visiting both subtrees to find the
//! smallest ID.

use vonk_math::{Point2, Point3};
use vonk_spatial::{KdTree, SpatialError};

macro_rules! checks {
    ($module:ident, $d:literal, $point:ident) => {
        mod $module {
            use super::*;
            type Tree = KdTree<$d>;
            type Point = $point;

            /// Places a coordinate on the last axis so depth participates in each spatial fixture.
            fn axis(x: f32) -> Point {
                let mut a = [0.; $d];
                a[$d - 1] = x;
                Point::from_array(a)
            }

            /// Distinguishes an empty nearest-neighbor result from invalid query input.
            #[test]
            fn empty_tree_and_invalid_arguments() {
                let tree = Tree::try_new(&[]).unwrap();
                let p = Point::ORIGIN;
                assert!(tree.is_empty());
                assert_eq!(tree.len(), 0);
                assert_eq!(tree.point(0), None);
                assert_eq!(tree.nearest(p), Ok(None));
                assert_eq!(tree.k_nearest(p, usize::MAX), Ok(vec![]));
                assert_eq!(tree.within_radius(p, 0.), Ok(vec![]));
                assert_eq!(
                    Tree::try_new(&[(1, p), (1, axis(2.))]).unwrap_err(),
                    SpatialError::DuplicateId
                );
                for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                    let q = axis(bad);
                    assert_eq!(
                        Tree::try_new(&[(1, q)]).unwrap_err(),
                        SpatialError::InvalidInput
                    );
                    assert_eq!(tree.nearest(q), Err(SpatialError::InvalidInput));
                    assert_eq!(tree.k_nearest(q, 0), Err(SpatialError::InvalidInput));
                    assert_eq!(tree.within_radius(q, 0.), Err(SpatialError::InvalidInput));
                    assert_eq!(tree.within_radius(p, bad), Err(SpatialError::InvalidInput));
                }
                assert_eq!(tree.within_radius(p, -1.), Err(SpatialError::InvalidInput));
            }

            /// Places equal-distance candidates on different branches to exercise ID tie breaking.
            #[test]
            fn ties_across_the_median_and_coincident_points() {
                let mut entries = [
                    (9, axis(1.)),
                    (2, axis(-1.)),
                    (8, axis(-1.)),
                    (3, axis(1.)),
                    (4, axis(-1.)),
                ];
                let tree = Tree::try_new(&entries).unwrap();
                entries[0].1 = Point::ORIGIN;
                assert_ne!(tree.point(9), Some(entries[0].1));
                assert_eq!(tree.point(9), Some(axis(1.)));
                assert_eq!(tree.len(), 5);
                assert!(!tree.is_empty());
                assert_eq!(tree.nearest(Point::ORIGIN), Ok(Some(2)));
                assert_eq!(tree.k_nearest(Point::ORIGIN, 3), Ok(vec![2, 3, 4]));
                let mut hits = tree.within_radius(axis(-1.), 0.).unwrap();
                hits.sort_unstable();
                assert_eq!(hits, [2, 4, 8]);
            }

            /// Compares indexed neighbors with a sorted distance-and-ID reference list.
            #[test]
            fn searches_match_sorted_wide_scan() {
                let mut entries: Vec<_> = (0..97_u64)
                    .map(|id| {
                        let a = std::array::from_fn(|i| ((id * (i as u64 + 5)) % 23) as f32 - 11.);
                        (id, Point::from_array(a))
                    })
                    .collect();
                entries.extend([
                    (100, axis(f32::MAX)),
                    (101, axis(-f32::MAX)),
                    (102, axis(f32::from_bits(1))),
                ]);
                let tree = Tree::try_new(&entries).unwrap();
                for q in [Point::ORIGIN, axis(2.), axis(-5.), axis(f32::MAX)] {
                    let mut scan: Vec<_> = entries
                        .iter()
                        .map(|&(id, p)| {
                            let d = p
                                .to_array()
                                .into_iter()
                                .zip(q.to_array())
                                .map(|(x, y)| (f64::from(x) - f64::from(y)).powi(2))
                                .sum::<f64>();
                            (d, id)
                        })
                        .collect();
                    scan.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
                    assert_eq!(tree.nearest(q), Ok(Some(scan[0].1)));
                    for k in [0, 1, 7, usize::MAX] {
                        let expected = scan.iter().take(k).map(|&(_, id)| id).collect();
                        assert_eq!(tree.k_nearest(q, k), Ok(expected));
                    }
                    for radius in [0., 1., 7., f32::MAX] {
                        let mut expected: Vec<_> = scan
                            .iter()
                            .filter(|(d, _)| *d <= f64::from(radius).powi(2))
                            .map(|&(_, id)| id)
                            .collect();
                        let mut actual = tree.within_radius(q, radius).unwrap();
                        actual.sort_unstable();
                        expected.sort_unstable();
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
    };
}
checks!(kd2, 2, Point2);
checks!(kd3, 3, Point3);
