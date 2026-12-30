//! Distant tangencies and exact sweep endpoints expose cancellation in contact
//! calculations. Fixed sample grids make distribution checks reproducible.
//!
//! Unequal radii expose swapped axes, while cap contacts distinguish a rounded
//! end from a flat face.

/// Checks that analytic casts on different primitives agree about the closed sweep interval.
#[test]
fn box_and_ball_casts_share_closed_motion_limits() {
    use vonk_geometry::Aabb3;
    let ball = |x| Sphere::try_new(Point3::new(x, 0., 0.), 1.).unwrap();
    let bounds = |x: f32| {
        Aabb3::try_new(Point3::new(x - 1., -1., -1.), Point3::new(x + 1., 1., 1.)).unwrap()
    };
    for (dx, expected) in [
        (4., Some(0.5)),
        (2., Some(1.)),
        (1., None),
        (f64::NAN, None),
        (f64::INFINITY, None),
    ] {
        let d = [dx, 0., 0.];
        assert_eq!(ball(0.).shape_cast_f64(&ball(4.), d), expected);
        assert_eq!(bounds(0.).shape_cast_f64(&bounds(4.), d), expected);
    }
}

/// Uses finite extreme speeds to check that rescaling preserves tangent and entry times.
#[test]
fn large_finite_displacements_preserve_entry_and_tangency() {
    let a = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    let motion = [1e200, 0., 0.];
    for (y, distance) in [(0., 1.), (2., 3.)] {
        let b = Sphere::try_new(Point3::new(3., y, 0.), 1.).unwrap();
        let time = a.shape_cast_f64(&b, motion).unwrap();
        assert!((time * motion[0] - distance).abs() <= f64::from(TOLERANCE));
    }
    let miss = Sphere::try_new(Point3::new(3., 3., 0.), 1.).unwrap();
    assert_eq!(a.shape_cast_f64(&miss, motion), None);
}

/// Compares close ball contact times before conversion to single precision.
#[test]
fn wide_ball_cast_preserves_nearby_times() {
    let a = Sphere::try_new(Point3::from_array([0.; 3]), 1.).unwrap();
    let b = Sphere::try_new(Point3::new(3., 0., 0.), 1.).unwrap();
    assert!(a.shape_cast_f64(&b, [2.00000001, 0., 0.]).unwrap() < 0.5);
    assert_eq!(a.shape_cast_f64(&b, [0.999999999, 0., 0.]), None);
}

