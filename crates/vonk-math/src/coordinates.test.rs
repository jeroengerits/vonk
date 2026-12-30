//! Exterior barycentric weights can be large and opposite in sign, so
//! preserving the third vertex's contribution depends on cancellation order.
//!
//! Samples near an edge retain a small third weight even when subtracting the
//! first two rounded weights from one would erase it.

use vonk_math::*;

#[test]
fn barycentric_coordinates_match_scaled_cartesian_grid() {
    for i in 0..10_000 {
        let x = (i % 100 - 25) as f32 / 64.;
        let y = (i / 100 - 25) as f32 / 64.;
        let scale = 2_f32.powi(i % 241 - 120);
        let a = Point2::ORIGIN;
        let b = Point2::new(scale, 0.);
        let c = Point2::new(0., -scale);
        let p = Point2::new(x * scale, -y * scale);
        let w = Barycentric::try_from_triangle(p, a, b, c).unwrap();
        assert_eq!(w.weights(), [1. - x - y, x, y], "{i}");
        assert_eq!(
            Barycentric::try_from_triangle(p, c, b, a)
                .unwrap()
                .weights(),
            [y, x, 1. - x - y]
        );
    }
}

const TOLERANCE: f32 = 1e-6;

#[test]
fn weighted_triangle_keeps_vertex_order() {
    let edge = Barycentric::try_new(0., 1.).unwrap();
    assert_eq!(edge.weights(), [0., 1., 0.]);
    let p = Point2::new(0.25, 0.25);
    let b =
        Barycentric::try_from_triangle(p, Point2::ORIGIN, Point2::new(1., 0.), Point2::new(0., 1.))
            .unwrap();
    assert_eq!(b.weights(), [0.5, 0.25, 0.25]);
    let areas = Barycentric::try_from_signed_areas([1., 2., 3.], 6.).unwrap();
    assert_eq!(areas.weights(), [1. / 6., 1. / 3., 0.5]);
    let blend = Barycentric::try_new(0.25, 0.5).unwrap();
    assert_eq!(blend.weights(), [0.25, 0.5, 0.25]);
    assert_eq!(blend.interpolate(0., 1., 0.5), 0.625);
}

#[test]
fn inclined_radius_distinguishes_planar_and_full_lengths() {
    let xy = Vector2::new(1.25, 2.5);
    let xyz = xy.extend(3.75);
    let p = Polar::from_cartesian(xy).unwrap();
    assert!(p.radius().approx_eq(7.8125_f32.sqrt()));
    assert!(p.angle().to_radians().approx_eq(1.1071488));
    let cylinder = Cylindrical::from_cartesian(xyz).unwrap();
    assert_eq!(cylinder.planar(), p);
    assert_eq!(cylinder.height(), 3.75);
    let sphere = Spherical::from_cartesian(xyz).unwrap();
    assert!(sphere.radius().approx_eq(21.875_f32.sqrt()));
    assert!(sphere.azimuth().approx_eq(p.angle()));
    assert!(
        sphere
            .elevation()
            .to_radians()
            .approx_eq((3. / 5_f32.sqrt()).atan())
    );
    let a = Radians::new(0.5);
    let e = Radians::new(-0.25);
    let planar = Polar::try_new(2., a).unwrap();
    assert_eq!(planar.radius(), 2.);
    assert!(planar.angle().approx_eq(a));
    let expected = Vector2::new(1.7551651, 0.9588511);
    assert!(planar.to_cartesian().abs_diff_eq(expected, TOLERANCE));
    let column = Cylindrical::try_new(planar, 0.5).unwrap();
    assert_eq!(column.planar(), planar);
    assert_eq!(column.height(), 0.5);
    assert!(
        column
            .to_cartesian()
            .abs_diff_eq(expected.extend(0.5), TOLERANCE)
    );
    let globe = Spherical::try_new(2., a, e).unwrap();
    assert_eq!(globe.radius(), 2.);
    assert!(globe.azimuth().approx_eq(a));
    assert_eq!(globe.elevation(), e);
    assert!(
        globe
            .to_cartesian()
            .abs_diff_eq(Vector3::new(1.7006013, 0.9290427, -0.49480793), TOLERANCE)
    );
}

