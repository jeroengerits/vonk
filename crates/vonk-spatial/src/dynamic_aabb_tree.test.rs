//! Motion inside padding must change tight contacts immediately. Escaping the
//! padded box, rotating branches and recycling nodes must preserve agreement
//! with a direct scan.

use vonk_geometry::Aabb2;
use vonk_math::Point2;
use vonk_spatial::{DynamicAabbTree, SpatialError};

mod two {
    use super::*;
    type Tree = DynamicAabbTree<2>;

    /// Builds equal-sided object bounds for insertion and motion fixtures.
    fn square(lo: f32, hi: f32) -> Aabb2 {
        Aabb2::try_new(Point2::from_array([lo; 2]), Point2::from_array([hi; 2])).unwrap()
    }

    /// Checks that rejected changes leave the index in its previous state.
    #[test]
    fn padding_and_id_errors_are_checked_before_mutation() {
        for bad in [-1., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(Tree::try_new(bad).unwrap_err(), SpatialError::InvalidInput);
        }
        let mut tree = Tree::try_new(0.).unwrap();
        let a = square(-2., -1.);
        let b = square(1., 2.);
        tree.insert(u64::MAX, a).unwrap();
        assert_eq!(tree.insert(u64::MAX, b), Err(SpatialError::DuplicateId));
        assert_eq!(tree.update(0, b), Err(SpatialError::MissingId));
        assert_eq!(tree.remove(0), Err(SpatialError::MissingId));
        assert_eq!(tree.bounds(0), None);
        assert_eq!(tree.bounds(u64::MAX), Some(a));
        assert_eq!(tree.len(), 1);
        assert_eq!(tree.query_aabb(a), [u64::MAX]);
        assert!(tree.query_aabb(b).is_empty());
        assert!(tree.overlapping_pairs().is_empty());
    }

    /// Moves a tight box within and beyond its padded envelope to test exact results after both updates.
    #[test]
    fn movement_inside_padding_changes_exact_contacts_and_escape_reinserts() {
        let mut tree = Tree::try_new(2.).unwrap();
        let point = square(2., 2.);
        tree.insert(7, square(0., 1.)).unwrap();
        tree.insert(1, point).unwrap();
        assert_eq!(tree.query_aabb(point), [1]);
        assert!(tree.overlapping_pairs().is_empty());
        tree.update(7, square(1., 2.)).unwrap();
        assert_eq!(tree.overlapping_pairs(), [(1, 7)]);
        assert!(tree.query_aabb(square(0., 0.)).is_empty());
        tree.update(7, square(-1., 0.)).unwrap();
        assert!(tree.overlapping_pairs().is_empty());
        for x in [f32::MAX, -f32::MAX, 2.] {
            tree.update(7, square(x, x)).unwrap();
            assert_eq!(tree.bounds(7), Some(square(x, x)));
            assert!(tree.query_aabb(square(x, x)).contains(&7));
        }
        assert_eq!(tree.overlapping_pairs(), [(1, 7)]);
        assert_eq!(tree.remove(7), Ok(point));
        assert_eq!(tree.remove(1), Ok(point));
        assert!(tree.is_empty());
        assert!(tree.query_aabb(point).is_empty());
        assert!(tree.overlapping_pairs().is_empty());
    }

    /// Compares indexed candidates with an independent scan of the live objects.
    fn compare(tree: &Tree, entries: &[(u64, Aabb2)]) {
        let mut expected = Vec::new();
        for (i, &(id, bounds)) in entries.iter().enumerate() {
            for &(other, rhs) in &entries[..i] {
                if rhs.intersects(bounds) {
                    expected.push((id.min(other), id.max(other)));
                }
            }
        }
        let mut actual = tree.overlapping_pairs();
        expected.sort_unstable();
        actual.sort_unstable();
        assert_eq!(actual, expected);
        assert_eq!(tree.len(), entries.len());
        for q in [
            square(0., 0.),
            square(-3., 12.),
            square(47., 49.),
            square(-f32::MAX, f32::MAX),
        ] {
            let mut expected = entries
                .iter()
                .filter_map(|&(id, b)| q.intersects(b).then_some(id))
                .collect::<Vec<_>>();
            let mut actual = tree.query_aabb(q);
            expected.sort_unstable();
            actual.sort_unstable();
            assert_eq!(actual, expected);
        }
    }

    /// Exercises balancing and storage reuse using ordered insertions and removals.
    #[test]
    fn sorted_growth_rotations_and_recycled_nodes_match_all_pairs() {
        let mut tree = Tree::try_new(0.5).unwrap();
        for sign in [1., -1.] {
            let mut entries = Vec::new();
            for id in 0..256 {
                let x = sign * id as f32;
                let bounds = square(x, x + (id % 6) as f32);
                tree.insert(id, bounds).unwrap();
                entries.push((id, bounds));
            }
            compare(&tree, &entries);
            for (id, bounds) in entries.iter_mut().step_by(3) {
                *bounds = square(0., 0.);
                tree.update(*id, *bounds).unwrap();
            }
            compare(&tree, &entries);
            while !entries.is_empty() {
                let (id, b) = entries.swap_remove(entries.len() / 3);
                assert_eq!(tree.remove(id), Ok(b));
                if entries.len().is_multiple_of(32) {
                    compare(&tree, &entries);
                }
            }
            assert!(tree.is_empty());
        }
    }
}