#[test]
fn radial_queries_distinguish_caps_tangency_and_unequal_radii() {
    use vonk_geometry::*;
    use vonk_math::*;
    macro_rules! radial {
        ($p:ident,$v:ident,$ball:ident,$oval:ident,$seg:ident,$capsule:ident,$ray:ident,$iso:ident,$rotation:ident,$last:expr,$radii:expr,$delta:expr,$hit:expr,$oval_hit:expr) => {{
            let o = $p::ORIGIN;
            let x = $v::X;
            let q = o + 0.5 * $v::ONE;
            let ray = $ray::try_new(q - 1.5 * x, x).unwrap();
            let pose = $iso::new(4. * x, $rotation::IDENTITY);
            let ball = $ball::try_new(o, 1.).unwrap();
            assert!($ball::try_new(o, -1.).is_none());
            assert_eq!(ball.center(), o);
            assert_eq!(ball.radius(), 1.);
            let target = $ball::try_new(o + 4. * x, 1.).unwrap();
            assert!(ball.intersects($ball::try_new(o + 2. * $last, 1.).unwrap()));
            assert!(!ball.intersects(target));
            assert_eq!(ball.shape_cast_f64(&target, $delta), Some(0.5));
            assert_eq!(target.shape_cast_f64(&ball, $delta), None);
            assert_eq!(ball.transformed($iso::IDENTITY), Some(ball));
            assert_eq!(ball.transformed(pose), Some(target));
            assert!(ball.contains(q) && !ball.contains(o + 2. * x));
            assert_eq!(ball.closest_point(q), q);
            assert_eq!(ball.distance(q), 0.);
            assert_eq!(ball.closest_point(o + 2. * x), o + x);
            assert_eq!(ball.distance(o + 2. * x), 1.);
            assert!(ball.ray_intersection(ray).unwrap().approx_eq($hit));
            let segment = $seg::try_new(o, o + 2. * x).unwrap();
            let cap = $capsule::try_new(segment, 1.).unwrap();
            assert!($capsule::try_new(segment, -1.).is_none());
            assert_eq!(cap.radius(), 1.);
            assert_eq!(cap.axis(), segment);
            assert!(cap.contains(q) && !cap.contains(o + 4. * x));
            assert_eq!(cap.closest_point(q), q);
            assert_eq!(cap.distance(q), 0.);
            assert_eq!(cap.closest_point(o + 4. * x), o + 3. * x);
            assert_eq!(cap.distance(o + 4. * x), 1.);
            assert!(cap.ray_intersection(ray).unwrap().approx_eq($hit));
            assert_eq!(cap.transformed($iso::IDENTITY), Some(cap));
            assert_eq!(cap.transformed(pose).unwrap().axis().end(), o + 6. * x);
            let oval = $oval::try_new(o, $radii).unwrap();
            assert_eq!(oval.center(), o);
            assert_eq!(oval.radii(), $radii);
            let boundary = o + $radii.component_mul($last);
            let exterior = boundary + $last;
            assert!(oval.contains(boundary) && !oval.contains(exterior));
            assert_eq!(oval.closest_point(exterior), boundary);
            assert_eq!(oval.distance(exterior), 1.);
            assert!(oval.ray_intersection(ray).unwrap().approx_eq($oval_hit));
        }};
    }
    radial!(
        Point2,
        Vector2,
        Circle,
        Ellipse,
        LineSegment2,
        Capsule2,
        Ray2,
        Isometry2,
        Rotation2,
        Vector2::X,
        Vector2::new(1., 2.),
        [4., 0.],
        1. - 0.75_f32.sqrt(),
        1. - (15_f32 / 16.).sqrt()
    );
    radial!(
        Point3,
        Vector3,
        Sphere,
        Ellipsoid,
        LineSegment3,
        Capsule3,
        Ray3,
        Isometry3,
        Rotation3,
        Vector3::Z,
        Vector3::new(1., 2., 3.),
        [4., 0., 0.],
        1. - 0.5_f32.sqrt(),
        1. - (131_f32 / 144.).sqrt()
    );
    let ellipse = Ellipse::try_new(Point2::ORIGIN, Vector2::new(1., 2.)).unwrap();
    let outside = Point2::new(0., 3.);
    assert!(ellipse.contains(Point2::new(0., 2.)));
    assert!(!ellipse.contains(outside));
    assert_eq!(ellipse.closest_point(outside), Point2::new(0., 2.));
    assert_eq!(ellipse.distance(outside), 1.);
    assert!(ellipse.area().approx_eq(2. * PI));
    let ellipsoid = Ellipsoid::try_new(Point3::ORIGIN, Vector3::new(1., 2., 3.)).unwrap();
    assert!(ellipsoid.volume().approx_eq(8. * PI));
    let disk = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    assert!(disk.area().approx_eq(PI));
    assert_eq!(
        disk.ray_intersection(Ray2::try_new(Point2::new(-2., 0.), Vector2::X).unwrap()),
        Some(1.)
    );
    assert!(
        Sphere::try_new(Point3::ORIGIN, 1.)
            .unwrap()
            .volume()
            .approx_eq(4. * PI / 3.)
    );
}

#[test]
fn axial_solids_share_a_base_but_only_one_tapers() {
    use vonk_geometry::*;
    use vonk_math::*;
    let x = Vector3::X;
    let axis = LineSegment3::try_new(Point3::ORIGIN, Point3::ORIGIN + 2. * x).unwrap();
    let q = Point3::new(0.5, 0.5, 0.5);
    let ray = Ray3::try_new(q - 1.5 * x, x).unwrap();
    let outside = Point3::ORIGIN + 3. * x;
    macro_rules! axial {
        ($shape:ident,$volume:expr,$upper:expr) => {{
            let body = $shape::try_new(axis, 1.).unwrap();
            assert!($shape::try_new(axis, -1.).is_none());
            assert_eq!(body.axis(), axis);
            assert_eq!(body.radius(), 1.);
            assert!(body.contains(q));
            assert_eq!(body.contains(q + x), $upper);
            assert_eq!(body.closest_point(q), q);
            assert_eq!(body.distance(q), 0.);
            assert_eq!(body.closest_point(outside), axis.end());
            assert_eq!(body.distance(outside), 1.);
            assert_eq!(body.ray_intersection(ray), Some(1.));
            assert!(body.volume().approx_eq($volume));
            assert_eq!(body.transformed(Isometry3::IDENTITY), Some(body));
            let moved = body
                .transformed(Isometry3::new(x, Rotation3::IDENTITY))
                .unwrap();
            assert_eq!(moved.axis().end(), outside);
        }};
    }
    axial!(Cylinder, 2. * PI, true);
    axial!(Cone, 2. * PI / 3., false);
}

