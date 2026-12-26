use vonk_collision::{Shape, SpatialQuery as Query};
use vonk_geometry::{
    Capsule2, Capsule3, Circle, Cone, Cylinder, Ellipse, Ellipsoid, LineSegment2, LineSegment3,
    Sphere,
};
use vonk_math::{Point2, Point3, Vector2, Vector3};

/// Exercises support-based dispatch when the operands have different curved geometry.
#[test]
fn curved_support_maps_work_in_mixed_queries() {
    let q = Query::default();
    let line = LineSegment2::try_new(Point2::new(0., -1.), Point2::new(0., 1.)).unwrap();
    let cap = Capsule2::try_new(line, 1.).unwrap();
    let oval = Ellipse::try_new(Point2::ORIGIN, Vector2::new(1., 2.)).unwrap();
    let circle = Circle::try_new(Point2::new(5., 0.), 1.).unwrap();
    for shape in [&cap as &dyn Shape<2>, &oval] {
        assert!((q.distance(shape, &circle).unwrap().distance - 3.).abs() < 1e-5);
    }
    let line = LineSegment3::try_new(Point3::new(0., -1., 0.), Point3::new(0., 1., 0.)).unwrap();
    let cap = Capsule3::try_new(line, 1.).unwrap();
    let oval = Ellipsoid::try_new(Point3::ORIGIN, Vector3::new(1., 2., 1.)).unwrap();
    let cone = Cone::try_new(line, 1.).unwrap();
    let cylinder = Cylinder::try_new(line, 1.).unwrap();
    let sphere = Sphere::try_new(Point3::new(5., 0., 0.), 1.).unwrap();
    for shape in [&cap as &dyn Shape<3>, &oval, &cone, &cylinder] {
        assert!(q.distance(shape, &sphere).unwrap().distance >= 2.99999);
        assert!(!q.intersects(shape, &sphere).unwrap());
    }
}
