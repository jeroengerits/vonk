use vonk_collision::{CollisionError, SpatialQuery as Query};
use vonk_geometry::{Aabb3, Sphere};
use vonk_math::Point3;

/// Moves a sphere across a box face away from its symmetry axes.
#[test]
fn off_axis_sphere_crosses_the_box_face() {
    let q = Query::default();
    let cube = Aabb3::try_new(Point3::from_array([-1.; 3]), Point3::from_array([1.; 3])).unwrap();
    let ball = |x| Sphere::try_new(Point3::new(x, 0.25, -0.5), 0.5).unwrap();
    assert_eq!(q.penetration(&cube, &ball(3.)), Ok(None));
    assert!((q.distance(&cube, &ball(3.)).unwrap().distance - 1.5).abs() < 1e-6);
    assert_eq!(q.distance(&cube, &ball(1.)).unwrap().distance, 0.);
}

/// Compares distance queries against analytic sphere and segment distances, including zero gaps.
#[test]
fn sphere_and_degenerate_box_oracles_include_touching() {
    let q = Query::default();
    let a = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let line = Aabb3::try_new(Point3::ORIGIN, Point3::new(1., 0., 0.)).unwrap();
    for i in 0..65 {
        let x = i as f32 / 8.;
        let b = Sphere::try_new(Point3::new(x, 0., 0.), 1.).unwrap();
        let point = Aabb3::try_new(b.center(), b.center()).unwrap();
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
    let a = Aabb3::try_new(Point3::from_array([0.; 3]), Point3::from_array([1.; 3])).unwrap();
    let b = Sphere::try_new(Point3::from_array([3.; 3]), 1.).unwrap();
    let x = Query::default().distance(&a, &b).unwrap();
    assert!((x.distance - (12f64.sqrt() - 1.)).abs() < 1e-5);
    let q = Query {
        max_iterations: 0,
        ..Query::default()
    };
    assert_eq!(q.distance(&a, &b), Err(CollisionError::IterationLimit));
}