use vonk_geometry::{
    BoundingVolume, Capsule2, Capsule3, Centroid, Circle, Cone, Contains, Cylinder, Distance,
    Ellipse, Ellipsoid, Intersects, LineSegment2, LineSegment3, Ray2, Ray3, RayCast,
    SampleInterior, SampleSurface, ShapeCast, SignedDistance, Sphere, SupportMap, SurfaceArea,
    Volume,
};
use vonk_math::{PI, Point2, Point3, UnitInterval, UnitVector2, UnitVector3, Vector2, Vector3};

#[test]
fn tangent_motion_starts_outside_even_when_the_length_rounds_to_the_radius() {
    let disk = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let step = 2_f32.powi(-30);
    for (p, motion) in [
        (Point2::new(1., step), [0., -f64::from(step)]),
        (Point2::new(step, -1.), [-f64::from(step), 0.]),
    ] {
        let point = Circle::try_new(p, 0.).unwrap();
        assert_eq!(point.shape_cast_f64(&disk, motion), Some(1.));
        assert_eq!(point.shape_cast_f64(&disk, [0.; 2]), None);
        assert!(!disk.contains(p));
        assert!(!disk.intersects(point));
        assert_eq!(disk.distance(p), step * step / 2.);
        assert_eq!(disk.signed_distance(p), disk.distance(p));
        assert_eq!(disk.distance_to(&point), disk.distance(p));
    }
}

/// Checks zero-radius and final-instant contacts that must survive an inclusive cast.
#[test]
fn sweep_preserves_exact_endpoint_and_zero_radius_hits() {
    let a = Circle::try_new(Point2::ORIGIN, 2.).unwrap();
    let b = Circle::try_new(Point2::new(7., 0.), 2.).unwrap();
    assert_eq!(
        a.shape_cast(&b, Vector2::new(3., 0.)),
        UnitInterval::try_new(1.)
    );
    let p = Sphere::try_new(Point3::ORIGIN, 0.).unwrap();
    let q = Sphere::try_new(Point3::new(1., 0., 0.), 0.).unwrap();
    assert_eq!(
        p.shape_cast(&q, Vector3::new(49., 0., 0.)),
        UnitInterval::try_new(1. / 49.)
    );
}

/// Uses a sub-ulp displacement to check conservative outward-rounded bounds.
#[test]
fn tiny_translation_still_requires_outward_rounding() {
    let s = Sphere::try_new(Point3::new(1., 0., 0.), f32::MAX).unwrap();
    assert!(s.bounding_volume().is_none());
    assert!(
        s.support_point(UnitVector3::try_new(Vector3::X).unwrap())
            .is_none()
    );
    let c = Circle::try_new(Point2::new(1., 0.), 1e30).unwrap();
    assert_eq!(c.bounding_volume().unwrap().max().x, 1e30_f32.next_up());
}

