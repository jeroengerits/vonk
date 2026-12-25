use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};
use vonk_spatial::{DynamicAabbTree, SpatialError, SweepAndPrune};

/// Uses opposite signed zeros to isolate the closed contact check on the remaining axes.
#[test]
fn signed_zero_faces_touch_only_when_other_axes_overlap() {
    let mut sweep = SweepAndPrune::<3>::default();
    for (id, x, z) in [(7, -0., 0.), (2, 0., 0.), (4, 0., 1.)] {
        let point = Point3::new(x, 0., z);
        sweep
            .insert(id, Aabb3::try_new(point, point).unwrap())
            .unwrap();
    }
    assert_eq!(sweep.overlapping_pairs(), [(2, 7)]);
}

macro_rules! compare {
    ($name:ident,$d:literal,$a:ident,$p:ident) => {
        /// Runs a dimension-specific sweep against the expected set of overlapping IDs.
        #[test]
        fn $name() {
            let mut sap = SweepAndPrune::<$d>::default();
            let mut tree = DynamicAabbTree::<$d>::try_new(0.25).unwrap();
            let mut entries = std::collections::BTreeMap::new();
            let mut seed = 42u32;
            for step in 0..96 {
                let id = step % 32;
                let lo = std::array::from_fn(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed % 5) as f32
                });
                let bounds = $a::try_new(
                    $p::from_array(lo),
                    $p::from_array(lo.map(|x| x + (id % 3) as f32)),
                )
                .unwrap();
                if step < 32 {
                    sap.insert(id, bounds).unwrap();
                    assert_eq!(sap.insert(id, bounds), Err(SpatialError::DuplicateId));
                    tree.insert(id, bounds).unwrap();
                    entries.insert(id, bounds);
                } else if step < 64 {
                    sap.update(id, bounds).unwrap();
                    tree.update(id, bounds).unwrap();
                    entries.insert(id, bounds);
                } else {
                    assert_eq!(sap.remove(id), tree.remove(id));
                    entries.remove(&id);
                    assert_eq!(sap.update(id, bounds), Err(SpatialError::MissingId));
                }
                let mut expected = vec![];
                for (&i, &a) in &entries {
                    for (&j, &b) in &entries {
                        if i < j && a.intersects(b) {
                            expected.push((i, j));
                        }
                    }
                }
                let mut pairs = tree.overlapping_pairs();
                pairs.sort_unstable();
                assert_eq!(sap.overlapping_pairs(), expected);
                assert_eq!(pairs, expected);
            }
        }
    };
}
compare!(edits_2d, 2, Aabb2, Point2);
compare!(edits_3d, 3, Aabb3, Point3);

/// Checks that coincident point boxes remain a candidate pair for either sign of zero.
#[test]
fn signed_zero_and_identical_points_touch() {
    let mut sap = SweepAndPrune::<2>::default();
    for (id, x) in [(3, -0.), (1, 0.), (2, 0.)] {
        let p = Point2::new(x, 0.);
        sap.insert(id, Aabb2::try_new(p, p).unwrap()).unwrap();
    }
    assert_eq!(sap.overlapping_pairs(), [(1, 2), (1, 3), (2, 3)]);
}
