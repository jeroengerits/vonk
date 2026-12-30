//! Closed boxes include grazing hits and stationary axes on a face.
//! Sweep fixtures distinguish exact endpoint contact from a miss rounded to one.
//!
//! Frustum tests use depths zero and one for the near and far planes.

/// Checks that adjacent sweep times remain distinguishable before conversion to a unit fraction.
#[test]
fn wide_box_cast_preserves_nearby_times() {
    let a = Aabb2::try_new(Point2::from_array([0.; 2]), Point2::from_array([1.; 2])).unwrap();
    let b = Aabb2::try_new(Point2::from_array([2.; 2]), Point2::from_array([3.; 2])).unwrap();
    assert_eq!(a.shape_cast_f64(&b, [2.00000001; 2]), Some(1. / 2.00000001));
    assert_eq!(a.shape_cast_f64(&b, [0.999999999; 2]), None);
}

#[test]
fn closed_boxes_distinguish_tangency_separation_and_forward_entry() {
    use vonk_geometry::*;
    use vonk_math::*;
    macro_rules! boxes {
        ($a:ident,$o:ident,$p:ident,$v:ident,$ray:ident,$iso:ident,$r:ident,$points:expr,$axis:expr,$delta:expr) => {{
            let origin = $p::ORIGIN;
            let one = $v::ONE;
            let x = $v::X;
            let high = origin + 2. * one;
            let shape = $a::try_new(origin, high).unwrap();
            assert!($a::try_new(high, origin).is_none());
            assert_eq!($a::from_points(&$points), Some(shape));
            assert_eq!((shape.min(), shape.max()), (origin, high));
            assert_eq!(shape.center(), origin + one);
            assert_eq!(shape.half_extents(), one);
            let inside = origin + 0.5 * one;
            let outside = inside + 3. * x;
            assert!(shape.contains(inside) && shape.contains(high) && !shape.contains(outside));
            assert_eq!(shape.closest_point(inside), inside);
            assert_eq!(shape.distance(inside), 0.);
            assert_eq!(shape.closest_point(outside), inside + 1.5 * x);
            assert_eq!(shape.distance(outside), 1.5);
            let adjacent = $a::try_new(origin + 2. * $axis, high + 2. * $axis).unwrap();
            let gap = $a::try_new(origin + 2.25 * $axis, high + 2.25 * $axis).unwrap();
            assert!(shape.intersects(adjacent));
            assert!(!shape.intersects(gap));
            let target = $a::try_new(origin + 4. * x, high + 4. * x).unwrap();
            assert_eq!(shape.shape_cast_f64(&target, $delta), Some(0.5));
            assert_eq!(target.shape_cast_f64(&shape, $delta), None);
            let expanded = shape.try_expanded(0.5).unwrap();
            assert_eq!(
                (expanded.min(), expanded.max()),
                (origin - 0.5 * one, high + 0.5 * one)
            );
            let start = inside - 1.5 * x;
            let ray = $ray::try_new(start, x).unwrap();
            assert!(shape.intersects_ray(ray));
            assert_eq!(shape.ray_intersection(ray), Some(1.));
            let miss = $ray::try_new(start + 3. * $v::Y, x).unwrap();
            assert!(!shape.intersects_ray(miss));
            assert_eq!(shape.ray_intersection(miss), None);
            let pose = $iso::new(3. * x, $r::IDENTITY);
            assert_eq!(
                shape.transformed(pose).unwrap().center(),
                origin + one + 3. * x
            );
            assert_eq!(
                shape.transformed($iso::IDENTITY).unwrap().center(),
                origin + one
            );
            let obb = $o::try_new(origin, one, $r::IDENTITY).unwrap();
            assert_eq!(obb.center(), origin);
            assert_eq!(obb.rotation(), $r::IDENTITY);
            assert_eq!(obb.half_extents(), one);
            assert!(obb.contains(inside) && !obb.contains(outside));
            assert_eq!(obb.closest_point(inside), inside);
            assert_eq!(obb.distance(inside), 0.);
            assert_eq!(obb.closest_point(outside), inside + 0.5 * x);
            assert_eq!(obb.distance(outside), 2.5);
            assert_eq!(
                obb.ray_intersection($ray::try_new(start - x, x).unwrap()),
                Some(1.)
            );
            assert_eq!(obb.ray_intersection(miss), None);
            assert_eq!(obb.transformed($iso::IDENTITY).unwrap(), obb);
            assert_eq!(obb.transformed(pose).unwrap().center(), origin + 3. * x);
        }};
    }
    boxes!(
        Aabb2,
        Obb2,
        Point2,
        Vector2,
        Ray2,
        Isometry2,
        Rotation2,
        [Point2::ORIGIN, Point2::new(2., 0.), Point2::new(0., 2.)],
        Vector2::X,
        [4., 0.]
    );
    boxes!(
        Aabb3,
        Obb3,
        Point3,
        Vector3,
        Ray3,
        Isometry3,
        Rotation3,
        [
            Point3::ORIGIN,
            Point3::new(2., 0., 0.),
            Point3::new(0., 2., 0.),
            Point3::new(0., 0., 2.)
        ],
        Vector3::Z,
        [4., 0., 0.]
    );
    let small = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    assert!(small.intersects_ray(Ray2::try_new(Point2::new(-2., 0.), Vector2::X).unwrap()));
}

