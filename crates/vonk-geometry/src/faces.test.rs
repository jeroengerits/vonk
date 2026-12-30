//! Winding can flip a normal without changing area or two-sided ray hits.
//! Unequal triangles expose errors in the weighting of a quad's centroid.
//!
//! Reconstructing the hit from its vertex weights checks both barycentric order
//! and the inclusion of shared edges.

#[test]
fn square_faces_distinguish_diagonal_contact_and_interior_hits() {
    use vonk_geometry::*;
    use vonk_math::*;
    macro_rules! faces {
        ($p:ident,$v:ident,$tri:ident,$quad:ident,$iso:ident,$rotation:ident,$ray:expr,$entry:expr,$height:expr) => {{
            let a = $p::ORIGIN;
            let b = a + 2. * $v::X;
            let d = a + 2. * $v::Y;
            let c = b + 2. * $v::Y;
            let q = a + 0.5 * $v::ONE;
            let foot = a + 0.5 * ($v::X + $v::Y);
            let tri = $tri::try_new(a, b, c).unwrap();
            let quad = $quad::try_new(a, b, c, d).unwrap();
            assert!($tri::try_new(a, b, b).is_none());
            assert!($quad::try_new(a, b, c, c).is_none());
            assert_eq!(tri.vertices(), [a, b, c]);
            assert_eq!(tri.area(), 2.);
            assert_eq!(quad.area(), 4.);
            let halves = quad.triangles();
            assert_eq!(halves.map(|t| t.area()), [2., 2.]);
            for corner in [a, b, c, d] {
                assert!(halves.iter().any(|t| t.vertices().contains(&corner)));
            }
            assert_eq!(tri.closest_point(q), foot);
            assert_eq!(quad.closest_point(q), foot);
            assert_eq!(tri.distance(q), $height);
            assert_eq!(quad.distance(q), $height);
            assert_eq!(tri.closest_point(d), a + $v::X + $v::Y);
            assert_eq!(quad.closest_point(d), d);
            assert_eq!(tri.ray_intersection($ray), Some($entry));
            assert_eq!(quad.ray_intersection($ray), Some(1.));
            let pose = $iso::new($v::X, $rotation::IDENTITY);
            assert_eq!(tri.transformed($iso::IDENTITY), Some(tri));
            assert_eq!(quad.transformed($iso::IDENTITY), Some(quad));
            assert_eq!(
                tri.transformed(pose).unwrap().vertices(),
                [a + $v::X, b + $v::X, c + $v::X]
            );
            assert_eq!(quad.transformed(pose).unwrap().distance(a), 1.);
        }};
    }
    let ray2 = Ray2::try_new(Point2::new(-1., 0.5), Vector2::X).unwrap();
    let ray3 = Ray3::try_new(Point3::new(1.5, 0.5, 1.), -Vector3::Z).unwrap();
    faces!(
        Point2, Vector2, Triangle2, Quad2, Isometry2, Rotation2, ray2, 1.5, 0.
    );
    faces!(
        Point3, Vector3, Triangle3, Quad3, Isometry3, Rotation3, ray3, 1., 0.5
    );
    let a = Point2::ORIGIN;
    let b = Point2::new(2., 0.);
    let c = Point2::new(2., 2.);
    let d = Point2::new(0., 2.);
    let tri = Triangle2::try_new(a, b, c).unwrap();
    let quad = Quad2::try_new(a, b, c, d).unwrap();
    let q = Point2::new(0.5, 0.5);
    assert!(tri.contains(q) && quad.contains(q));
    assert!(!tri.contains(d) && quad.contains(d));
    assert!(!quad.contains(Point2::new(3., 1.)));
    let face = Triangle3::try_new(
        Point3::ORIGIN,
        Point3::new(2., 0., 0.),
        Point3::new(2., 2., 0.),
    )
    .unwrap();
    assert_eq!(face.normal(), Vector3::Z);
    let (t, weights) = face.ray_hit(ray3).unwrap();
    assert_eq!(t, 1.);
    assert_eq!(weights.weights(), [0.25, 0.5, 0.25]);
    assert!(
        face.ray_hit(Ray3::try_new(ray3.origin(), Vector3::Z).unwrap())
            .is_none()
    );
}

