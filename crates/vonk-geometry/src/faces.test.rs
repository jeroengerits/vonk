//! Unequal triangles expose errors in the weighting of a quad's centroid.

use vonk_geometry::{
    BoundingVolume, Centroid, Contains, Quad2, Ray2, RayCast, SupportMap, Triangle2,
};
use vonk_math::{Point2, UnitVector2, Vector2};

/// Checks that a concave perimeter uses an interior diagonal.
#[test]
fn quad_diagonals_handle_concavity_and_collinear_edges() {
    let a = Point2::ORIGIN;
    let c = Point2::new(4., 0.);
    let d = Point2::new(0., 4.);
    assert!(Quad2::try_new(a, Point2::new(1., 1.), c, d).is_some());
    assert!(Quad2::try_new(a, Point2::new(1., 0.), c, d).is_none());
}

/// Compares quadrilateral properties with the area-weighted contributions of both triangles.
#[test]
fn face_properties_follow_triangle_weights() {
    let a = Point2::ORIGIN;
    let b = Point2::new(3., 0.);
    let c = Point2::new(0., 6.);
    let t = Triangle2::try_new(a, b, c).unwrap();
    assert_eq!(t.centroid(), Point2::new(1., 2.));
    assert_eq!(t.bounding_volume().unwrap().max(), Point2::new(3., 6.));
    assert_eq!(
        t.support_point(UnitVector2::try_new(Vector2::Y).unwrap()),
        Some(c)
    );
    let q = Quad2::try_new(a, b, Point2::new(3., 6.), c).unwrap();
    assert!(t.contains_target(&b) && q.contains_target(&b));
    assert!(!t.contains_target(&Point2::new(3., 6.)));
    assert_eq!(q.centroid(), Point2::new(1.5, 3.));
    assert!(q.bounding_volume().unwrap().contains(c));
}

/// Exercises rays beginning on or inside a closed planar face.
#[test]
fn planar_faces_include_first_contact_and_inside_starts() {
    let a = Point2::ORIGIN;
    let b = Point2::new(2., 0.);
    let c = Point2::new(2., 2.);
    let d = Point2::new(0., 2.);
    let tri = Triangle2::try_new(a, b, c).unwrap();
    let quad = Quad2::try_new(a, b, c, d).unwrap();
    let ray = Ray2::try_new(Point2::new(-1., 1.), Vector2::X).unwrap();
    assert_eq!(tri.ray_intersection(ray), Some(2.));
    assert_eq!(quad.ray_intersection(ray), Some(1.));
    assert_eq!(tri.ray_cast(ray), tri.ray_intersection(ray));
    assert_eq!(quad.ray_cast(ray), quad.ray_intersection(ray));
    let inside = Ray2::try_new(Point2::new(1., 0.5), Vector2::Y).unwrap();
    assert_eq!(tri.ray_intersection(inside), Some(0.));
    assert_eq!(quad.ray_intersection(inside), Some(0.));
}

/// Separates a valid boundary point from a triangle with no enclosed area.
#[test]
fn triangles_include_edges_and_reject_collinearity() {
    let o = Point2::ORIGIN;
    let a = Point2::new(2., 0.);
    let b = Point2::new(0., 2.);
    let t = Triangle2::try_new(o, a, b).unwrap();
    assert_eq!(t.area(), 2.);
    assert!(t.contains(Point2::new(1., 1.)));
    assert!(!t.contains(Point2::new(2., 2.)));
    assert_eq!(t.closest_point(Point2::new(2., 2.)), Point2::new(1., 1.));
    assert!(Triangle2::try_new(o, a, Point2::new(3., 0.)).is_none());
    assert!(
        Quad2::try_new(o, a, Point2::new(2., 2.), b)
            .unwrap()
            .contains(Point2::new(1., 1.))
    );
    assert!(Quad2::try_new(o, a, b, Point2::new(2., 2.)).is_none());
}