#[test]
fn identity_clip_has_asymmetric_depth_and_six_inward_planes() {
    use vonk_geometry::*;
    use vonk_math::*;
    let f = Frustum::try_new(Matrix4::IDENTITY).unwrap();
    assert!(Frustum::try_new(Matrix4::ZERO).is_none());
    let (x, y, z) = (Vector3::X, Vector3::Y, Vector3::Z);
    assert_eq!(f.planes().map(|p| p.normal()), [x, -x, y, -y, z, -z]);
    assert!(f.contains(Point3::new(0.5, 0.5, 0.5)));
    assert!(!f.contains(Point3::new(0.5, 0.5, -0.5)));
    for (depth, expected) in [(0., true), (2., true), (2.25, false)] {
        assert_eq!(
            f.intersects_sphere(Sphere::try_new(Point3::ORIGIN + depth * z, 1.).unwrap()),
            expected
        );
    }
    for (depth, expected) in [(0., true), (1., true), (1.25, false)] {
        let min = Point3::ORIGIN + depth * z;
        assert_eq!(
            f.intersects_aabb(Aabb3::try_new(min, min + Vector3::ONE).unwrap()),
            expected
        );
    }
}

use vonk_geometry::{
    Aabb2, Aabb3, BoundingVolume, Centroid, Contains, Distance, Frustum, Intersection, Intersects,
    Obb2, Obb3, Ray2, Ray3, RayCast, Rectangle, SampleInterior, SampleSurface, ShapeCast,
    SignedDistance, Sphere, SupportMap, SurfaceArea, Transformable, Volume,
};
use vonk_math::{
    Isometry2, Isometry3, Matrix4, Point2, Point3, Projection3, Radians, Rotation2, Rotation3,
    UnitInterval, UnitVector2, UnitVector3, Vector2, Vector3,
};

macro_rules! box_queries {
    ($module:ident, $box:ident, $point:ident, $vector:ident, $ray:ident, $d:literal) => {
        mod $module {
            use super::*;

            /// Separates forward intersection from the ability to store a single-precision distance.
            #[test]
            fn closed_forward_hits_include_unrepresentable_distances() {
                let o = $point::ORIGIN;
                let b = $box::try_new(o, o + $vector::ONE).unwrap();
                let ray = |p, v| $ray::try_new(p, v).unwrap();
                assert!(b.intersects_ray(ray(o + $vector::ONE * 0.5, $vector::X)));
                assert!(b.intersects_ray(ray(o - $vector::X, $vector::X)));
                assert!(b.intersects_ray(ray(o - $vector::X, $vector::X + $vector::Y)));
                assert!(!b.intersects_ray(ray(o - $vector::X, -$vector::X)));
                let far = o + $vector::X * f32::MAX;
                let target = $box::try_new(far, far).unwrap();
                let r = ray(o - $vector::X * f32::MAX, $vector::X);
                assert_eq!(target.ray_intersection(r), None);
                assert!(target.intersects_ray(r));
            }

            /// Checks both extrema of each axis after rounding an expanded box.
            #[test]
            fn expansion_rounds_outward_on_every_face() {
                let cube = |x: f32| {
                    $box::try_new($point::from_array([-x; $d]), $point::from_array([x; $d]))
                        .unwrap()
                };
                let b = cube(1.);
                assert_eq!(b.try_expanded(0.), Some(b));
                assert_eq!(b.try_expanded(f64::EPSILON), Some(cube(1_f32.next_up())));
                assert_eq!(cube(f32::MAX).try_expanded(1.), None);
                for padding in [-1., f64::NAN, f64::INFINITY, f64::MAX] {
                    assert_eq!(b.try_expanded(padding), None);
                }
            }
        }
    };
}
box_queries!(box2, Aabb2, Point2, Vector2, Ray2, 2);
box_queries!(box3, Aabb3, Point3, Vector3, Ray3, 3);

