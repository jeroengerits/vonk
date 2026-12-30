use vonk_collision::SpatialQuery as Query;

#[path = "../tests/support/selection.rs"]
mod selection;

#[test]
fn axis_contacts_distinguish_separation_touch_and_motion() {
    use vonk_collision::{CollisionRay, SpatialQuery};
    use vonk_geometry::{Circle, Ray2, Ray3, Sphere};
    use vonk_math::{Point2, Point3, Vector2, Vector3};

    macro_rules! check {
        ($q:expr, $ball:ident, $point:ident, $ray:ident, $axis:expr, $offset:expr) => {{
            let q = $q;
            let axis = $axis;
            let at = |t| $point::ORIGIN + axis * t;
            let wide = |t| (axis * t).to_array().map(f64::from);
            let ball = |t| $ball::try_new(at(t), 1.).unwrap();
            let (a, near, tangent, far) = (ball(0.), ball($offset), ball(2.), ball(4.));
            let gap = q.distance(&a, &far).unwrap();
            assert_eq!(gap.distance, 2.);
            assert_eq!((gap.a, gap.b), (wide(1.), wide(3.)));
            assert_eq!(gap.try_points().unwrap(), (at(1.), at(3.)));
            assert!(!q.intersects(&a, &far).unwrap());
            assert!(q.intersects(&a, &tangent).unwrap());
            assert!(q.intersects(&a, &near).unwrap());
            let miss = q.intersection(&a, &far).unwrap();
            assert!(!miss.intersects && miss.penetration.is_none());
            let overlap = q.intersection(&a, &near).unwrap();
            assert!(overlap.intersects);
            let depth = 2. - $offset;
            let p = q.penetration(&a, &near).unwrap().unwrap();
            assert_eq!(overlap.penetration, Some(p));
            assert_eq!((p.normal, p.depth), (wide(1.), f64::from(depth)));
            assert_eq!((p.a, p.b), (wide(1.), wide($offset - 1.)));
            assert_eq!(q.penetration(&near, &a).unwrap().unwrap().normal, wide(-1.));
            let moved =
                $ball::try_new(near.center() + p.try_translation_vector().unwrap(), 1.).unwrap();
            assert_eq!(moved, tangent);
            assert_eq!(q.penetration(&a, &moved).unwrap().unwrap().depth, 0.);
            let half = q.penetration(&a, &ball(1.5)).unwrap().unwrap();
            assert_eq!(half.translation(), wide(0.5));
            assert_eq!(half.try_translation_vector().unwrap(), axis * 0.5);
            assert!(q.manifold(&a, &far).unwrap().is_none());
            let manifold = q.manifold(&a, &near).unwrap().unwrap();
            assert_eq!(manifold.normal, wide(1.));
            let [contact] = manifold.contacts.as_slice() else {
                panic!("expected one ball contact")
            };
            assert_eq!((contact.a, contact.b, contact.depth), (p.a, p.b, p.depth));
            let ray = $ray::try_new(at(0.), axis).unwrap();
            assert_eq!(CollisionRay::at(ray, -2.), wide(-2.));
            let entry = q.ray_cast(&far, ray).unwrap().unwrap();
            assert_eq!((entry.distance, entry.point), (3., wide(3.)));
            assert_eq!(entry.try_point().unwrap(), at(3.));
            assert!(
                q.ray_cast(&far, $ray::try_new(at(0.), -axis).unwrap())
                    .unwrap()
                    .is_none()
            );
            for hit in [
                q.shape_cast(&a, wide(4.), &far),
                q.shape_cast_vector(&a, axis * 4., &far),
            ] {
                let hit = hit.unwrap().unwrap();
                assert_eq!(hit.fraction, 0.5);
                let p = hit.contact.unwrap();
                assert_eq!((p.a, p.b, p.depth), (wide(3.), wide(3.), 0.));
            }
            assert!(q.shape_cast(&a, wide(-4.), &far).unwrap().is_none());
            assert!(q.shape_cast_vector(&a, -axis * 4., &far).unwrap().is_none());
            let impact = q
                .time_of_impact(&a, wide(3.), &far, wide(-1.))
                .unwrap()
                .unwrap();
            assert_eq!(impact.time, 0.5);
            let p = impact.contact.unwrap();
            assert_eq!((p.a, p.b, p.depth), (wide(2.5), wide(2.5), 0.));
            assert!(
                q.time_of_impact(&a, wide(3.), &far, wide(3.))
                    .unwrap()
                    .is_none()
            );
            impact
        }};
    }
    let planar = vonk_collision::Query::default();
    let spatial = SpatialQuery::default();
    let disk_hit = check!(planar, Circle, Point2, Ray2, Vector2::X, 1.);
    let sphere_hit = check!(spatial, Sphere, Point3, Ray3, Vector3::Z, 1.5);
    assert_eq!(
        planar
            .earliest_hit(selection::hits(disk_hit))
            .unwrap()
            .unwrap()
            .1,
        disk_hit
    );
    assert_eq!(
        spatial
            .earliest_hit(selection::hits(sphere_hit))
            .unwrap()
            .unwrap()
            .1,
        sphere_hit
    );
}

