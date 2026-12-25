use vonk_collision::{CollisionError, Query};
use vonk_geometry::{Aabb2, Circle};
use vonk_math::Point2;

/// Moves a circle across a box face away from its symmetry axes.
#[test]
fn off_axis_circle_crosses_the_box_face() {
    let q = Query::default();
    let square = Aabb2::try_new(Point2::from_array([-1.; 2]), Point2::from_array([1.; 2])).unwrap();
    let ball = |x| Circle::try_new(Point2::new(x, 0.25), 0.5).unwrap();
    assert_eq!(q.penetration(&square, &ball(3.)), Ok(None));
    assert!((q.distance(&square, &ball(3.)).unwrap().distance - 1.5).abs() < 1e-6);
    assert_eq!(q.distance(&square, &ball(1.)).unwrap().distance, 0.);
}

/// Compares distance queries against analytic circle and segment distances, including zero gaps.
#[test]
fn circle_and_degenerate_box_oracles_include_touching() {
    let q = Query::default();
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let line = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 0.)).unwrap();
    for i in 0..65 {
        let x = i as f32 / 8.;
        let b = Circle::try_new(Point2::new(x, 0.), 1.).unwrap();
        let point = Aabb2::try_new(b.center(), b.center()).unwrap();
        assert_eq!(
            q.distance(&a, &b).unwrap().distance,
            f64::from((x - 2.).max(0.))
        );
        assert_eq!(
            q.distance(&line, &point).unwrap().distance,
            f64::from((x - 1.).max(0.))
        );
    }
}

/// Checks a closest corner witness separately from iteration-budget failure.
#[test]
fn closest_corner_and_exhaustion() {
    let a = Aabb2::try_new(Point2::from_array([0.; 2]), Point2::from_array([1.; 2])).unwrap();
    let b = Circle::try_new(Point2::from_array([3.; 2]), 1.).unwrap();
    let x = Query::default().distance(&a, &b).unwrap();
    assert!((x.distance - (8f64.sqrt() - 1.)).abs() < 1e-5);
    let q = Query {
        max_iterations: 0,
        ..Query::default()
    };
    assert_eq!(q.distance(&a, &b), Err(CollisionError::IterationLimit));
}
