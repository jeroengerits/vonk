use vonk_collision::{CollisionError, Query};
use vonk_geometry::{Aabb2, Circle};
use vonk_math::Point2;

/// Checks inconclusive separation certificates on rotated boxes at two tolerances.
#[test]
fn insufficient_separation_after_refinement_reports_stalled() {
    use vonk_geometry::Obb2;
    use vonk_math::{Radians, Rotation2, Vector2};
    for (x, y, r, absolute) in [
        (1.703125, 0.671875, 1.359375, 0.5),
        (1.296875, -0.484375, 0.21875, 0.),
    ] {
        let q = Query {
            relative: 0.,
            absolute,
            time_tolerance: 0.1,
            max_iterations: 32,
            ..Query::default()
        };
        let a = Obb2::try_new(
            Point2::ORIGIN,
            Vector2::ONE,
            Rotation2::try_new(Radians::new(r)).unwrap(),
        )
        .unwrap();
        let b = Obb2::try_new(
            Point2::new(x, y),
            Vector2::new(0.5, 0.125),
            Rotation2::IDENTITY,
        )
        .unwrap();
        let d = [f64::from(-x), f64::from(-y)];
        if absolute > 0. {
            assert_eq!(q.distance(&a, &b), Err(CollisionError::Stalled));
        }
        assert_eq!(q.shape_cast(&a, d, &b), Err(CollisionError::Stalled));
    }
}

/// Uses a positive spatial gap too small to advance the floating-point impact time.
#[test]
fn refinement_stalls_when_the_remaining_gap_is_below_one_time_step() {
    let q = Query {
        absolute: 0.,
        relative: 0.,
        time_tolerance: 0.,
        ..Query::default()
    };
    let point = Circle::try_new(Point2::new(-1., 0.), 0.).unwrap();
    let wall = |x| Aabb2::try_new(Point2::new(x, 0.), Point2::new(1., 0.)).unwrap();
    let motion = [2., 0.];
    assert_eq!(
        q.shape_cast(&point, motion, &wall(0.))
            .unwrap()
            .unwrap()
            .fraction,
        0.5
    );
    assert_eq!(
        q.shape_cast(&point, motion, &wall(2_f32.powi(-60))),
        Err(CollisionError::Stalled)
    );
}

/// Exercises a bracket whose distinct endpoints have no representable midpoint.
#[test]
fn grazing_motion_cannot_bisect_adjacent_times() {
    let point = Circle::try_new(Point2::new(-0.5, -32.), 0.).unwrap();
    let wall = Aabb2::try_new(Point2::new(0., -64.), Point2::new(1., 64.)).unwrap();
    let motion = [1., 64.];
    let q = Query {
        time_tolerance: 2_f64.powi(-57),
        ..Query::default()
    };
    assert_eq!(
        q.shape_cast(&point, motion, &wall),
        Err(CollisionError::Stalled)
    );
    let hit = Query::default()
        .shape_cast(&point, motion, &wall)
        .unwrap()
        .unwrap();
    assert!((hit.fraction - 0.5).abs() <= Query::default().absolute);
}

/// Compares the refined contact fraction with the representable time immediately after the rounded quotient.
#[test]
fn zero_tolerance_refines_a_rounded_impact_time() {
    let q = Query {
        absolute: 0.,
        relative: 0.,
        time_tolerance: 0.,
        ..Query::default()
    };
    let a = Circle::try_new(Point2::ORIGIN, 0.).unwrap();
    let b = Aabb2::try_new(Point2::new(1., 0.), Point2::new(2., 0.)).unwrap();
    let hit = q.shape_cast(&a, [49., 0.], &b).unwrap().unwrap();
    assert_eq!(hit.fraction, (1_f64 / 49.).next_up());
    assert_eq!(hit.contact.unwrap().a, [1., 0.]);
}