/// Checks radial and axial sample placement against the primitives' geometry.
#[test]
fn uniform_radial_and_axial_samples() {
    let u = |x| UnitInterval::try_new(x).unwrap();
    let c = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let s = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    assert_eq!(c.sample_surface(u(0.)), c.sample_surface(u(1.)));
    assert_eq!(c.area(), PI);
    for (t, direction) in [(0.25, Vector2::Y), (0.5, -Vector2::X), (0.75, -Vector2::Y)] {
        assert_eq!(c.sample_surface(u(t)), Some(Point2::ORIGIN + direction));
    }
    assert_eq!(
        c.sample_interior([u(0.), u(0.25)]),
        Some(Point2::new(0.5, 0.))
    );
    assert_eq!(
        s.sample_interior([u(0.), u(0.), u(0.125)]),
        Some(Point3::new(0., 0., 0.5))
    );
    assert_eq!(
        s.sample_surface([u(1.), u(0.)]),
        Some(Point3::new(0., 0., -1.))
    );
    let mut moments = [0_f64; 4];
    for i in 0..128 {
        let t = u((i as f32 + 0.5) / 128.);
        let edge = c.sample_surface(t).unwrap().to_vector();
        let shell = s.sample_surface([t, t]).unwrap().to_vector();
        let disk = c.sample_interior([t, t]).unwrap();
        let ball = s.sample_interior([t, t, t]).unwrap();
        assert!(c.contains(disk) && s.contains(ball));
        assert!((edge.length() - 1.).abs() < TOLERANCE && (shell.length() - 1.).abs() < TOLERANCE);
        moments[0] += f64::from(disk.to_vector().length()).powi(2);
        moments[1] += f64::from(ball.to_vector().length()).powi(3);
        moments[2] += f64::from(edge.x);
        moments[3] += f64::from(shell.z);
    }
    for (m, expected) in moments.into_iter().zip([0.5, 0.5, 0., 0.]) {
        assert!((m / 128. - expected).abs() < f64::from(TOLERANCE));
    }
    let c = Circle::try_new(Point2::ORIGIN, 0.).unwrap();
    assert!(c.sample_surface(u(1.)).is_none() && c.sample_interior([u(0.); 2]).is_none());
    let s = Sphere::try_new(Point3::ORIGIN, 0.).unwrap();
    assert!(s.sample_surface([u(0.); 2]).is_none() && s.sample_interior([u(0.); 3]).is_none());
    assert_eq!(
        Circle::try_new(Point2::new(f32::MAX, 0.), 1.)
            .unwrap()
            .sample_surface(u(0.)),
        None
    );
}

/// Exercises analytic first hits from inside, outside and on the ball boundary.
#[test]
fn ball_first_contacts() {
    macro_rules! sweep {
        ($b:ty,$p:ident,$v:ident) => {
            let o = $p::ORIGIN;
            let x = $v::X;
            let a = <$b>::try_new(o, 1.).unwrap();
            let b = <$b>::try_new(o + x * 4., 1.).unwrap();
            let tangent = <$b>::try_new(o + x * 2. + $v::Y * 2., 1.).unwrap();
            assert_eq!(a.shape_cast(&b, x * 4.), UnitInterval::try_new(0.5));
            assert_eq!(a.shape_cast(&b, x * 2.), UnitInterval::try_new(1.));
            assert_eq!(a.shape_cast(&b, x * 2_f32.next_down()), None);
            assert_eq!(a.shape_cast(&b, x * 1e20), UnitInterval::try_new(2e-20));
            assert_eq!(a.shape_cast(&tangent, x * 4.), UnitInterval::try_new(0.5));
            assert_eq!(a.shape_cast(&a, $v::ZERO), UnitInterval::try_new(0.));
            assert_eq!(a.shape_cast(&b, $v::ZERO), None);
            assert_eq!(a.shape_cast(&b, -x), None);
            assert_eq!(a.shape_cast(&a, x * f32::NAN), None);
        };
    }
    sweep!(Circle, Point2, Vector2);
    sweep!(Sphere, Point3, Vector3);
}

/// Checks containment, distance and intersection at closed ball boundaries.
#[test]
fn closed_ball_pairs() {
    macro_rules! pairs {
        ($b:ty,$p:ident,$v:ident) => {
            let a = <$b>::try_new($p::ORIGIN, 2.).unwrap();
            assert!(a.contains_target(&a));
            for (x, gap) in [(1., 0.), (2., 0.), (3., 0.), (4., 1.)] {
                let b = <$b>::try_new($p::ORIGIN + $v::X * x, 1.).unwrap();
                assert_eq!(a.contains_target(&b), x == 1.);
                assert!(!b.contains_target(&a));
                assert_eq!(a.distance_to(&b), gap);
                assert_eq!(b.distance_to(&a), gap);
                assert_eq!(a.intersects_with(&b), gap == 0.);
            }
        };
    }
    pairs!(Circle, Point2, Vector2);
    pairs!(Sphere, Point3, Vector3);
}