/// Uses a contact just outside the sweep to detect acceptance after narrowing time.
#[test]
fn sweep_rejects_miss_that_rounds_to_one() {
    let start = Point2::new(-1e-8, 0.);
    let a = Rectangle::try_new(start, start).unwrap();
    let b = Rectangle::try_new(Point2::new(1., 0.), Point2::new(2., 0.)).unwrap();
    assert_eq!(a.shape_cast(&b, Vector2::X), None);
}

/// Compares surface sample allocation with the relative lengths or areas of box features.
#[test]
fn unequal_edges_and_faces_are_weighted_by_measure() {
    let u = |x| UnitInterval::try_new(x).unwrap();
    let b = Rectangle::try_new(Point2::ORIGIN, Point2::new(1., 3.)).unwrap();
    let horizontal = (0..80)
        .filter(|&i| {
            let p = b.sample_surface(u((i as f32 + 0.5) / 80.)).unwrap();
            assert!(b.contains(p));
            p.y == 0. || p.y == 3.
        })
        .count();
    assert_eq!(horizontal, 20);
    assert_eq!(b.sample_interior([u(1.), u(0.)]), Some(Point2::new(1., 0.)));
    let a = Aabb3::try_new(Point3::ORIGIN, Point3::new(1., 2., 4.)).unwrap();
    let mut counts = [0; 3];
    for i in 0..280 {
        let p = a
            .sample_surface([u((i as f32 + 0.5) / 280.), u(0.5)])
            .unwrap();
        assert!(a.contains(p));
        if p.x == 0. || p.x == 1. {
            counts[0] += 1
        } else if p.y == 0. || p.y == 2. {
            counts[1] += 1
        } else {
            assert!(p.z == 0. || p.z == 4.);
            counts[2] += 1
        }
    }
    assert_eq!(counts, [160, 80, 40]);
    assert_eq!(a.sample_interior([u(0.5); 3]), Some(a.center()));
    assert!(a.contains(a.sample_surface([u(1.); 2]).unwrap()));
    let flat = Aabb3::try_new(Point3::ORIGIN, Point3::new(0., 1., 1.)).unwrap();
    assert!(flat.sample_surface([u(1.); 2]).is_some());
    assert_eq!(flat.sample_interior([u(0.); 3]), None);
    let point = Rectangle::try_new(Point2::ORIGIN, Point2::ORIGIN).unwrap();
    assert_eq!(point.sample_surface(u(0.)), None);
    assert_eq!(point.sample_interior([u(0.); 2]), None);
}

/// Exercises entry and exit on the boundaries of a finite translation.
#[test]
fn closed_slab_sweeps() {
    macro_rules! sweep {
        ($b:ty,$p:ident,$v:ident) => {
            let o = $p::ORIGIN;
            let x = $v::X;
            let y = $v::Y;
            let a = <$b>::try_new(o, o + x + y).unwrap();
            let b = <$b>::try_new(o + x * 3. + y, o + x * 4. + y).unwrap();
            assert_eq!(a.shape_cast(&b, x * 4.), UnitInterval::try_new(0.5));
            assert_eq!(a.shape_cast(&a, $v::ZERO), UnitInterval::try_new(0.));
            assert_eq!(a.shape_cast(&b, $v::ZERO), None);
            assert_eq!(a.shape_cast(&b, y), None);
            assert_eq!(a.shape_cast(&b, x * 2.), UnitInterval::try_new(1.));
            assert_eq!(a.shape_cast(&b, x * 2_f32.next_down()), None);
            assert_eq!(a.shape_cast(&b, x * f32::INFINITY), None);
            let c = <$b>::try_new(o + x * 3. + y * 3., o + x * 3. + y * 3.).unwrap();
            assert_eq!(a.shape_cast(&c, (x + y) * 2.), UnitInterval::try_new(1.));
            assert_eq!(a.shape_cast(&c, x * 1e20), None);
        };
    }
    sweep!(Aabb2, Point2, Vector2);
    sweep!(Aabb3, Point3, Vector3);
}

