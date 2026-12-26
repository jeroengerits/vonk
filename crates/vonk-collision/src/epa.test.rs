use vonk_collision::SpatialQuery as Query;
use vonk_geometry::{Aabb2, Aabb3, Circle, Sphere};
use vonk_math::{Point2, Point3};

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
fn mixed_support_depth_matches_analytic_spheres_and_sat_boxes() {
    use vonk_geometry::{Capsule3, LineSegment3};
    let q = Query::default();
    let axis = LineSegment3::try_new(Point3::new(0., -0.5, 0.), Point3::new(0., 0.5, 0.)).unwrap();
    let capsule = Capsule3::try_new(axis, 1.).unwrap();
    let cube = Aabb3::try_new(Point3::from_array([-1.; 3]), Point3::from_array([1.; 3])).unwrap();
    for x in [1.25, 1.5, 1.75, 2.] {
        let ball = Sphere::try_new(Point3::new(x, 0., 0.), 1.).unwrap();
        let other =
            Aabb3::try_new(Point3::new(x - 1., -1., -1.), Point3::new(x + 1., 1., 1.)).unwrap();
        let sat = q.penetration(&cube, &other).unwrap().unwrap();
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

/// Checks face penetration for both planar and spatial support simplices.
#[test]
fn expanding_simplex_finds_face_depth_in_both_dimensions() {
    let q = Query::default();
    let a = Aabb2::try_new(Point2::from_array([-1.; 2]), Point2::from_array([1.; 2])).unwrap();
    let b = Circle::try_new(Point2::new(1.5, 0.), 1.).unwrap();
    let c = Aabb3::try_new(Point3::from_array([-1.; 3]), Point3::from_array([1.; 3])).unwrap();
    let d = Sphere::try_new(Point3::new(1.5, 0., 0.), 1.).unwrap();
    assert!((q.penetration(&a, &b).unwrap().unwrap().depth - 0.5).abs() < 1e-5);
    assert!((q.penetration(&c, &d).unwrap().unwrap().depth - 0.5).abs() < 1e-5);
    assert_eq!(q.penetration(&d, &d).unwrap().unwrap().depth, 2.);
}
