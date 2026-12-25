//! Distant tangencies and exact sweep endpoints expose cancellation in contact
//! calculations. Fixed sample grids make distribution checks reproducible.

/// Checks that analytic casts on different primitives agree about the closed sweep interval.
#[test]
fn box_and_ball_casts_share_closed_motion_limits() {
    use vonk_geometry::Aabb2;
    let ball = |x| Circle::try_new(Point2::new(x, 0.), 1.).unwrap();
    let bounds =
        |x: f32| Aabb2::try_new(Point2::new(x - 1., -1.), Point2::new(x + 1., 1.)).unwrap();
    for (dx, expected) in [
        (2., Some(1.)),
        (1., None),
        (f64::NAN, None),
        (f64::INFINITY, None),
    ] {
        let d = [dx, 0.];
        assert_eq!(ball(0.).shape_cast_f64(&ball(4.), d), expected);
        assert_eq!(bounds(0.).shape_cast_f64(&bounds(4.), d), expected);
    }
}

/// Uses finite extreme speeds to check that rescaling preserves tangent and entry times.
#[test]
fn large_finite_displacements_preserve_entry_and_tangency() {
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let motion = [1e200, 0.];
    for (y, distance) in [(0., 1.), (2., 3.)] {
        let b = Circle::try_new(Point2::new(3., y), 1.).unwrap();
        let time = a.shape_cast_f64(&b, motion).unwrap();
        assert!((time * motion[0] - distance).abs() <= f64::from(TOLERANCE));
    }
    let miss = Circle::try_new(Point2::new(3., 3.), 1.).unwrap();
    assert_eq!(a.shape_cast_f64(&miss, motion), None);
}

/// Compares close ball contact times before conversion to single precision.
#[test]
fn wide_ball_cast_preserves_nearby_times() {
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let b = Circle::try_new(Point2::new(3., 0.), 1.).unwrap();
    assert!(a.shape_cast_f64(&b, [2.00000001, 0.]).unwrap() < 0.5);
    assert_eq!(a.shape_cast_f64(&b, [0.999999999, 0.]), None);
}

use vonk_geometry::{
    BoundingVolume, Capsule2, Centroid, Circle, Contains, Distance, Ellipse, Intersects,
    LineSegment2, Ray2, RayCast, SampleInterior, SampleSurface, ShapeCast, SignedDistance,
    SupportMap,
};
use vonk_math::{PI, Point2, UnitInterval, UnitVector2, Vector2};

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
    let p = Circle::try_new(Point2::ORIGIN, 0.).unwrap();
    let q = Circle::try_new(Point2::new(1., 0.), 0.).unwrap();
    assert_eq!(
        p.shape_cast(&q, Vector2::new(49., 0.)),
        UnitInterval::try_new(1. / 49.)
    );
}

/// Uses a sub-ulp displacement to check conservative outward-rounded bounds.
#[test]
fn tiny_translation_still_requires_outward_rounding() {
    let s = Circle::try_new(Point2::new(1., 0.), f32::MAX).unwrap();
    assert!(s.bounding_volume().is_none());
    assert!(
        s.support_point(UnitVector2::try_new(Vector2::X).unwrap())
            .is_none()
    );
    let c = Circle::try_new(Point2::new(1., 0.), 1e30).unwrap();
    assert_eq!(c.bounding_volume().unwrap().max().x, 1e30_f32.next_up());
}

/// Checks radial sample placement and uniform area weighting.
#[test]
fn uniform_radial_samples() {
    let u = |x| UnitInterval::try_new(x).unwrap();
    let c = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    assert_eq!(c.sample_surface(u(0.)), c.sample_surface(u(1.)));
    assert_eq!(c.area(), PI);
    for (t, direction) in [(0.25, Vector2::Y), (0.5, -Vector2::X), (0.75, -Vector2::Y)] {
        assert_eq!(c.sample_surface(u(t)), Some(Point2::ORIGIN + direction));
    }
    assert_eq!(
        c.sample_interior([u(0.), u(0.25)]),
        Some(Point2::new(0.5, 0.))
    );
    let mut moments = [0_f64; 2];
    for i in 0..128 {
        let t = u((i as f32 + 0.5) / 128.);
        let edge = c.sample_surface(t).unwrap().to_vector();
        let disk = c.sample_interior([t, t]).unwrap();
        assert!(c.contains(disk));
        assert!((edge.length() - 1.).abs() < TOLERANCE);
        moments[0] += f64::from(disk.to_vector().length()).powi(2);
        moments[1] += f64::from(edge.x);
    }
    for (m, expected) in moments.into_iter().zip([0.5, 0.]) {
        assert!((m / 128. - expected).abs() < f64::from(TOLERANCE));
    }
    let c = Circle::try_new(Point2::ORIGIN, 0.).unwrap();
    assert!(c.sample_surface(u(1.)).is_none() && c.sample_interior([u(0.); 2]).is_none());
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

const TOLERANCE: f32 = 1e-5;

#[test]
fn capsule_ray_contacts_include_sides_ends_and_inside_starts() {
    let axis = LineSegment2::try_new(Point2::ORIGIN, Point2::new(0., 2.)).unwrap();
    let capsule = Capsule2::try_new(axis, 1.).unwrap();
    for (x, y, direction, expected) in [
        (3., 1., -Vector2::X, Some(2.)),
        (0., 4., -Vector2::Y, Some(1.)),
        (0., 1., Vector2::Y, Some(0.)),
        (3., 1., Vector2::X, None),
    ] {
        let ray = Ray2::try_new(Point2::new(x, y), direction).unwrap();
        assert_eq!(capsule.ray_cast(ray), expected);
    }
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
    for (y, hit) in [(1., Some(1e10)), (2., None)] {
        assert_eq!(
            c.ray_intersection(Ray2::try_new(Point2::new(-1e10, y), Vector2::X).unwrap()),
            hit
        );
    }
    assert!(Circle::try_new(o, -1.).is_none());
    assert!(Circle::try_new(Point2::ORIGIN, f32::NAN).is_none());
}

/// Uses unequal radii so exchanging ellipse axes changes the answer.
#[test]
fn nonuniform_radii_use_each_axis() {
    let e = Ellipse::try_new(Point2::ORIGIN, Vector2::new(3., 1.)).unwrap();
    assert!(e.contains(Point2::new(3., 0.)));
    assert!(!e.contains(Point2::new(0., 2.)));
    assert_eq!(e.closest_point(Point2::new(4., 0.)), Point2::new(3., 0.));
    assert!(Ellipse::try_new(Point2::ORIGIN, Vector2::ZERO).is_none());
}