#[test]
fn positions_and_extents_preserve_order_across_conversions() {
    macro_rules! check {
        ($p:ident,$v:ident,$size:ident,$other:expr,$distance:expr,$mid:expr,$($x:expr),+) => {{
            let a = [$($x),+];
            let v = $v::new($($x),+);
            assert_eq!($p::new($($x),+).to_array(),a);
            assert_eq!($p::from_array(a).to_vector(),v);
            assert_eq!($p::from_vector(v).to_array(),a);
            let point = $p::from_vector($v::X);
            assert_eq!(point.to_vector(),$v::X);
            assert_eq!(point.to_array(),$v::X.to_array());
            assert_eq!(point.distance($other),$distance);
            assert_eq!(point.lerp($other,0.5),$mid);
            let size = $size::new($($x),+);
            assert_eq!(size.to_array(),a);
            assert_eq!($size::from_vector(v),size);
            assert_eq!(size.to_vector(),v);
            assert!(!size.is_empty());
        }};
    }
    check!(
        Point2,
        Vector2,
        Size2,
        Point2::new(4., 4.),
        5.,
        Point2::new(2.5, 2.),
        1.25,
        2.5
    );
    check!(
        Point3,
        Vector3,
        Size3,
        Point3::new(3., 3., 6.),
        7.,
        Point3::new(2., 1.5, 3.),
        1.25,
        2.5,
        3.75
    );
    assert!(Size3::new(1.25_f32, 2.5, 0.).is_empty());
}

#[test]
fn weighted_coordinates_divide_only_positions() {
    macro_rules! check {
        ($h:ident,$p:ident,$v:ident,$input:expr) => {{
            let v = $input;
            let d = $h::from_direction(v);
            assert_eq!(d.try_direction(), Some(v));
            assert_eq!(d.try_point(), None);
            assert_eq!(d.to_vector(), v.extend(0.));
            let point = $p::from_vector($v::X);
            let unit = $h::from_point(point);
            assert_eq!(unit.to_vector(), $v::X.extend(1.));
            assert_eq!(unit.try_point(), Some(point));
            assert_eq!(unit.try_direction(), None);
            let weighted = $h::new(v, 0.5);
            assert_eq!(weighted.to_vector(), v.extend(0.5));
            assert_eq!(weighted.try_point(), Some($p::from_vector(2. * v)));
            assert_eq!(weighted.try_direction(), None);
        }};
    }
    check!(Homogeneous2, Point2, Vector2, Vector2::new(1.25, 2.5));
    check!(Homogeneous3, Point3, Vector3, Vector3::new(1.25, 2.5, 3.75));
}

/// Checks signed barycentric weights near an edge under reversal of winding.
#[test]
fn signed_areas_preserve_winding_and_near_edge_weights() {
    for sign in [1., -1.] {
        let w = Barycentric::try_from_signed_areas([sign, sign, 2e-30 * sign], 2. * sign).unwrap();
        assert_eq!(w.weights(), [0.5, 0.5, 1e-30]);
    }
    for total in [
        0.,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
    ] {
        assert_eq!(
            Barycentric::try_from_signed_areas([1., 0., 0.], total),
            None
        );
    }
    for area in [f64::NAN, f64::INFINITY, f64::MAX] {
        assert_eq!(Barycentric::try_from_signed_areas([0., area, 1.], 1.), None);
    }
}

/// Reconstructs positions after conversion through alternate coordinate systems.
#[test]
fn coordinate_round_trips() {
    let y = Polar::from_cartesian(Vector2::Y).unwrap();
    assert!(y.angle().to_radians().approx_eq(PI / 2.));
    assert!(y.to_cartesian().approx_eq(Vector2::Y));
    assert!(Polar::try_new(-1., Radians::ZERO).is_none());
    assert_eq!(
        Spherical::from_cartesian(Vector3::Z).unwrap().azimuth(),
        Radians::ZERO
    );
    for i in -12..=12 {
        let a = Vector3::new(i as f32 / 12., 0.5, -1.);
        assert!(
            Spherical::from_cartesian(a)
                .unwrap()
                .to_cartesian()
                .abs_diff_eq(a, TOLERANCE)
        );
        assert!(
            Cylindrical::from_cartesian(a)
                .unwrap()
                .to_cartesian()
                .abs_diff_eq(a, TOLERANCE)
        );
    }
}