/// Distinguishes conservative finite support bounds from extrema too large to represent.
#[test]
fn curved_extrema_round_outward_and_reject_overflow() {
    let x = UnitVector2::try_new(Vector2::X).unwrap();
    let c = Circle::try_new(Point2::new(16777216., 0.), 1.).unwrap();
    assert_eq!(c.bounding_volume().unwrap().max().x, 16777218.);
    assert_eq!(c.signed_distance(c.center()), -1.);
    let large = Circle::try_new(Point2::new(f32::MAX, 0.), 1.).unwrap();
    assert!(large.bounding_volume().is_none());
    assert!(large.support_point(x).is_none());
    let e = Ellipse::try_new(Point2::ORIGIN, Vector2::new(2., 3.)).unwrap();
    assert_eq!(e.support_point(x), Some(Point2::new(2., 0.)));
    assert_eq!(e.bounding_volume().unwrap().max(), Point2::new(2., 3.));
    let axis = LineSegment2::try_new(Point2::ORIGIN, Point2::new(1., 0.)).unwrap();
    let cap = Capsule2::try_new(axis, 0.).unwrap();
    assert_eq!(cap.signed_distance(cap.centroid()), 0.);
    assert_eq!(cap.support_point(x), Some(axis.end()));
}

/// Checks measures and support points against shapes with known dimensions.
#[test]
fn solid_measures_and_extrema() {
    let axis = LineSegment3::try_new(Point3::ORIGIN, Point3::new(0., 0., 4.)).unwrap();
    let cone = Cone::try_new(axis, 3.).unwrap();
    let cylinder = Cylinder::try_new(axis, 3.).unwrap();
    let cap = Capsule3::try_new(axis, 3.).unwrap();
    let sphere = Sphere::try_new(Point3::ORIGIN, 3.).unwrap();
    assert_eq!(cone.centroid(), Point3::new(0., 0., 1.));
    assert_eq!(cylinder.centroid(), axis.centroid());
    assert_eq!(cap.signed_distance(axis.centroid()), -3.);
    assert_eq!(sphere.signed_distance(axis.end()), 1.);
    for (a, k) in [
        (cone.surface_area(), 24.),
        (cylinder.surface_area(), 42.),
        (cap.surface_area(), 60.),
        (cap.volume(), 72.),
        (sphere.surface_area(), 36.),
    ] {
        assert!((a - k * std::f32::consts::PI).abs() <= 2. * TOLERANCE);
    }
    let d = UnitVector3::try_new(Vector3::Z).unwrap();
    let e = Ellipsoid::try_new(Point3::ORIGIN, Vector3::new(1., 2., 3.)).unwrap();
    assert_eq!(Volume::volume(&e), e.volume());
    assert_eq!(Volume::volume(&sphere), sphere.volume());
    assert_eq!(Volume::volume(&cone), cone.volume());
    assert_eq!(Volume::volume(&cylinder), cylinder.volume());
    for (p, b, z) in [
        (cone.support_point(d), cone.bounding_volume(), 4.),
        (cylinder.support_point(d), cylinder.bounding_volume(), 4.),
        (cap.support_point(d), cap.bounding_volume(), 7.),
        (e.support_point(d), e.bounding_volume(), 3.),
        (sphere.support_point(d), sphere.bounding_volume(), 3.),
    ] {
        assert_eq!(p.unwrap().z, z);
        assert_eq!(b.unwrap().max().z, z);
    }
    assert_eq!(
        cone.bounding_volume().unwrap().min(),
        Point3::new(-3., -3., 0.)
    );
}

const TOLERANCE: f32 = 1e-5;

/// Offsets the ray far from the origin to expose cancellation near the silhouette.
#[test]
fn distant_axial_shapes_distinguish_tangents_from_misses() {
    let axis = LineSegment3::try_new(Point3::ORIGIN, Point3::new(0., 0., 2.)).unwrap();
    let tube = Cylinder::try_new(axis, 1.).unwrap();
    let cone = Cone::try_new(axis, 2.).unwrap();
    let capsule = Capsule3::try_new(axis, 1.).unwrap();
    for (y, expected) in [(1., Some(1e10)), (2., None)] {
        let ray = Ray3::try_new(Point3::new(-1e10, y, 1.), 4. * Vector3::X).unwrap();
        assert_eq!(tube.ray_intersection(ray), expected);
        assert_eq!(cone.ray_intersection(ray), expected);
        assert_eq!(capsule.ray_intersection(ray), expected);
    }
}

