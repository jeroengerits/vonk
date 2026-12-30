//! Consumer imports exercise the prelude separately from explicit crate-root
//! imports so that re-export changes are visible at the public boundary.
//!
//! Generic queries use traits imported from `vonk_geometry` while point construction
//! stays available through the math prelude.

use vonk_math::prelude::*;
use vonk_math::{Isometry2, Rotation3};

#[test]
fn line_distances_and_segment_fractions_have_different_domains() {
    use vonk_geometry::{Line2, Line3, LineSegment3, Plane};
    let p = Point2::new(1., 2.);
    let line = Line2::try_new(p, Vector2::X * 3.).unwrap();
    assert_eq!(line.origin(), p);
    assert_eq!(line.direction(), Vector2::X);
    assert_eq!(line.at(-2.), Some(Point2::new(-1., 2.)));
    let a = Point3::new(1., 2., 3.);
    let b = Point3::new(1., 2., 7.);
    let line = Line3::try_new(a, b - a).unwrap();
    assert_eq!(line.origin(), a);
    assert_eq!(line.direction(), Vector3::Z);
    assert_eq!(line.at(4.), Some(b));
    let segment = LineSegment3::try_new(a, b).unwrap();
    assert_eq!(segment.start(), a);
    assert_eq!(segment.length(), 4.);
    assert_eq!(segment.at(0.5), line.at(2.));
    assert_eq!(segment.at(4.), None);
    assert_eq!(Plane::try_new(a, b - a).unwrap().normal(), Vector3::Z);
}

#[test]
fn dimensions_and_closed_contact_survive_construction() {
    use vonk_geometry::{
        Aabb2, Aabb3, Capsule2, Circle, Cone, Ellipsoid, LineSegment2, LineSegment3, Obb3, Sphere,
    };
    let p = Point2::new(4., 6.);
    let bounds = Aabb2::try_new(Point2::ORIGIN, p).unwrap();
    assert_eq!(bounds.half_extents(), Vector2::new(2., 3.));
    let axis = LineSegment2::try_new(Point2::ORIGIN, p).unwrap();
    let capsule = Capsule2::try_new(axis, 2.).unwrap();
    assert_eq!(capsule.axis(), axis);
    assert_eq!(capsule.radius(), Circle::try_new(p, 2.).unwrap().radius());
    let a = Point3::new(1., 2., 3.);
    let b = Point3::new(2., 4., 6.);
    let bounds = Aabb3::try_new(Point3::ORIGIN, a).unwrap();
    assert!(bounds.intersects(Aabb3::try_new(a, b).unwrap()));
    let radii = Vector3::new(2., 3., 4.);
    let ellipsoid = Ellipsoid::try_new(a, radii).unwrap();
    assert_eq!(ellipsoid.center(), a);
    assert_eq!(ellipsoid.radii(), radii);
    let rotation = Rotation3::from_rotation_x(Radians::new(0.5));
    let obb = Obb3::try_new(a, radii, rotation).unwrap();
    assert_eq!(obb.half_extents(), radii);
    assert_eq!(obb.rotation(), rotation);
    let axis = LineSegment3::try_new(a, b).unwrap();
    let cone = Cone::try_new(axis, 2.).unwrap();
    assert_eq!(cone.axis(), axis);
    assert_eq!(cone.radius(), 2.);
    let ball = Sphere::try_new(a, 2.).unwrap();
    assert_eq!(ball.radius(), 2.);
    assert!(ball.intersects(Sphere::try_new(a + Vector3::X * 4., 2.).unwrap()));
    assert!(!ball.intersects(Sphere::try_new(a + Vector3::X * 5., 2.).unwrap()));
}

#[test]
fn rectangle_area_and_nearest_edge_agree_across_representations() {
    use vonk_geometry::{ConvexPolygon, Polygon, Quad2, Quad3, Triangle2};
    let vertices = [
        Point2::ORIGIN,
        Point2::new(3., 0.),
        Point2::new(3., 2.),
        Point2::new(0., 2.),
    ];
    let [a, b, c, d] = vertices;
    assert_eq!(Triangle2::try_new(a, b, c).unwrap().vertices(), [a, b, c]);
    let quad = Quad2::try_new(a, b, c, d).unwrap();
    assert_eq!(quad.area(), 6.);
    assert_eq!(quad.triangles().map(|t| t.area()), [3., 3.]);
    let [a, b, c, d] = vertices.map(|p| Point3::from_vector(p.to_vector().extend(1.)));
    assert_eq!(Quad3::try_new(a, b, c, d).unwrap().area(), 6.);
    let polygon = Polygon::try_new(vertices.to_vec()).unwrap();
    let convex = ConvexPolygon::try_new(vertices.to_vec()).unwrap();
    let query = Point2::new(4., 1.);
    let expected = Point2::new(3., 1.);
    assert_eq!(
        polygon
            .transformed(Isometry2::IDENTITY)
            .unwrap()
            .closest_point(query),
        expected
    );
    assert_eq!(
        convex
            .transformed(Isometry2::IDENTITY)
            .unwrap()
            .closest_point(query),
        expected
    );
}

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
        Aabb2, ConvexPolygon, Ray2, Ray3, bresenham, dda2, dda3, delaunay2, marching_cubes,
        marching_squares, simplify_polyline2, simplify_polyline3, voronoi2,
    };
    let points = [Point2::ORIGIN, Point2::new(1., 0.), Point2::new(0., 1.)];
    let bounds = Aabb2::try_new(points[0], Point2::new(1., 1.)).unwrap();
    assert_eq!(ConvexPolygon::try_from_points(&points)?.area(), 0.5);
    assert_eq!(delaunay2(&points)?.len(), 1);
    assert_eq!(voronoi2(&points, bounds)?.len(), points.len());
    assert_eq!(simplify_polyline2(&points, 0.)?, [0, 1, 2]);
    assert_eq!(simplify_polyline3(&[Point3::ORIGIN], 0.)?, [0]);
    assert_eq!(bresenham([0; 2], [1; 2]).count(), 2);
    assert_eq!(
        dda2(Ray2::try_new(points[0], Vector2::X).unwrap(), [1; 2])?.count(),
        1
    );
    assert_eq!(
        dda3(Ray3::try_new(Point3::ORIGIN, Vector3::Z).unwrap(), [1; 3])?.count(),
        1
    );
    assert!(marching_squares(&[0.; 4], [2; 2], 0.)?.is_empty());
    assert!(marching_cubes(&[0.; 8], [2; 3], 0.)?.is_none());
    Ok(())
}

/// Checks that explicit trait imports coexist with the geometry prelude.
#[test]
fn explicit_capabilities_work_with_prelude() {
    use vonk_geometry::{Contains, Distance, Sphere};
    let ball = Sphere::try_new(Point3::ORIGIN, 2.).unwrap();
    let borrowed = &ball;
    assert!(ball.contains_target(&Point3::ORIGIN));
    assert!(borrowed.contains(Point3::ORIGIN));
    assert_eq!(borrowed.distance_to(&Point3::ORIGIN), 0.);
}