/// Distinguishes a small positive box gap from initial overlap under common and relative motion.
#[test]
fn sub_tolerance_box_gap_is_not_initial_contact() {
    use vonk_geometry::Obb2;
    use vonk_math::{Rotation2, Vector2};
    let q = Query::default();
    let at = |x| Obb2::try_new(Point2::new(x, 0.), Vector2::ONE, Rotation2::IDENTITY).unwrap();
    let a = at(0.);
    let b = at(2_f32.next_up());
    let gap = f64::from(2_f32.next_up() - 2.);
    assert!(!q.intersects(&a, &b).unwrap());
    assert_eq!(q.penetration(&a, &b), Ok(None));
    for motion in [[0.; 2], [1., -2.]] {
        assert_eq!(q.time_of_impact(&a, motion, &b, motion), Ok(None));
    }
    assert_eq!(q.shape_cast(&a, [-1., 0.], &b), Ok(None));
    let hit = q.shape_cast(&a, [gap * 2., 0.], &b).unwrap().unwrap();
    assert_eq!(hit.fraction, 0.5);
    assert_eq!(q.distance(&a, &b).unwrap().distance, gap);
    for x in [2., 1.5] {
        let hit = q.shape_cast(&a, [0.; 2], &at(x)).unwrap().unwrap();
        assert_eq!(hit.fraction, 0.);
        assert_eq!(hit.contact.unwrap().depth, 2. - f64::from(x));
    }
}

/// Checks that an exhausted refinement budget remains an error during hit ordering.
#[test]
fn exhausted_refinement_cannot_choose_a_later_hit() {
    let a = Circle::try_new(Point2::new(-2., 1.6), 1.).unwrap();
    let b = Aabb2::try_new(Point2::new(0., 0.), Point2::new(1., 1.)).unwrap();
    let q = Query {
        max_iterations: 3,
        ..Query::default()
    };
    assert_eq!(
        q.shape_cast(&a, [4., 0.], &b),
        Err(CollisionError::IterationLimit)
    );
}

/// Uses a circle and a box corner to check two close hit times against an analytic solution.
#[test]
fn close_mixed_hits_resolve_before_selection() {
    let q = Query::default();
    let a = Circle::try_new(Point2::new(-2., 1.6), 1.).unwrap();
    let b = Aabb2::try_new(Point2::new(0., 0.), Point2::new(1., 1.)).unwrap();
    let dy = f64::from(a.center().to_array()[1]) - 1.;
    let x = 2. - (1. - dy * dy).sqrt();
    for speed in [4., 4.00000001] {
        let hit = q.shape_cast(&a, [speed, 0.], &b).unwrap().unwrap();
        assert!(
            (hit.fraction - x / speed).abs() <= q.time_tolerance,
            "{} vs {}",
            hit.fraction,
            x / speed
        );
    }
}

/// Compares grazing and face contacts against known box and circle geometry.
#[test]
fn mixed_cast_resolves_grazing_and_matches_box_cast() {
    use vonk_geometry::Obb2;
    use vonk_math::{Rotation2, Vector2};
    let q = Query::default();
    let wall = Aabb2::try_new(Point2::new(0., 0.), Point2::new(1., 1.)).unwrap();
    let ball = Circle::try_new(Point2::new(-2., 2.), 1.).unwrap();
    let h = q.shape_cast(&ball, [4., 0.], &wall).unwrap().unwrap();
    assert!((h.fraction - 0.5).abs() < 0.001);
    let b = Obb2::try_new(
        Point2::new(-2., 0.5),
        Vector2::splat(0.5),
        Rotation2::IDENTITY,
    )
    .unwrap();
    let a = Aabb2::try_new(Point2::new(-2.5, 0.), Point2::new(-1.5, 1.)).unwrap();
    for speed in [1., 1.5, 2., 5., 500.] {
        let d = [speed, 0.];
        let t = a.shape_cast_f64(&wall, d);
        assert_eq!(q.shape_cast(&b, d, &wall).unwrap().map(|h| h.fraction), t);
        assert_eq!(
            q.time_of_impact(&wall, [0.; 2], &b, d)
                .unwrap()
                .map(|h| h.time),
            t
        );
    }
}

/// Sweeps a fast circle across a thin wall to check for skipped contact.
#[test]
fn fast_mixed_pair_does_not_tunnel() {
    let a = Circle::try_new(Point2::new(-5., 0.), 1.).unwrap();
    let b = Aabb2::try_new(Point2::new(0., -2.), Point2::new(0.001, 2.)).unwrap();
    let q = Query::default();
    for speed in [0., -1.] {
        assert_eq!(q.time_of_impact(&a, [speed, 0.], &b, [0.; 2]), Ok(None));
    }
    let h = q
        .time_of_impact(&a, [10000., 0.], &b, [0.; 2])
        .unwrap()
        .unwrap();
    assert!((h.time - 0.0004).abs() < 1e-9);
    let stalled = Query {
        max_iterations: 0,
        ..q
    };
    assert_eq!(
        stalled.time_of_impact(&a, [10., 0.], &b, [0.; 2]),
        Err(CollisionError::IterationLimit)
    );
}
