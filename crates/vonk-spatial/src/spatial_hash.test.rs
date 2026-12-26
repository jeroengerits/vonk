//! Oversized spans and extreme radii exercise the scan fallback. Results still
//! depend on exact box contact, including when expanding the query would
//! overflow.

use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};
use vonk_spatial::{SpatialError::*, SpatialHash};

/// Orders IDs for comparisons independent of hash bucket traversal.
fn sorted(mut ids: Vec<u64>) -> Vec<u64> {
    ids.sort_unstable();
    ids
}

macro_rules! hash_tests {
    ($module:ident, $d:literal, $point:ident, $aabb:ident) => {
        mod $module {
            use super::*;
            type Index = SpatialHash<$d>;
            /// Builds a point in the query fixture's coordinate frame.
            fn p(x: f32) -> $point {
                $point::from_array([x; $d])
            }
            /// Constructs closed object bounds from the fixture coordinates.
            fn bounds(min: f32, max: f32) -> $aabb {
                $aabb::try_new(p(min), p(max)).unwrap()
            }

            /// Separates invalid hash configuration from invalid radius-query input.
            #[test]
            fn rejects_bad_configuration_and_radius_queries() {
                for x in [0., -1., f32::NAN, f32::INFINITY] {
                    assert_eq!(Index::try_new(p(0.), x).unwrap_err(), InvalidInput);
                }
                let index = Index::try_new(p(0.), 1.).unwrap();
                for x in [f32::NEG_INFINITY, f32::NAN, f32::INFINITY] {
                    assert_eq!(Index::try_new(p(x), 1.).unwrap_err(), InvalidInput);
                    assert_eq!(index.within_radius(p(x), 0.), Err(InvalidInput));
                    assert_eq!(index.within_radius(p(0.), x), Err(InvalidInput));
                }
                assert_eq!(index.within_radius(p(0.), -1.), Err(InvalidInput));
            }

            /// Moves an object across cells and checks that obsolete references disappear.
            #[test]
            fn moving_entries_preserves_identity_and_frees_old_buckets() {
                let mut index = Index::try_new(p(0.), 1.).unwrap();
                let old = bounds(-3., -1.);
                let new = bounds(0., 2.);
                assert!(index.is_empty());
                assert!(index.query_aabb(old).is_empty());
                index.insert(8, old).unwrap();
                index.insert(2, old).unwrap();
                assert_eq!(index.len(), 2);
                assert_eq!(index.insert(8, new), Err(DuplicateId));
                assert_eq!(index.update(0, new), Err(MissingId));
                assert_eq!(index.remove(0), Err(MissingId));
                assert_eq!(index.bounds(8), Some(old));
                assert_eq!(sorted(index.query_aabb(old)), [2, 8]);
                index.update(8, new).unwrap();
                assert_eq!(index.query_aabb(old), [2]);
                assert_eq!(index.query_aabb(bounds(2., 2.)), [8]);
                assert!(index.query_aabb(bounds(2.1, 2.2)).is_empty());
                assert_eq!(index.remove(2), Ok(old));
                assert_eq!(index.remove(8), Ok(new));
                assert_eq!(index.bounds(8), None);
                assert!(index.is_empty());
                index.insert(8, old).unwrap();
                assert_eq!(index.query_aabb(old), [8]);
            }

            /// Checks tight object bounds on both sides of a numerically delicate lattice face.
            #[test]
            fn adjacent_cells_at_cancellation_boundary_filter_exact_boxes() {
                let mut index = Index::try_new(p(-1.), 1.).unwrap();
                let below = -2.0_f32.powi(-60);
                index.insert(1, bounds(below, below)).unwrap();
                index.insert(2, bounds(0., 0.)).unwrap();
                index.insert(3, bounds(-1., 0.)).unwrap();
                assert_eq!(sorted(index.query_aabb(bounds(below, below))), [1, 3]);
                assert_eq!(sorted(index.query_aabb(bounds(0., 0.))), [2, 3]);
                assert_eq!(sorted(index.within_radius(p(0.), 0.).unwrap()), [2, 3]);
            }

            /// Compares a spherical query with closest distance to boxes rather than bucket occupancy.
            #[test]
            fn radius_measures_to_closed_box_and_filters_bucket_and_corner_misses() {
                let mut index = Index::try_new(p(0.), 1.).unwrap();
                let mut corner = [0.; $d];
                corner[..2].copy_from_slice(&[3., 4.]);
                index
                    .insert(
                        4,
                        $aabb::try_new($point::from_array(corner), p(6.)).unwrap(),
                    )
                    .unwrap();
                index.insert(5, bounds(4., 4.)).unwrap();
                assert_eq!(index.within_radius(p(0.), 5.).unwrap(), [4]);
                assert!(
                    index
                        .within_radius(p(0.), 5.0_f32.next_down())
                        .unwrap()
                        .is_empty()
                );
                assert_eq!(index.within_radius(p(6.), 0.).unwrap(), [4]);
                let mut axis = [0.; $d];
                axis[0] = 1.;
                index
                    .insert(6, bounds(-2.0_f32.powi(-60), -2.0_f32.powi(-60)))
                    .unwrap();
                assert_eq!(
                    index.within_radius($point::from_array(axis), 1.).unwrap(),
                    [6]
                );
            }

            /// Checks distant rejection even when the radius requires the overflow path.
            #[test]
            fn radius_overflow_still_filters_distant_entries() {
                let mut index = Index::try_new(p(0.), 1.).unwrap();
                index.insert(1, bounds(f32::MAX, f32::MAX)).unwrap();
                index.insert(2, bounds(0., 0.)).unwrap();
                index.insert(3, bounds(-f32::MAX, -f32::MAX)).unwrap();
                assert_eq!(index.within_radius(p(f32::MAX), 1.).unwrap(), [1]);
                assert_eq!(index.within_radius(p(-f32::MAX), 1.).unwrap(), [3]);
            }

            /// Moves objects between normal buckets and the overflow set without losing their IDs.
            #[test]
            fn full_signed_span_and_unaddressable_boxes_survive_overflow_transitions() {
                let mut index = Index::try_new(p(0.5), 1.).unwrap();
                let span = bounds(-2.0_f32.powi(31) + 128., 2.0_f32.powi(31));
                let far = bounds(f32::MAX, f32::MAX);
                let all = bounds(-f32::MAX, f32::MAX);
                let home = bounds(0., 0.);
                index.insert(10, home).unwrap();
                index.insert(7, home).unwrap();
                index.update(7, span).unwrap();
                assert_eq!(sorted(index.query_aabb(span)), [7, 10]);
                assert_eq!(sorted(index.query_aabb(home)), [7, 10]);
                assert_eq!(sorted(index.within_radius(p(0.), 0.).unwrap()), [7, 10]);
                index.update(7, far).unwrap();
                assert_eq!(index.query_aabb(home), [10]);
                assert_eq!(index.query_aabb(far), [7]);
                assert_eq!(sorted(index.query_aabb(all)), [7, 10]);
                assert_eq!(index.within_radius(p(f32::MAX), 0.).unwrap(), [7]);
                assert_eq!(index.within_radius(p(0.), f32::MAX).unwrap(), [10]);
                index.update(7, home).unwrap();
                assert!(index.query_aabb(far).is_empty());
                assert_eq!(sorted(index.query_aabb(home)), [7, 10]);
                index.update(7, all).unwrap();
                assert_eq!(index.remove(7), Ok(all));
                assert_eq!(index.remove(10), Ok(home));
                assert!(index.query_aabb(all).is_empty());
            }
        }
    };
}
hash_tests!(hash2, 2, Point2, Aabb2);
hash_tests!(hash3, 3, Point3, Aabb3);

/// Exercises inclusive cell counts at the full signed coordinate span in all three axes.
#[test]
fn all_three_inclusive_lengths_can_be_two_to_the_32() {
    let origin = Point3::from_array([-2.0_f32.powi(31); 3]);
    let mut index = SpatialHash::<3>::try_new(origin, 1.).unwrap();
    let min = Point3::from_array([-2.0_f32.powi(32); 3]);
    let max = Point3::from_array([-0.5; 3]);
    let span = Aabb3::try_new(min, max).unwrap();
    index.insert(1, span).unwrap();
    for point in [min, max] {
        let query = Aabb3::try_new(point, point).unwrap();
        index.insert(2, query).unwrap();
        assert_eq!(sorted(index.query_aabb(span)), [1, 2]);
        assert_eq!(sorted(index.query_aabb(query)), [1, 2]);
        assert_eq!(index.remove(2), Ok(query));
    }
}