#[test]
fn swept_balls_round_both_endpoints_outward() {
    use vonk_geometry::{Circle, Sphere};
    use vonk_math::{Point2, Point3};
    let disk = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let sphere = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let planar = vonk_collision::Query::default();
    let spatial = Query::default();
    let pad = |v: f32, steps: usize| (0..steps).fold(v, |x, _| x.next_up());
    let edge = pad(1., 5);
    for bounds in [
        planar.swept_bounds2(&disk, [4., 0.]),
        spatial.swept_bounds2(&disk, [4., 0.]),
    ] {
        let b = bounds.unwrap();
        assert_eq!(b.min(), Point2::new(-edge, -edge));
        assert_eq!(b.max(), Point2::new(pad(5., 2), edge));
    }
    let edge = pad(1., 6);
    let b = spatial.swept_bounds3(&sphere, [0., 0., 4.]).unwrap();
    assert_eq!(b.min(), Point3::new(-edge, -edge, -edge));
    assert_eq!(b.max(), Point3::new(edge, edge, pad(5., 2)));
}

#[test]
fn impact_selection_filters_misses_breaks_ties_and_propagates_errors() {
    use vonk_collision::{CollisionError, CollisionPair, TimeOfImpact};
    macro_rules! check {
        ($q:expr, $d:literal) => {{
            let q = $q;
            let hit = TimeOfImpact::<$d> {
                time: 0.5,
                contact: None,
            };
            let hits = selection::hits(hit);
            let expected = Some((CollisionPair { a: 3, b: 4 }, hit));
            assert_eq!(q.earliest_hit(hits).unwrap(), expected);
            assert_eq!(q.earliest_hit(hits.into_iter().rev()).unwrap(), expected);
            let [late, tied, winner] = hits.map(|(pair, h)| (pair, Ok(Some(h))));
            let miss = (CollisionPair { a: 1, b: 3 }, Ok(None));
            assert_eq!(
                q.first_impact([late, miss, tied, winner]).unwrap(),
                expected
            );
            let failure = (miss.0, Err(CollisionError::Stalled));
            assert_eq!(
                q.first_impact([winner, failure]),
                Err(CollisionError::Stalled)
            );
            let mut close = hits;
            close[2].1.time += q.time_tolerance * 0.5;
            assert_eq!(q.earliest_hit(close).unwrap(), Some(close[2]));
            close[2].1.time += q.time_tolerance;
            assert_eq!(q.earliest_hit(close).unwrap(), Some(close[1]));
        }};
    }
    check!(vonk_collision::Query::default(), 2);
    check!(Query::default(), 3);
}

#[test]
fn witnesses_and_cast_fractions_agree_with_axis_distances() {
    use vonk_collision::CollisionRay;
    use vonk_geometry::{Circle, Ray3, Sphere};
    use vonk_math::{Point2, Point3, Vector2, Vector3};
    let q = vonk_collision::Query::default();
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    let closest = q.distance(&a, &b).unwrap();
    assert_eq!(
        closest.try_points().unwrap(),
        (Point2::new(1., 0.), Point2::new(3., 0.))
    );
    let hit = q
        .shape_cast_vector(&a, Vector2::X * 4., &b)
        .unwrap()
        .unwrap();
    assert_eq!(hit.fraction, 0.5);
    let sphere = Sphere::try_new(Point3::new(0., 0., 4.), 1.).unwrap();
    let ray = Ray3::try_new(Point3::ORIGIN, Vector3::Z).unwrap();
    let hit = Query::default().ray_cast(&sphere, ray).unwrap().unwrap();
    assert_eq!(hit.try_point().unwrap(), Point3::new(0., 0., 3.));
    assert_eq!(CollisionRay::at(ray, hit.distance), [0., 0., 3.]);
}

#[test]
fn near_tangent_point_is_separated_until_the_end_of_the_cast() {
    use vonk_geometry::Circle;
    use vonk_math::Point2;
    let q = Query::default();
    let step = 2_f32.powi(-30);
    let disk = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let point = Circle::try_new(Point2::new(1., step), 0.).unwrap();
    assert_eq!(q.intersects(&point, &disk), Ok(false));
    assert_eq!(q.penetration(&disk, &point), Ok(None));
    let hit = q
        .shape_cast(&point, [0., -f64::from(step)], &disk)
        .unwrap()
        .unwrap();
    assert_eq!(hit.fraction, 1.);
}

