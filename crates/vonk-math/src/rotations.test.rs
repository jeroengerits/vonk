//! Planar rotation, interpolation and matrix conversion.

use vonk_math::*;
const TOLERANCE: f32 = 1e-6;

/// Compares planar rotations through their action and a round trip through alternate representations.
#[test]
fn planar_rotations_preserve_length_and_round_trip() {
    let v = Vector2::new(3., 4.);
    for angle in [-2., 0., 0.5, 1., 2.] {
        let rotation = Rotation2::try_new(Radians::new(angle)).unwrap();
        let rotated = rotation.to_matrix2() * v;
        assert!((rotated.length() - 5.).abs() <= TOLERANCE);
        assert!((rotation.inverse() * rotated - v).length() <= TOLERANCE);
        assert!((rotated - v.rotate(angle)).length() <= TOLERANCE);
    }
}

/// Separates antiparallel unit directions from inputs that define no direction.
#[test]
fn rotation_between_handles_opposite_and_undefined_directions() {
    let half = Rotation2::rotation_between(Vector2::X, -Vector2::X).unwrap();
    assert_eq!(half.angle(), Radians::new(-PI));
    let quarter = Rotation2::IDENTITY.slerp(half, 0.5).unwrap();
    assert!((quarter * Vector2::X).abs_diff_eq(-Vector2::Y, TOLERANCE));
    assert!(Rotation2::rotation_between(Vector2::ZERO, Vector2::Y).is_none());
    assert!(Rotation2::rotation_between(Vector2::X, Vector2::splat(f32::NAN)).is_none());
}

/// Checks the angular bound and verifies that a close target is not overshot.
#[test]
fn rotate_towards_limits_angular_travel_and_stops_at_target() {
    let step = Radians::from_degrees(30.);
    let planar = Rotation2::rotation_between(Vector2::X, Vector2::Y).unwrap();
    let a = Rotation2::IDENTITY;
    let x = 3.0_f32.sqrt() / 2.;
    assert!(
        (a.rotate_towards(planar, step).unwrap() * Vector2::X)
            .abs_diff_eq(Vector2::new(x, 0.5), TOLERANCE)
    );
    assert_eq!(a.rotate_towards(planar, Radians::new(PI)), Some(planar));
    for invalid in [-step, Radians::new(f32::INFINITY), Radians::new(f32::NAN)] {
        assert!(a.rotate_towards(planar, invalid).is_none());
    }
}

/// Uses non-rotation linear maps to exercise checked planar conversion.
#[test]
fn planar_rotation_rejects_improper_matrices() {
    let q = Rotation2::try_new(Radians::from_degrees(90.)).unwrap();
    assert!(
        q.to_matrix2()
            .abs_diff_eq(Matrix2::from_array([[0., -1.], [1., 0.]]), TOLERANCE)
    );
    assert!((q * Vector2::X).approx_eq(Vector2::Y));
    assert!((q.inverse() * (q * Point2::new(2., 3.))).approx_eq(Point2::new(2., 3.)));
    assert!(Rotation2::try_from_matrix2(Matrix2::from_diagonal(Vector2::new(1., -1.))).is_none());
    assert!(Rotation2::try_new(Radians::new(f32::NAN)).is_none());
}
