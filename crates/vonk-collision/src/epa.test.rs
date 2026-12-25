use vonk_collision::Query;
use vonk_geometry::{Aabb2, Circle};
use vonk_math::Point2;

/// Distinguishes tolerance-level contact from an inconclusive expansion at zero tolerance.
#[test]
fn ellipse_contact_respects_tolerance_and_reports_stalled_expansion() {
    use vonk_geometry::{Ellipse, Obb2};
    use vonk_math::{Radians, Rotation2, Vector2};
    let contact = |x, y, r, absolute| {
        let q = Query {
            relative: 0.,
            absolute,
            max_iterations: 32,
            ..Query::default()
        };
        let a = Obb2::try_new(
            Point2::ORIGIN,
            Vector2::ONE,
            Rotation2::try_new(Radians::new(r)).unwrap(),
        )
        .unwrap();
        let b = Ellipse::try_new(Point2::new(x, y), Vector2::new(0.5, 0.125)).unwrap();
        q.penetration(&a, &b)
    };
    assert_eq!(
        contact(1.078125, 0.6875, 0.71875, 0.5)
            .unwrap()
            .unwrap()
            .depth,
        0.
    );
    assert_eq!(
        contact(-1.625, -0.140625, -0.375, 0.),
        Err(vonk_collision::CollisionError::Stalled)
    );
}

/// Compares tangent and interior ellipse contacts and checks the bounded-iteration failure.
#[test]
fn ellipse_contacts_distinguish_tangency_from_interior_and_budget_exhaustion() {
    use vonk_geometry::Ellipse;
    use vonk_math::Vector2;
    let q = Query::default();
    let a = Ellipse::try_new(Point2::ORIGIN, Vector2::ONE).unwrap();
    let ball = |x| Circle::try_new(Point2::new(x, 0.), 1.).unwrap();
    assert_eq!(q.penetration(&a, &ball(2.)).unwrap().unwrap().depth, 0.);
    assert!((q.penetration(&a, &ball(1.)).unwrap().unwrap().depth - 1.).abs() < 1e-6);
    let limited = Query {
        max_iterations: 3,
        ..q
    };
    assert_eq!(
        limited.penetration(&a, &ball(1.)),
        Err(vonk_collision::CollisionError::IterationLimit)
    );
}

/// Uses simpler shapes with known penetration as independent depth oracles.
#[test]
fn mixed_support_depth_matches_analytic_circles_and_sat_boxes() {
    use vonk_geometry::{Capsule2, LineSegment2};
    let q = Query::default();
    let axis = LineSegment2::try_new(Point2::new(0., -0.5), Point2::new(0., 0.5)).unwrap();
    let capsule = Capsule2::try_new(axis, 1.).unwrap();
    let square = Aabb2::try_new(Point2::from_array([-1.; 2]), Point2::from_array([1.; 2])).unwrap();
    for x in [1.25, 1.5, 1.75, 2.] {
        let ball = Circle::try_new(Point2::new(x, 0.), 1.).unwrap();
        let other = Aabb2::try_new(Point2::new(x - 1., -1.), Point2::new(x + 1., 1.)).unwrap();
        let sat = q.penetration(&square, &other).unwrap().unwrap();
        let p = q.penetration(&capsule, &ball).unwrap().unwrap();
        assert!((sat.depth - p.depth).abs() < 1e-5);
        assert!((p.depth - f64::from(2. - x)).abs() < 1e-5);
    }
}

/// Distinguishes a coincident-center overlap from termination without a usable result.
#[test]
fn coincident_mixed_centers_and_exhaustion_are_not_misses() {
    let a = Aabb2::try_new(Point2::from_array([-1.; 2]), Point2::from_array([1.; 2])).unwrap();
    let b = Circle::try_new(Point2::ORIGIN, 0.5).unwrap();
    let q = Query::default();
    let p = q.penetration(&a, &b).unwrap().unwrap();
    assert!((p.depth - 1.5).abs() < 1e-5);
    let limited = Query {
        max_iterations: 2,
        ..q
    };
    assert_eq!(
        limited.penetration(&a, &b),
        Err(vonk_collision::CollisionError::IterationLimit)
    );
}

#[test]
fn expanding_simplex_finds_face_depth() {
    let q = Query::default();
    let a = Aabb2::try_new(Point2::from_array([-1.; 2]), Point2::from_array([1.; 2])).unwrap();
    let b = Circle::try_new(Point2::new(1.5, 0.), 1.).unwrap();
    assert!((q.penetration(&a, &b).unwrap().unwrap().depth - 0.5).abs() < 1e-5);
}
