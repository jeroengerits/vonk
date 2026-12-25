//! Consumer imports exercise the prelude separately from explicit crate-root
//! imports so that re-export changes are visible at the public boundary.
//!
//! Generic queries use traits imported from `vonk_geometry` while point construction
//! stays available through the math prelude.

use vonk_math::prelude::*;

/// Uses trait imports alone to make geometry queries available on math values.
#[test]
fn query_prelude_extends_math_types() {
    use vonk_geometry::prelude::*;
    /// Queries separation through the generic distance contract.
    fn gap<S: Distance<f32>>(s: &S) -> f32 {
        s.distance_to(&5.)
    }
    assert_eq!(gap(&vonk_math::Interval::try_new(1., 3.).unwrap()), 2.);
}

/// Combines exported algorithms with points imported from the prelude.
#[test]
fn algorithm_exports_use_prelude_points() -> Result<(), vonk_geometry::GeometryError> {
    use vonk_geometry::{
        Aabb2, ConvexPolygon, Ray2, bresenham, dda2, delaunay2, marching_squares,
        simplify_polyline2, voronoi2,
    };
    let points = [Point2::ORIGIN, Point2::new(1., 0.), Point2::new(0., 1.)];
    let bounds = Aabb2::try_new(points[0], Point2::new(1., 1.)).unwrap();
    assert_eq!(ConvexPolygon::try_from_points(&points)?.area(), 0.5);
    assert_eq!(delaunay2(&points)?.len(), 1);
    assert_eq!(voronoi2(&points, bounds)?.len(), points.len());
    assert_eq!(simplify_polyline2(&points, 0.)?, [0, 1, 2]);
    assert_eq!(bresenham([0; 2], [1; 2]).count(), 2);
    assert_eq!(
        dda2(Ray2::try_new(points[0], Vector2::X).unwrap(), [1; 2])?.count(),
        1
    );
    assert!(marching_squares(&[0.; 4], [2; 2], 0.)?.is_empty());
    Ok(())
}

/// Checks that explicit trait imports coexist with the geometry prelude.
#[test]
fn explicit_capabilities_work_with_prelude() {
    use vonk_geometry::{Circle, Contains, Distance};
    let ball = Circle::try_new(Point2::ORIGIN, 2.).unwrap();
    let borrowed = &ball;
    assert!(ball.contains_target(&Point2::ORIGIN));
    assert!(borrowed.contains(Point2::ORIGIN));
    assert_eq!(borrowed.distance_to(&Point2::ORIGIN), 0.);
}
