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
