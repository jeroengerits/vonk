//! Opposite quaternion signs describe the same rotation. The action on a
//! basis vector distinguishes a sign change from an actual change of pose.
//!
//! At gimbal lock the same orientation admits several angle triples. Rebuilding
//! the rotation checks the orientation independently of that choice.

use vonk_math::*;
const TOLERANCE: f32 = 1e-6;

#[test]
fn rotations_match_double_precision_reference_across_turns() {
    let v = Vector2::new(0.6, -0.8);
    for i in -5000..5000 {
        let angle = i as f32 * 0.125;
        let (s, c) = f64::from(angle).sin_cos();
        let expected = Vector2::new((0.6 * c + 0.8 * s) as f32, (0.6 * s - 0.8 * c) as f32);
        let r = Rotation2::try_new(Radians::new(angle)).unwrap();
        let actual = r * v;
        assert!(
            actual.abs_diff_eq(expected, TOLERANCE),
            "{angle}: {actual:?}"
        );
        assert!((actual.length() - 1.).abs() <= TOLERANCE);
        assert!((r.inverse() * actual).abs_diff_eq(v, TOLERANCE), "{angle}");
    }
}

#[test]
fn repeated_quarter_turns_keep_a_unit_direction() {
    let quarter = Rotation2::try_new(Radians::from_degrees(90.)).unwrap();
    let mut orientation = Rotation2::IDENTITY;
    for _ in 0..10_000 {
        orientation = quarter * orientation;
    }
    assert!((orientation * Vector2::X).abs_diff_eq(Vector2::X, TOLERANCE));
}

/// Checks interpolation at both endpoints as well as failure on invalid parameters.
#[test]
fn spatial_interpolation_preserves_endpoints_and_rejects_nonfinite_inputs() {
    let a = Rotation3::IDENTITY;
    let b = Rotation3::from_rotation_x(Radians::new(1.));
    assert_eq!(a.slerp(b, 1.), Some(b));
    assert_eq!(a.slerp(b, f32::NAN), None);
    assert_eq!(
        Rotation3::rotation_between(Vector3::X, 2. * Vector3::X),
        Some(a)
    );
    assert_eq!(
        AxisAngle::try_new(Vector3::X, Radians::new(f32::INFINITY)),
        None
    );
}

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
    assert!(Rotation3::rotation_between(Vector3::X, Vector3::splat(f32::NAN)).is_none());

    for v in [
        Vector3::X,
        Vector3::Y,
        Vector3::Z,
        Vector3::new(1., -2., 3.),
    ] {
        let r = Rotation3::rotation_between(v, -v).unwrap();
        assert!((r * v).abs_diff_eq(-v, TOLERANCE));
    }
}

/// Checks the angular bound and verifies that a close target is not overshot.
#[test]
fn rotate_towards_limits_angular_travel_and_stops_at_target() {
    let step = Radians::from_degrees(30.);
    let planar = Rotation2::rotation_between(Vector2::X, Vector2::Y).unwrap();
    let spatial = Rotation3::rotation_between(Vector3::X, Vector3::Y).unwrap();
    let (a, b) = (Rotation2::IDENTITY, Rotation3::IDENTITY);
    let x = 3.0_f32.sqrt() / 2.;
    assert!(
        (a.rotate_towards(planar, step).unwrap() * Vector2::X)
            .abs_diff_eq(Vector2::new(x, 0.5), TOLERANCE)
    );
    assert!(
        (b.rotate_towards(spatial, step).unwrap() * Vector3::X)
            .abs_diff_eq(Vector3::new(x, 0.5, 0.), TOLERANCE)
    );
    assert_eq!(a.rotate_towards(planar, Radians::new(PI)), Some(planar));
    assert_eq!(b.rotate_towards(spatial, Radians::new(PI)), Some(spatial));
    for invalid in [-step, Radians::new(f32::INFINITY), Radians::new(f32::NAN)] {
        assert!(a.rotate_towards(planar, invalid).is_none());
        assert!(b.rotate_towards(spatial, invalid).is_none());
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
/// Checks equivalent quaternion signs separately from invalid matrix inputs.
#[test]
fn antipodes_agree_and_invalid_matrices_fail() {
    let q = Rotation3::from_rotation_y(Radians::new(PI));
    let b = (-q.to_quaternion()).try_normalize().unwrap();
    assert_ne!(q, b);
    assert!(q.slerp(b, 0.5).unwrap().rotation_eq(q, TOLERANCE));
    assert!(q.nlerp(b, 0.5).unwrap().rotation_eq(q, TOLERANCE));
    assert!(
        Rotation3::try_from_matrix3(q.to_matrix3())
            .unwrap()
            .rotation_eq(q, TOLERANCE)
    );
    for m in [
        Matrix3::splat(f32::NAN),
        -Matrix3::IDENTITY,
        Matrix3::from_translation(Vector2::X),
    ] {
        assert!(Rotation3::try_from_matrix3(m).is_none());
    }
    let near = Rotation3::from_rotation_x(Radians::new(1e-5));
    assert!(
        Rotation3::IDENTITY
            .slerp(near, 0.5)
            .unwrap()
            .rotation_eq(Rotation3::from_rotation_x(Radians::new(5e-6)), TOLERANCE)
    );
}
/// Exercises intrinsic Euler order and the singular case where two axes align.
#[test]
fn intrinsic_orders_and_lock() {
    use EulerOrder::*;
    let r = Radians::new;
    for (order, i, j, k) in [
        (XYZ, 0, 1, 2),
        (XZY, 0, 2, 1),
        (YXZ, 1, 0, 2),
        (YZX, 1, 2, 0),
        (ZXY, 2, 0, 1),
        (ZYX, 2, 1, 0),
    ] {
        let rotations = [
            Matrix3::from_rotation_x,
            Matrix3::from_rotation_y,
            Matrix3::from_rotation_z,
        ];
        for b in [
            -PI / 2.,
            -PI / 2. + 0.0001,
            -0.7,
            0.,
            PI / 2. - 0.0001,
            PI / 2.,
        ] {
            let e = EulerAngles::try_new(order, r(0.4), r(b), r(-1.1)).unwrap();
            let m = rotations[i](0.4) * rotations[j](b) * rotations[k](-1.1);
            assert!(e.to_matrix3().abs_diff_eq(m, TOLERANCE));
            let out = EulerAngles::try_from_matrix3(order, m).unwrap();
            assert!(out.to_matrix3().abs_diff_eq(m, TOLERANCE), "{out:?}");
            if b.abs() == PI / 2. {
                assert_eq!(out.angles()[2], Radians::ZERO);
            }
        }
    }
}
/// Checks the chosen axis representative when multiple axis-angle forms are equivalent.
#[test]
fn canonical_axis() {
    let a = AxisAngle::from_rotation(Rotation3::IDENTITY);
    assert_eq!(a.axis().into_inner(), Vector3::X);
    assert!(AxisAngle::try_new(Vector3::ZERO, Radians::ZERO).is_none());
    let q = Quaternion::new(0., -1., 0., 0.).try_normalize().unwrap();
    let a = AxisAngle::from_rotation(q);
    assert_eq!(a.axis().into_inner(), Vector3::Y);
    assert_eq!(a.angle(), Radians::new(PI));
    assert!(a.to_rotation().rotation_eq(q, TOLERANCE));
}
