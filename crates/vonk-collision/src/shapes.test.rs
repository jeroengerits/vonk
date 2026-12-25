use vonk_collision::{Query, Shape};
use vonk_geometry::{Capsule2, Circle, Ellipse, LineSegment2};
use vonk_math::{Point2, Vector2};

/// Exercises support-based dispatch when the operands have different curved geometry.
#[test]
fn curved_support_maps_work_in_mixed_queries() {
    let q = Query::default();
    let line = LineSegment2::try_new(Point2::new(0., -1.), Point2::new(0., 1.)).unwrap();
    let cap = Capsule2::try_new(line, 1.).unwrap();
    let oval = Ellipse::try_new(Point2::ORIGIN, Vector2::new(1., 2.)).unwrap();
    let circle = Circle::try_new(Point2::new(5., 0.), 1.).unwrap();
    for shape in [&cap as &dyn Shape<2>, &oval] {
        assert!(!q.intersects(shape, &circle).unwrap());
        assert!((q.distance(shape, &circle).unwrap().distance - 3.).abs() < 1e-5);
    }
}