/// Checks closed containment and overlap for pairs of boxes.
#[test]
fn closed_box_pairs() {
    macro_rules! pairs {
        ($b:ty,$p:ident,$v:ident) => {
            let p = |x| $p::ORIGIN + $v::X * x;
            let a = <$b>::try_new(p(0.), p(2.)).unwrap();
            for (x, y, gap) in [
                (0., 2., 0.),
                (1., 1., 0.),
                (1., 3., 0.),
                (2., 4., 0.),
                (5., 6., 3.),
            ] {
                let b = <$b>::try_new(p(x), p(y)).unwrap();
                assert_eq!(a.contains_target(&b), y <= 2.);
                assert_eq!(a.distance_to(&b), gap);
                assert_eq!(b.distance_to(&a), gap);
                assert_eq!(a.intersects_with(&b), gap == 0.);
                assert_eq!(a.intersection_with(&b), <$b>::try_new(p(x), p(y.min(2.))));
                assert_eq!(a.intersection_with(&b), b.intersection_with(&a));
            }
        };
    }
    pairs!(Aabb2, Point2, Vector2);
    pairs!(Aabb3, Point3, Vector3);
}

/// Exercises support endpoints alongside distances on each side of the boundary.
#[test]
fn box_extrema_and_boundary_distance() {
    let b = Aabb3::try_new(Point3::ORIGIN, Point3::new(2., 4., 6.)).unwrap();
    assert_eq!(b.bounding_volume(), Some(b));
    assert_eq!(b.centroid(), Point3::new(1., 2., 3.));
    assert_eq!(b.signed_distance(b.center()), -1.);
    assert_eq!(b.signed_distance(Point3::new(5., 8., 6.)), 5.);
    let o = b.transformed(Isometry3::IDENTITY).unwrap();
    assert_eq!(o.signed_distance(o.center()), -1.);
    assert_eq!(
        (o.surface_area(), b.volume(), b.surface_area(), o.volume()),
        (88., 48., 88., 48.)
    );
    let d = UnitVector3::try_new(Vector3::new(1., -2., 1.)).unwrap();
    for p in [o.support_point(d), b.support_point(d)] {
        assert_eq!(p, Some(Point3::new(2., 0., 6.)));
    }
    let flat = Rectangle::try_new(Point2::ORIGIN, Point2::new(0., 4.)).unwrap();
    assert_eq!(flat.signed_distance(flat.center()), 0.);
    let rot = Rotation2::try_new(Radians::from_degrees(45.)).unwrap();
    let o = Obb2::try_new(Point2::new(5., 2.), Vector2::new(2., 1.), rot).unwrap();
    let dir = UnitVector2::try_new(Vector2::X).unwrap();
    let support = o.support_point(dir).unwrap();
    let bounds = o.bounding_volume().unwrap();
    for x in [-2., 2.] {
        for y in [-1., 1.] {
            let p = o.center() + rot * Vector2::new(x, y);
            assert!(p.x <= support.x + 1e-6);
            assert!(bounds.contains(p));
        }
    }
}

/// Checks projections when the query coordinate is much larger than the box.
#[test]
fn distant_queries_still_project_onto_the_box() {
    let b = Obb3::try_new(Point3::ORIGIN, Vector3::ONE, Rotation3::IDENTITY).unwrap();
    assert_eq!(
        b.closest_point(Point3::new(f32::MAX, 0., 0.)),
        Point3::new(1., 0., 0.)
    );
}

/// Distinguishes an infinite projection from a representable bounded frustum.
#[test]
fn missing_far_plane_prevents_finite_frustum_construction() {
    let camera = Projection3::perspective(Radians::from_degrees(90.), 1., 1., 1e12).unwrap();
    assert!(Frustum::try_new(camera.to_matrix4()).is_none());
}

/// Translates the camera to check that the frustum moves in world space.
#[test]
fn perspective_frustum_tracks_camera_translation() {
    let camera = Projection3::perspective(Radians::from_degrees(90.), 1., 1., 10.).unwrap();
    let view = Matrix4::from_translation(Vector3::new(-5., 0., 0.));
    let f = Frustum::try_new(camera.to_matrix4() * view).unwrap();
    assert_eq!(f.planes().len(), 6);
    assert!(f.contains(Point3::new(5., 0., -2.)));
    assert!(!f.contains(Point3::new(0., 0., -2.)));
    assert!(!f.contains(Point3::new(5., 0., -11.)));
    assert!(!f.contains(Point3::new(5., 0., 1.)));
}