/// Exercises canonical angular coordinates where a direction is undefined on the axis.
#[test]
fn axial_coordinates_have_canonical_angles_and_signed_height() {
    let pole = Spherical::from_cartesian(Vector3::new(0., 0., -3.)).unwrap();
    assert_eq!(pole.radius(), 3.);
    assert_eq!(pole.azimuth(), Radians::ZERO);
    assert!(pole.elevation().to_radians().approx_eq(-PI / 2.));
    assert_eq!(pole.to_cartesian(), Vector3::new(0., 0., -3.));
    let zero = Spherical::try_new(0., Radians::new(1.), Radians::new(-1.)).unwrap();
    assert_eq!(zero.elevation(), Radians::ZERO);
    assert_eq!(zero.azimuth(), Radians::ZERO);
    assert!(Spherical::try_new(1., Radians::ZERO, Radians::new(PI)).is_none());
    let c = Cylindrical::from_cartesian(Vector3::new(3., 4., -2.)).unwrap();
    assert_eq!(c.planar().radius(), 5.);
    assert_eq!(c.height(), -2.);
}

/// Distinguishes a displacement from a position using the homogeneous weight.
#[test]
fn homogeneous_weights_distinguish_positions_from_directions() {
    let m = Matrix3::from_translation(Vector2::Y);
    let direction = Homogeneous2::from_direction(Vector2::X);
    let point = Homogeneous2::from_point(Point2::new(1., 0.));
    assert!(direction.try_point().is_none());
    assert!(point.try_direction().is_none());
    assert_eq!((m * direction).try_direction(), Some(Vector2::X));
    assert_eq!((m * point).to_vector(), Vector3::new(1., 1., 1.));
    let m = Matrix4::from_translation(Vector3::Z);
    let direction = Homogeneous3::from_direction(Vector3::Y);
    let point = Homogeneous3::from_point(Point3::new(0., 1., 0.));
    assert_eq!((m * direction).try_direction(), Some(Vector3::Y));
    assert_eq!((m * point).to_vector(), Vector4::new(0., 1., 1., 1.));
    assert!(
        Homogeneous3::from_direction(Vector3::splat(f32::NAN))
            .try_direction()
            .is_none()
    );
    assert!(
        Homogeneous2::new(Vector2::ONE, f32::from_bits(1))
            .try_point()
            .is_none()
    );
    assert_eq!(
        Homogeneous3::new(Vector3::ONE, 2.).try_point(),
        Some(Point3::from_vector(Vector3::splat(0.5)))
    );
}

#[test]
fn projective_transform_preserves_weight_until_division() {
    let m = Matrix3::from_array([[1., 0., 3.], [0., 1., 0.], [1., 0., 1.]]);
    let result = m * Homogeneous2::from_point(Point2::new(1., 6.));
    assert_eq!(result.to_vector().to_array(), [4., 6., 2.]);
    assert_eq!(result.try_point(), Some(Point2::new(2., 3.)));
}

/// Separates valid negative exterior weights from undefined weights on a degenerate triangle.
#[test]
fn exterior_weights_and_degenerate_triangles() {
    let a = Point2::ORIGIN;
    let b = Point2::new(1., 0.);
    let c = Point2::new(0., 1.);
    let p = Point2::new(1., 1.);
    let w = Barycentric::try_from_triangle(p, a, b, c).unwrap();
    assert_eq!(w.weights(), [-1., 1., 1.]);
    assert_eq!(w.interpolate(1., 2., 4.), 5.);
    assert!(Barycentric::try_from_triangle(p, a, a, c).is_none());
}

/// Uses opposing exterior contributions to check reconstruction of the remaining vertex.
#[test]
fn opposite_exterior_weights_preserve_the_remaining_vertex() {
    let w = Barycentric::try_new(1e25, -1e25).unwrap();
    assert_eq!(w.weights()[2], 1.);
    assert_eq!(w.interpolate(0., 0., 7.), 7.);
    let tiny = 1e-10;
    let near_edge = Barycentric::try_from_triangle(
        Point2::new(0.5, tiny),
        Point2::ORIGIN,
        Point2::new(1., 0.),
        Point2::new(0., 1.),
    )
    .unwrap();
    assert!((near_edge.weights()[2] / tiny - 1.).abs() < 1e-6);
}