/// Separates lateral, cap and tip hits on finite axial solids.
#[test]
fn ray_hits_sides_caps_and_apex() {
    let o = Point3::ORIGIN;
    let sphere = Capsule3::try_new(LineSegment3::try_new(o, o).unwrap(), 1.).unwrap();
    let incoming = Ray3::try_new(Point3::new(2., 0., 0.), -Vector3::X).unwrap();
    assert_eq!(sphere.ray_intersection(incoming), Some(1.));
    let axis = LineSegment3::try_new(Point3::ORIGIN, Point3::new(0., 0., 2.)).unwrap();
    let cone = Cone::try_new(axis, 1.).unwrap();
    let tube = Cylinder::try_new(axis, 1.).unwrap();
    let capsule = Capsule3::try_new(axis, 1.).unwrap();
    let above = Ray3::try_new(Point3::new(0., 0., 4.), -Vector3::Z).unwrap();
    assert_eq!((tube.axis(), tube.radius()), (axis, 1.));
    assert_eq!((capsule.axis(), capsule.radius()), (axis, 1.));
    assert_eq!(tube.closest_point(Point3::new(0., 0., -1.)), o);
    assert_eq!(
        tube.closest_point(Point3::new(3., 0., -1.)),
        Point3::new(1., 0., 0.)
    );
    let high = Point3::new(0., 0., 4.);
    for dir in [Vector3::X, Vector3::Z] {
        assert_eq!(
            tube.ray_intersection(Ray3::try_new(high, dir).unwrap()),
            None
        );
    }
    let late = Ray3::try_new(Point3::new(4., 0., 1.), Vector3::new(-1., 0., 1.)).unwrap();
    assert_eq!(tube.ray_intersection(late), None);
    let down = Ray3::try_new(Point3::new(0.5, 0., 2.), -Vector3::Z).unwrap();
    assert_eq!(cone.ray_intersection(down), Some(1.));
    let side = Ray3::try_new(Point3::new(3., 0., 1.), -Vector3::X).unwrap();
    let behind = Ray3::try_new(Point3::new(3., 0., 1.), Vector3::X).unwrap();
    assert_eq!(cone.ray_intersection(above), Some(2.));
    assert_eq!(tube.ray_intersection(above), Some(2.));
    assert_eq!(capsule.ray_intersection(above), Some(1.));
    assert_eq!(tube.ray_cast(above), tube.ray_intersection(above));
    assert_eq!(cone.ray_cast(above), cone.ray_intersection(above));
    assert_eq!(capsule.ray_cast(above), capsule.ray_intersection(above));
    assert_eq!(cone.ray_intersection(side), Some(2.5));
    assert_eq!(tube.ray_intersection(side), Some(2.));
    assert_eq!(capsule.ray_intersection(side), Some(2.));
    assert_eq!(cone.ray_intersection(behind), None);
    assert_eq!(tube.ray_intersection(behind), None);
    assert_eq!(capsule.ray_intersection(behind), None);
    let inside = Ray3::try_new(Point3::new(0., 0., 1.), Vector3::Z).unwrap();
    assert_eq!(cone.ray_intersection(inside), Some(0.));
    assert_eq!(tube.ray_intersection(inside), Some(0.));
    assert_eq!(capsule.ray_intersection(inside), Some(0.));
}