use vonk_geometry::{
    BoundingVolume, Centroid, Contains, Quad2, Quad3, Ray2, Ray3, RayCast, SampleSurface,
    SupportMap, SurfaceArea, Triangle2, Triangle3,
};
use vonk_math::{Point2, Point3, UnitInterval, UnitVector2, UnitVector3, Vector2, Vector3};

/// Checks that a concave perimeter uses an interior diagonal and a folded quad is rejected.
#[test]
fn quad_diagonals_handle_concavity_and_reject_folded_faces() {
    let a = Point2::ORIGIN;
    let c = Point2::new(4., 0.);
    let d = Point2::new(0., 4.);
    assert!(Quad2::try_new(a, Point2::new(1., 1.), c, d).is_some());
    assert!(Quad2::try_new(a, Point2::new(1., 0.), c, d).is_none());
    let a = Point3::ORIGIN;
    let b = Point3::new(1., 1., 0.);
    let c = Point3::new(4., 0., 0.);
    assert!(Quad3::try_new(a, b, c, b).is_none());
    assert!(Quad3::try_new(a, b, c, Point3::new(0., 4., 0.)).is_none());
}

/// Reconstructs a transverse ray hit from the reported weights in input vertex order.
#[test]
fn detailed_transverse_hits_reconstruct_in_vertex_order() {
    let a = Point3::ORIGIN;
    for scale in [1e-30, 1., 1e30] {
        let b = a + Vector3::X * scale;
        let c = a + Vector3::Y * scale;
        for (u, v) in [(b, c), (c, b)] {
            let t = Triangle3::try_new(a, u, v).unwrap();
            for (p, expected) in [
                (a, [1., 0., 0.]),
                (u, [0., 1., 0.]),
                (v, [0., 0., 1.]),
                (a + (u - a) * 0.25 + (v - a) * 0.5, [0.25, 0.25, 0.5]),
                (a + (u - a) * 0.5 + (v - a) * 0.5, [0., 0.5, 0.5]),
            ] {
                for h in [-1., 0., 1.] {
                    let ray = Ray3::try_new(
                        p + Vector3::Z * h,
                        if h > 0. { -Vector3::Z } else { Vector3::Z },
                    )
                    .unwrap();
                    let (d, w) = t.ray_hit(ray).unwrap();
                    assert_eq!(Some(d), t.ray_cast(ray));
                    assert_eq!(w.weights(), expected);
                    let [x, y, z] = t.vertices();
                    let q = Point3::from_array(std::array::from_fn(|i| {
                        w.interpolate(x.to_array()[i], y.to_array()[i], z.to_array()[i])
                    }));
                    assert_eq!(Some(q), ray.at(d));
                }
            }
            for ray in [
                Ray3::try_new(a, Vector3::X),
                Ray3::try_new(a + Vector3::Z, Vector3::Z),
            ] {
                assert!(t.ray_hit(ray.unwrap()).is_none());
            }
        }
    }
    let t = Triangle3::try_new(a, a + Vector3::X, a + Vector3::Y).unwrap();
    let ray = Ray3::try_new(Point3::new(0., 0., 1e-30), Vector3::new(1., 0., -1e-30)).unwrap();
    assert_eq!(t.ray_hit(ray).unwrap().1.weights(), [0., 1., 0.]);
    let ray = Ray3::try_new(Point3::new(0.5, 1e-30, 1.), -Vector3::Z).unwrap();
    assert_eq!(t.ray_hit(ray).unwrap().1.weights(), [0.5, 0.5, 1e-30]);
    let m = 2_f32.powi(60);
    let ray = Ray3::try_new(Point3::new(-m, 0., m), Vector3::X - Vector3::Z).unwrap();
    assert_eq!(t.ray_hit(ray).unwrap().1.weights(), [1., 0., 0.]);
    let other =
        Triangle3::try_new(a + Vector3::X + Vector3::Y, a + Vector3::Y, a + Vector3::X).unwrap();
    let shared = Ray3::try_new(Point3::new(0.5, 0.5, 1.), -Vector3::Z).unwrap();
    for face in [t, other] {
        assert_eq!(face.ray_hit(shared).unwrap().1.weights(), [0., 0.5, 0.5]);
    }
}