/// Face overlap can be established even when a world-space bounding box cannot fit in `f32`.
#[test]
fn overlapping_boxes_report_unrepresentable_manifold_bounds() {
    use vonk_geometry::Obb2;
    use vonk_math::{Point2, Rotation2, Vector2};
    let b = Obb2::try_new(
        Point2::new(f32::MAX, 0.),
        Vector2::new(f32::MAX, 1.),
        Rotation2::IDENTITY,
    )
    .unwrap();
    let q = Query::default();
    assert_eq!(q.intersects(&b, &b), Ok(true));
    assert_eq!(
        q.manifold(&b, &b),
        Err(vonk_collision::CollisionError::Unrepresentable)
    );
}

/// Uses a controlled hit distance to distinguish absence from conversion failure.
#[test]
fn ray_misses_and_unrepresentable_hits_are_distinct() {
    use vonk_geometry::{Ray2, RayCast};
    use vonk_math::{Point2, Vector2};
    struct Hit(Option<f32>);
    impl RayCast for Hit {
        type Ray = Ray2;
        /// Supplies a predetermined distance independently of the ray geometry.
        fn ray_cast(&self, _: Ray2) -> Option<f32> {
            self.0
        }
    }
    let q = Query::default();
    let ray = Ray2::try_new(Point2::ORIGIN, Vector2::X).unwrap();
    assert_eq!(q.ray_cast(&Hit(None), ray), Ok(None));
    assert_eq!(
        q.ray_cast(&Hit(Some(2.)), ray).unwrap().unwrap().point,
        [2., 0.]
    );
    assert_eq!(
        q.ray_cast(&Hit(Some(f32::INFINITY)), ray),
        Err(vonk_collision::CollisionError::Unrepresentable)
    );
}

/// Cross-checks overlap, penetration, manifold and distance on shared fixtures.
#[test]
fn separated_and_touching_pairs_agree_across_query_types() {
    use vonk_geometry::{Aabb2, Circle, Obb2};
    use vonk_math::{Point2, Rotation2, Vector2};
    let q = Query::default();
    let bounds = |x| Aabb2::try_new(Point2::new(x, -1.), Point2::new(x + 2., 1.)).unwrap();
    let a = bounds(-1.);
    let b = Obb2::try_new(Point2::ORIGIN, Vector2::ONE, Rotation2::IDENTITY).unwrap();
    let ball = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    for (x, touching) in [(1., true), (2., false)] {
        let target = bounds(x);
        let other = Circle::try_new(Point2::new(x + 1., 0.), 1.).unwrap();
        assert_eq!(q.intersects(&a, &target), Ok(touching));
        assert_eq!(q.intersects(&b, &target), Ok(touching));
        assert_eq!(q.intersects(&ball, &other), Ok(touching));
        assert_eq!(q.intersects(&ball, &target), Ok(touching));
        assert_eq!(q.manifold(&a, &target).unwrap().is_some(), touching);
        assert_eq!(q.manifold(&ball, &other).unwrap().is_some(), touching);
        assert_eq!(q.penetration(&ball, &target).unwrap().is_some(), touching);
        assert_eq!(q.penetration(&a, &target).unwrap().is_some(), touching);
        assert_eq!(q.distance(&a, &target).unwrap().distance, f64::from(x - 1.));
    }
    let near = bounds(1_f32.next_up());
    assert_eq!(
        q.distance(&a, &near).unwrap().distance,
        f64::from(f32::EPSILON)
    );
}

/// Checks human-readable messages for the distinct narrow-phase failures.
#[test]
fn errors_explain_the_failure_without_debug_names() {
    use vonk_collision::CollisionError::*;
    for (error, detail) in [
        (InvalidInput, "invalid"),
        (Stalled, "progress"),
        (IterationLimit, "iteration"),
        (Unrepresentable, "range"),
    ] {
        assert!(error.to_string().contains(detail), "{error}");
    }
}