/// Checks an elliptical closest point using orthogonality instead of repeating the solver.
#[test]
fn ellipse_projection_is_orthogonal_to_the_tangent() {
    let e = Ellipse::try_new(Point2::ORIGIN, Vector2::new(2., 1.)).unwrap();
    assert_eq!(e.center(), Point2::ORIGIN);
    assert_eq!(e.radii(), Vector2::new(2., 1.));
    assert_eq!(e.area(), 2. * PI);
    assert_eq!(e.closest_point(Point2::ORIGIN), Point2::ORIGIN);
    let q = e.closest_point(Point2::new(2., 2.));
    assert!((q.x * q.x / 4. + q.y * q.y - 1.).abs() < TOLERANCE);
    assert!(((2. - q.x) * q.y - (2. - q.y) * q.x / 4.).abs() < TOLERANCE);
    let tiny = Ellipse::try_new(Point2::ORIGIN, Vector2::new(f32::from_bits(1), f32::MAX)).unwrap();
    assert_eq!(tiny.closest_point(Point2::new(2., 0.)).x, f32::from_bits(1));
    let ray = Ray2::try_new(Point2::new(-5., 0.), Vector2::X).unwrap();
    assert_eq!(e.ray_intersection(ray), Some(3.));
}

/// Exercises exact tangency alongside nearby misses for round primitives.
#[test]
fn round_shapes_include_tangencies() {
    let o = Point2::ORIGIN;
    let c = Circle::try_new(o, 1.).unwrap();
    assert!(c.intersects(Circle::try_new(Point2::new(2., 0.), 1.).unwrap()));
    assert_eq!(c.closest_point(Point2::new(2., 0.)), Point2::new(1., 0.));
    let cap = Capsule2::try_new(LineSegment2::try_new(o, o).unwrap(), 1.).unwrap();
    assert_eq!(cap.distance(Point2::new(3., 4.)), 4.);
    let sphere = Sphere::try_new(Point3::ORIGIN, 1.).unwrap();
    for (y, hit) in [(1., Some(1e10)), (2., None)] {
        assert_eq!(
            sphere.ray_intersection(Ray3::try_new(Point3::new(-1e10, y, 0.), Vector3::X).unwrap()),
            hit
        );
    }
    assert!(Circle::try_new(o, -1.).is_none());
    assert!(Sphere::try_new(Point3::ORIGIN, f32::NAN).is_none());
}

/// Uses unequal radii so exchanging ellipsoid axes changes the answer.
#[test]
fn nonuniform_radii_use_each_axis() {
    let e = Ellipse::try_new(Point2::ORIGIN, Vector2::new(3., 1.)).unwrap();
    assert!(e.contains(Point2::new(3., 0.)));
    assert!(!e.contains(Point2::new(0., 2.)));
    assert_eq!(e.closest_point(Point2::new(4., 0.)), Point2::new(3., 0.));
    let ball = Ellipsoid::try_new(Point3::ORIGIN, Vector3::new(2., 1., 3.)).unwrap();
    assert!((ball.volume() - 8. * PI).abs() < TOLERANCE);
    assert_eq!(ball.distance(Point3::new(0., 0., 5.)), 2.);
    assert!(Ellipsoid::try_new(Point3::ORIGIN, Vector3::ZERO).is_none());
}

/// Compares axial cross-sections of cylinders, cones and round-ended capsules.
#[test]
fn capped_shapes_distinguish_tapers_and_round_ends() {
    let o = Point3::ORIGIN;
    let top = Point3::new(0., 0., 2.);
    let axis = LineSegment3::try_new(o, top).unwrap();
    let tube = Cylinder::try_new(axis, 1.).unwrap();
    let cone = Cone::try_new(axis, 1.).unwrap();
    let cap = Capsule3::try_new(axis, 1.).unwrap();
    assert!(cone.contains(top));
    assert!(cone.contains(Point3::new(0.5, 0., 1.)));
    assert!(!cone.contains(Point3::new(1., 0., 1.)));
    assert!(tube.contains(Point3::new(1., 0., 1.)));
    let end = Point3::new(0., 0., 3.);
    assert_eq!(tube.closest_point(end), top);
    assert_eq!(
        tube.closest_point(Point3::new(2., 0., 3.)),
        Point3::new(1., 0., 2.)
    );
    let up = UnitVector3::try_new(Vector3::Z).unwrap();
    assert_eq!(tube.support_point(up), Some(top));
    assert_eq!(cone.support_point(up), Some(top));
    assert!(cap.contains(end));
    assert_eq!(tube.distance(end), 1.);
    assert_eq!(cone.closest_point(end), top);
    assert!(Cylinder::try_new(LineSegment3::try_new(o, o).unwrap(), 1.).is_none());
    assert!(Cone::try_new(axis, 0.).is_none());
}