/// Compares transformed box geometry with its enclosing axis-aligned bounds.
#[test]
fn enclosing_bounds_and_rigid_transforms() {
    assert!(Aabb2::from_points(&[Point2::ORIGIN, Point2::new(0., f32::NAN)]).is_none());
    let a = Point3::new(-1., 3., 1.);
    let b = Point3::new(1., -1., -3.);
    assert!(Aabb3::from_points(&[]).is_none());
    let bounds = Aabb3::from_points(&[a, b]).unwrap();
    assert_eq!(bounds.center(), Point3::new(0., 1., -1.));
    assert_eq!(bounds.half_extents(), Vector3::new(1., 2., 2.));
    let pose = Isometry3::new(Vector3::X, Rotation3::IDENTITY);
    let moved = bounds.transformed(pose).unwrap();
    assert_eq!(bounds.try_transform(&pose), Some(moved));
    assert_eq!(moved.try_transform(&Isometry3::IDENTITY), Some(moved));
    assert!(moved.contains(pose * a));
    let ray = Ray3::try_new(Point3::new(1., 1., 2.), -Vector3::Z).unwrap();
    assert_eq!(moved.ray_intersection(ray), Some(1.));
}

/// Distinguishes a ray parallel to a slab inside its interval from a parallel miss.
#[test]
fn box_slab_boundaries_and_parallel_rays() {
    macro_rules! closed {
        ($p:ident, $v:ident, $b:ident, $r:ident, $pose:ident) => {{
            let o = $p::ORIGIN;
            let flat = $b::try_new(o, o + $v::Y).unwrap();
            for (origin, dir, expected) in [
                (o + $v::X, -$v::X, Some(1.)),
                (o + $v::Y, $v::Y, Some(0.)),
                (o - $v::X, -$v::X, None),
                (o + $v::Y * 2., $v::X, None),
            ] {
                let ray = $r::try_new(origin, dir).unwrap();
                assert_eq!(flat.ray_intersection(ray), expected);
                assert_eq!(flat.ray_cast(ray), expected);
                assert_eq!(
                    flat.transformed($pose::IDENTITY).unwrap().ray_cast(ray),
                    expected
                );
            }
            let corner = $r::try_new(o - $v::X + $v::Y, $v::X - $v::Y).unwrap();
            assert!(flat.ray_cast(corner).is_some());
            let huge = $b::try_new(o - $v::X * f32::MAX, o + $v::X * f32::MAX).unwrap();
            assert_eq!(
                huge.ray_cast($r::try_new(huge.min(), $v::X).unwrap()),
                Some(0.)
            );
        }};
    }
    closed!(Point2, Vector2, Rectangle, Ray2, Isometry2);
    closed!(Point3, Vector3, Aabb3, Ray3, Isometry3);
    let b = Rectangle::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let ray = |x, y| Ray2::try_new(Point2::new(x, y), Vector2::new(-0., 1.)).unwrap();
    assert_eq!(b.ray_intersection(ray(0., -1.)), Some(1.));
    assert_eq!(b.ray_intersection(ray(1., 1.)), Some(0.));
    assert_eq!(b.ray_intersection(ray(3., 1.)), None);
    assert_eq!(b.ray_intersection(ray(1., 3.)), None);
    assert!(b.intersects(Aabb2::try_new(b.max(), b.max()).unwrap()));
    assert!(Aabb2::try_new(b.max(), b.min()).is_none());
    assert_eq!(b.closest_point(Point2::new(-1., 4.)), Point2::new(0., 2.));
}

/// Uses a rotated frame to check oriented-box containment and projection.
#[test]
fn oriented_bounds_use_local_coordinates() {
    let r = Rotation2::try_new(Radians::from_degrees(90.)).unwrap();
    let b = Obb2::try_new(Point2::new(1., 0.), Vector2::new(2., 0.5), r).unwrap();
    assert!(b.contains(Point2::new(1., 1.)));
    assert!(!b.contains(Point2::new(2., 0.)));
    let cube = Obb3::try_new(Point3::ORIGIN, Vector3::ONE, Rotation3::IDENTITY).unwrap();
    assert_eq!(cube.distance(Point3::new(3., 0., 0.)), 2.);
    assert!(Obb3::try_new(Point3::ORIGIN, -Vector3::ONE, Rotation3::IDENTITY).is_none());
}

/// Checks the near and far limits for the workspace's projection depth convention.
#[test]
fn frustum_uses_zero_to_one_depth() {
    let f = Frustum::try_new(
        Projection3::orthographic(-1., 1., -1., 1., 1., 2.)
            .unwrap()
            .to_matrix4(),
    )
    .unwrap();
    for z in [-1., -2.] {
        assert!(f.contains(Point3::new(1., 1., z)));
    }
    assert!(!f.contains(Point3::new(0., 0., -0.5)));
    assert!(!f.intersects_aabb(Aabb3::try_new(Point3::ORIGIN, Point3::new(1., 1., 1.)).unwrap()));
    assert!(f.intersects_sphere(Sphere::try_new(Point3::ORIGIN, 1.).unwrap()));
    assert!(Frustum::try_new(Matrix4::ZERO).is_none());
}