/// Exercises collapsed boxes and verifies symmetry by reversing the operands.
#[test]
fn zero_extent_boxes_and_swapped_distances_remain_well_defined() {
    use vonk_geometry::Aabb3;
    use vonk_math::Point3;
    let point = |p| Aabb3::try_new(p, p).unwrap();
    let a = point(Point3::ORIGIN);
    let b = point(Point3::new(3., 4., 0.));
    let q = Query::default();
    assert!(q.intersects(&a, &a).unwrap());
    assert_eq!(q.penetration(&a, &a).unwrap().unwrap().depth, 0.);
    let patch = q.manifold(&a, &a).unwrap().unwrap();
    assert_eq!(patch.contacts.len(), 1);
    assert_eq!(patch.contacts[0].depth, 0.);
    assert_eq!(q.manifold(&a, &b), Ok(None));
    assert_eq!(q.distance(&a, &b).unwrap().distance, 5.);
    assert_eq!(q.distance(&b, &a).unwrap().distance, 5.);
    let bad = Query { relative: 1., ..q };
    use vonk_collision::CollisionError::InvalidInput;
    assert_eq!(bad.intersects(&a, &b), Err(InvalidInput));
    assert_eq!(bad.distance(&a, &b), Err(InvalidInput));
    assert_eq!(bad.manifold(&a, &b), Err(InvalidInput));
    assert_eq!(bad.penetration(&a, &b), Err(InvalidInput));
    assert_eq!(
        bad.time_of_impact(&a, [0.; 3], &b, [0.; 3]),
        Err(InvalidInput)
    );
}

/// Tracks witness translation before and after conversion to geometry coordinates.
#[test]
fn translations_move_b_and_keep_full_precision_until_conversion() {
    use vonk_collision::{CollisionError, Penetration};
    let mut p = Penetration {
        normal: [0., -1.],
        depth: 1. + f64::EPSILON,
        a: [0.; 2],
        b: [0.; 2],
    };
    assert_eq!(p.translation(), [0., -1. - f64::EPSILON]);
    assert_eq!(
        p.try_translation_vector(),
        Ok(vonk_math::Vector2::new(0., -1.))
    );
    p.depth = 0.;
    assert_eq!(p.try_translation_vector(), Ok(vonk_math::Vector2::ZERO));
    p.depth = f64::from(f32::MAX) * 2.;
    assert_eq!(
        p.try_translation_vector(),
        Err(CollisionError::Unrepresentable)
    );
    let p = Penetration {
        normal: [0., 0., 1.],
        depth: 2.,
        a: [0.; 3],
        b: [0.; 3],
    };
    assert_eq!(
        p.try_translation_vector(),
        Ok(vonk_math::Vector3::new(0., 0., 2.))
    );
}

/// Checks that conversion fails instead of producing infinite witness coordinates.
#[test]
fn checked_witnesses_reject_nonfinite_and_out_of_range_coordinates() {
    use vonk_collision::{ClosestPoints, CollisionError, RayHit};
    let mut hit = RayHit {
        point: [1., 2.],
        distance: 1.,
    };
    assert_eq!(hit.try_point(), Ok(Point2::new(1., 2.)));
    for bad in [
        f64::NAN,
        f64::INFINITY,
        -f64::MAX,
        f64::from(f32::MAX) * (1. + f64::EPSILON),
    ] {
        hit.point[0] = bad;
        assert_eq!(hit.try_point(), Err(CollisionError::Unrepresentable));
    }
    let mut pair = ClosestPoints {
        a: [0.; 3],
        b: [1., 0., 0.],
        distance: 1.,
    };
    assert_eq!(
        pair.try_points(),
        Ok((Point3::ORIGIN, Point3::new(1., 0., 0.)))
    );
    pair.b[2] = f64::NAN;
    assert_eq!(pair.try_points(), Err(CollisionError::Unrepresentable));
}
use vonk_geometry::{Aabb2, Aabb3};
use vonk_math::{Point2, Point3};

/// Exercises touch on lower-dimensional features of closed boxes.
#[test]
fn closed_boxes_include_all_boundary_features() {
    let q = Query::default();
    let a = Aabb2::try_new(Point2::new(0., 0.), Point2::new(2., 2.)).unwrap();
    for x in [0., 1., 2., 3.] {
        for y in [0., 1., 2., 3.] {
            let p = Point2::new(x, y);
            let b = Aabb2::try_new(p, p).unwrap();
            assert_eq!(q.intersects(&a, &b), Ok(a.intersects(b)));
            let c =
                Aabb3::try_new(Point3::from_array([0.; 3]), Point3::from_array([2.; 3])).unwrap();
            for z in [0., 1., 2., 3.] {
                let p = Point3::new(x, y, z);
                let d = Aabb3::try_new(p, p).unwrap();
                assert_eq!(q.intersects(&c, &d), Ok(c.intersects(d)));
            }
            assert_eq!(q.intersects(&c, &c), Ok(true));
        }
    }
    assert_eq!(q.intersects(&a, &a), Ok(true));
}