/// Uses barycentric coordinates to compare surface samples with their triangle geometry.
#[test]
fn barycentric_area_samples() {
    let t = Triangle3::try_new(
        Point3::ORIGIN,
        Point3::new(4., 0., 0.),
        Point3::new(0., 2., 0.),
    )
    .unwrap();
    let u = |x| UnitInterval::try_new(x).unwrap();
    assert_eq!(t.sample_surface([u(0.), u(1.)]), Some(Point3::ORIGIN));
    assert_eq!(t.sample_surface([u(1.), u(1.)]), Some(t.vertices()[2]));
    assert_eq!(
        t.sample_surface([u(0.25), u(0.5)]),
        Some(Point3::new(1., 0.5, 0.))
    );
    let mut left = 0;
    for i in 0..64 {
        let p = t
            .sample_surface([u((i as f32 + 0.5) / 64.), u(0.5)])
            .unwrap();
        assert!(p.x >= 0. && p.y >= 0. && p.x + 2. * p.y <= 4. && p.z == 0.);
        left += usize::from(p.x + 2. * p.y <= 2.);
    }
    assert_eq!(left, 16);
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
    let q = Quad3::try_new(
        Point3::ORIGIN,
        Point3::new(3., 0., 0.),
        Point3::new(0., 3., 0.),
        Point3::new(0., 0., 6.),
    )
    .unwrap();
    assert_eq!(q.surface_area(), 13.5);
    assert_eq!(q.centroid(), Point3::new(1. / 3., 1., 4. / 3.));
    assert_eq!(q.bounding_volume().unwrap().max(), Point3::new(3., 3., 6.));
}

/// Compares trait-based surface queries with the corresponding concrete results.
#[test]
fn surface_adapters_preserve_area_and_hits() {
    let t = Triangle3::try_new(
        Point3::ORIGIN,
        Point3::new(1., 0., 0.),
        Point3::new(0., 2., 0.),
    )
    .unwrap();
    assert_eq!(t.surface_area(), 1.);
    assert_eq!(t.centroid(), Point3::new(1. / 3., 2. / 3., 0.));
    assert_eq!(t.bounding_volume().unwrap().max(), Point3::new(1., 2., 0.));
    assert_eq!(
        t.support_point(UnitVector3::try_new(Vector3::Y).unwrap()),
        Some(Point3::new(0., 2., 0.))
    );
    let ray = Ray3::try_new(Point3::new(0., 0., 1.), -Vector3::Z).unwrap();
    assert_eq!(t.ray_cast(ray), t.ray_intersection(ray));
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

/// Checks the same surface hit from both face orientations and on their common diagonal.
#[test]
fn ray_hits_both_windings_and_shared_diagonal() {
    let o = Point3::ORIGIN;
    let a = Point3::new(2., 0., 0.);
    let b = Point3::new(0., 2., 0.);
    let ray = Ray3::try_new(Point3::new(1., 1., 2.), -Vector3::Z).unwrap();
    for t in [
        Triangle3::try_new(o, a, b).unwrap(),
        Triangle3::try_new(o, b, a).unwrap(),
    ] {
        assert_eq!(t.ray_intersection(ray), Some(2.));
        assert_eq!(t.closest_point(ray.origin()), Point3::new(1., 1., 0.));
        assert_eq!(t.distance(ray.origin()), 2.);
        assert_eq!(
            t.ray_intersection(Ray3::try_new(Point3::new(2., 2., 2.), -Vector3::Z).unwrap()),
            None
        );
    }
    let q = Quad3::try_new(o, a, Point3::new(2., 2., 2.), b).unwrap();
    assert_eq!(q.ray_intersection(ray), Some(1.));
    assert_eq!(
        q.triangles()[0].vertices()[2],
        q.triangles()[1].vertices()[1]
    );
}
