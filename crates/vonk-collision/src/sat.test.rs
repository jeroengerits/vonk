use vonk_collision::SpatialQuery as Query;
use vonk_geometry::BoundingVolume;
use vonk_geometry::{Aabb2, Obb2};
use vonk_math::{Point2, Rotation2, Vector2};
use vonk_spatial::SweepAndPrune;

/// Checks separation against a tetrahedron whose input winding points inward.
#[test]
fn inward_wound_tetrahedron_has_outward_separating_axes() {
    use vonk_geometry::{Aabb3, ConvexPolyhedron, TriangleMesh};
    use vonk_math::Point3;
    let vertices = vec![
        Point3::ORIGIN,
        Point3::new(1., 0., 0.),
        Point3::new(0., 1., 0.),
        Point3::new(0., 0., 1.),
    ];
    let faces = vec![[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]];
    let hull = ConvexPolyhedron::try_new(TriangleMesh::try_new(vertices, faces).unwrap()).unwrap();
    for (x, expected) in [(0.25, true), (0.5, false)] {
        let p = Point3::from_array([x; 3]);
        let point = Aabb3::try_new(p, p).unwrap();
        assert_eq!(Query::default().intersects(&hull, &point), Ok(expected));
    }
}

/// Uses skew rods for which testing face normals alone gives a false overlap.
#[test]
fn skew_rods_separate_only_on_an_edge_cross_axis() {
    use vonk_geometry::Obb3;
    use vonk_math::{Point3, Radians, Rotation3, Vector3};
    let half = Vector3::new(4., 0.1, 0.1);
    let a = Obb3::try_new(Point3::ORIGIN, half, Rotation3::IDENTITY).unwrap();
    let rotation = Rotation3::from_rotation_z(Radians::new(0.8))
        * Rotation3::from_rotation_y(Radians::new(-0.6));
    let rod = |d| Obb3::try_new(Point3::new(0., d, -d), half, rotation).unwrap();
    let q = Query::default();
    assert!(!q.intersects(&a, &rod(0.35)).unwrap());
    let coarse = Query {
        angular: 0.999999,
        ..q
    };
    assert_eq!(
        coarse.manifold(&a, &rod(0.35)),
        Err(vonk_collision::CollisionError::Stalled)
    );
    assert!(coarse.penetration(&a, &rod(0.35)).unwrap().is_some());
    let m = q.manifold(&a, &rod(0.1)).unwrap().unwrap();
    assert_eq!(m.contacts.len(), 1);
    let c = m.contacts[0];
    for i in 0..3 {
        assert!((c.a[i] - c.b[i] - m.normal[i] * c.depth).abs() < 1e-6);
    }
}

/// Compares axis tests with support-based distance near parallelism at several scales.
#[test]
fn aligned_and_near_parallel_boxes_agree_with_gjk_across_scales() {
    let q = Query::default();
    let mut seed = 43u32;
    for scale in [0.001, 1., 10000.] {
        let a = Obb2::try_new(Point2::ORIGIN, Vector2::splat(scale), Rotation2::IDENTITY).unwrap();
        for i in 0..96 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = (seed as f32 / u32::MAX as f32) * 4.;
            let angle = [0., 1e-7, x][i % 3];
            let b = Obb2::try_new(
                Point2::new(x * scale, 0.),
                Vector2::splat(scale),
                Rotation2::try_new(vonk_math::Radians::new(angle)).unwrap(),
            )
            .unwrap();
            let hit = q.intersects(&a, &b).unwrap();
            assert_eq!(hit, q.distance(&a, &b).unwrap().distance == 0.);
            if angle == 0. {
                assert_eq!(hit, x <= 2.);
            }
        }
    }
}

/// Checks that broad-phase candidates retain every exact oriented-box overlap.
#[test]
fn rotated_boxes_survive_broad_phase() {
    let q = Query::default();
    let mut sap = SweepAndPrune::<2>::default();
    let boxes: Vec<_> = (0..24)
        .map(|i| {
            let b = Obb2::try_new(
                Point2::new(i as f32 * 0.51, 0.),
                Vector2::new(1., 0.2),
                Rotation2::try_new(vonk_math::Radians::new(i as f32 * 0.2)).unwrap(),
            )
            .unwrap();
            sap.insert(i, b.bounding_volume().unwrap()).unwrap();
            b
        })
        .collect();
    let mut brute = vec![];
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            if q.intersects(a, b).unwrap() {
                brute.push((i as u64, j as u64));
            }
        }
    }
    let pairs: Vec<_> = sap
        .overlapping_pairs()
        .into_iter()
        .filter(|&(i, j)| {
            q.intersects(&boxes[i as usize], &boxes[j as usize])
                .unwrap()
        })
        .collect();
    assert_eq!(pairs, brute);
    assert!(!pairs.is_empty());
}

/// Distinguishes overlap length from the translation needed to escape an enclosing box.
#[test]
fn containment_depth_is_translation_to_boundary() {
    let q = Query::default();
    let big = Aabb2::try_new(Point2::new(-3., -4.), Point2::new(3., 4.)).unwrap();
    let small = Aabb2::try_new(Point2::new(0., -1.), Point2::new(2., 1.)).unwrap();
    let p = q.penetration(&big, &small).unwrap().unwrap();
    assert_eq!(p.depth, 3.);
    assert_eq!(p.normal, [1., 0.]);
    let rotation = Rotation2::try_new(vonk_math::Radians::new(0.5)).unwrap();
    let shape = |x| Obb2::try_new(Point2::new(x, 0.), Vector2::splat(0.5), rotation).unwrap();
    let p = q.penetration(&big, &shape(1.)).unwrap().unwrap();
    let x = 1. + p.depth as f32;
    assert_eq!(p.normal, [1., 0.]);
    assert!(q.intersects(&big, &shape(x - 1e-5)).unwrap());
    assert!(!q.intersects(&big, &shape(x + 1e-5)).unwrap());
}
