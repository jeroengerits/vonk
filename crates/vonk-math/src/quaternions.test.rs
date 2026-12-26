//! Raw quaternion arithmetic uses component equality. Rotation tests also
//! compare transformed directions because opposite signs encode the same turn.
//!
//! Rotating basis vectors checks that the matrix and quaternion use the same
//! handedness and column-vector convention.

const TOLERANCE: f32 = 1e-6;

mod quaternion {
    use vonk_math::Quaternion;

    const A: Quaternion = Quaternion::new(1.0, -2.0, 3.0, 4.0);
    const B: Quaternion = Quaternion::new(-2.0, 1.0, 4.0, -3.0);

    /// Distinguishes the default raw quaternion from the identity unit rotation.
    #[test]
    fn default_returns_zero() {
        assert_eq!(Quaternion::default(), Quaternion::ZERO);
    }

    /// Uses distinct components to check scalar-last array storage.
    #[test]
    fn arrays_follow_xyzw_order() {
        assert_eq!(A.to_array(), [1.0, -2.0, 3.0, 4.0]);
        assert_eq!(Quaternion::from_array([-2.0, 1.0, 4.0, -3.0]), B);
        assert_eq!(Quaternion::ZERO.to_array(), [0.0; 4]);
        assert_eq!(Quaternion::IDENTITY.to_array(), [0.0, 0.0, 0.0, 1.0]);
    }

    /// Checks elementwise arithmetic without conflating it with Hamilton multiplication.
    #[test]
    fn arithmetic_pairs_matching_components() {
        assert_eq!(A + B, Quaternion::new(-1.0, -1.0, 7.0, 1.0));
        assert_eq!(A - B, Quaternion::new(3.0, -3.0, -1.0, 7.0));
        assert_eq!(A * -2.0, Quaternion::new(-2.0, 4.0, -6.0, -8.0));
        assert_eq!(A / 2.0, Quaternion::new(0.5, -1.0, 1.5, 2.0));
    }

    // Reversing the factors changes the sign of the cross product term.
    /// Uses noncommuting factors to detect reversal of a quaternion product.
    #[test]
    fn mul_preserves_operand_order() {
        assert_eq!(A * B, Quaternion::new(-22.0, 0.0, 4.0, -20.0));
        assert_eq!(B * A, Quaternion::new(0.0, 20.0, 10.0, -20.0));
        assert_eq!(A * Quaternion::IDENTITY, A);
        assert_eq!(Quaternion::IDENTITY * A, A);
    }

    /// Checks the sign of the real component separately from the imaginary components.
    #[test]
    fn conjugate_negates_only_the_imaginary_part() {
        assert_eq!(A.conjugate(), Quaternion::new(-1.0, 2.0, -3.0, 4.0));
        assert_eq!(A * A.conjugate(), Quaternion::new(0.0, 0.0, 0.0, 30.0));
    }

    /// Includes a nonzero scalar part so a three-component norm cannot pass.
    #[test]
    fn dot_and_length_use_all_four_components() {
        assert_eq!(A.dot(B), -4.0);
        assert_eq!(A.length_squared(), 30.0);
        assert!((A.length() - 30.0_f32.sqrt()).abs() <= super::TOLERANCE);
    }

    // A unit input would let conjugation alone pass as the inverse.
    /// Checks left and right inverse products for a non-unit quaternion.
    #[test]
    fn inverse_undoes_multiplication_on_both_sides() {
        let inverse = A.try_inverse().unwrap();
        assert!((A * inverse).abs_diff_eq(Quaternion::IDENTITY, super::TOLERANCE));
        assert!((inverse * A).abs_diff_eq(Quaternion::IDENTITY, super::TOLERANCE));
    }

    // Squaring these magnitudes in f32 loses the scale needed for normalization.
    /// Normalizes finite inputs whose squared length is outside single-precision range.
    #[test]
    fn normalization_handles_extreme_finite_magnitudes() {
        let expected = Quaternion::new(0.5, -0.5, 0.5, 0.5);
        for scale in [f32::MIN_POSITIVE, 1.0, f32::MAX] {
            let input = Quaternion::new(scale, -scale, scale, scale);
            let unit = input.try_normalize().unwrap();
            assert!(unit.to_quaternion().abs_diff_eq(expected, super::TOLERANCE));
        }
    }

    // The squared norm may fall outside the f32 range even when the inverse fits.
    /// Inverts extreme finite components without rounding the squared norm prematurely.
    #[test]
    fn inverse_handles_extreme_finite_magnitudes() {
        for magnitude in [f32::MIN_POSITIVE, f32::MAX] {
            let input = Quaternion::new(magnitude, 0.0, 0.0, 0.0);
            let inverse = input.try_inverse().unwrap();
            assert!((input * inverse).abs_diff_eq(Quaternion::IDENTITY, super::TOLERANCE));
        }
    }

    // The smallest subnormal has a direction but no finite f32 reciprocal.
    /// Distinguishes a nonzero quaternion from one with a representable reciprocal.
    #[test]
    fn inverse_rejects_an_unrepresentable_result() {
        let input = Quaternion::new(0.0, 0.0, 0.0, f32::from_bits(1));
        assert_eq!(input.try_inverse(), None);
        assert_eq!(
            input.try_normalize().unwrap().to_quaternion(),
            Quaternion::IDENTITY
        );
    }

    /// Checks undefined inverses and directions for zero or nonfinite data.
    #[test]
    fn inverse_and_normalization_reject_invalid_inputs() {
        for input in [
            Quaternion::ZERO,
            Quaternion::new(f32::INFINITY, 0.0, 0.0, 1.0),
            Quaternion::new(1.0, 0.0, 0.0, f32::NAN),
        ] {
            assert_eq!(input.try_inverse(), None);
            assert_eq!(input.try_normalize(), None);
        }
    }
}

mod unit_quaternion {
    use std::f32::consts::{FRAC_PI_2, TAU};
    use vonk_math::{Quaternion, Radians, UnitQuaternion, Vector3};

    const INPUT: Vector3 = Vector3::new(1.0, -2.0, 3.0);

    /// Checks that a default unit quaternion leaves every direction unchanged.
    #[test]
    fn default_returns_identity() {
        assert_eq!(UnitQuaternion::default(), UnitQuaternion::IDENTITY);
        assert_eq!(
            UnitQuaternion::IDENTITY.to_quaternion(),
            Quaternion::IDENTITY
        );
        assert_eq!(UnitQuaternion::IDENTITY * INPUT, INPUT);
    }

    /// Exercises rejection of an undefined angle on the X-axis constructor.
    #[test]
    #[should_panic(expected = "rotation angle must be finite")]
    fn from_rotation_x_rejects_nan() {
        let _ = UnitQuaternion::from_rotation_x(Radians::new(f32::NAN));
    }

    /// Exercises rejection of unbounded positive angular input on the Y axis.
    #[test]
    #[should_panic(expected = "rotation angle must be finite")]
    fn from_rotation_y_rejects_infinity() {
        let _ = UnitQuaternion::from_rotation_y(Radians::new(f32::INFINITY));
    }

    /// Exercises rejection of unbounded negative angular input on the Z axis.
    #[test]
    #[should_panic(expected = "rotation angle must be finite")]
    fn from_rotation_z_rejects_negative_infinity() {
        let _ = UnitQuaternion::from_rotation_z(Radians::new(f32::NEG_INFINITY));
    }

    /// Uses rotated basis directions to check right-handed axis constructors.
    #[test]
    fn axis_rotations_are_right_handed() {
        let angle = Radians::new(FRAC_PI_2);
        let x = UnitQuaternion::from_rotation_x(angle);
        let y = UnitQuaternion::from_rotation_y(angle);
        let z = UnitQuaternion::from_rotation_z(angle);
        assert!((x * Vector3::Y).abs_diff_eq(Vector3::Z, super::TOLERANCE));
        assert!((y * Vector3::Z).abs_diff_eq(Vector3::X, super::TOLERANCE));
        assert!((z * Vector3::X).abs_diff_eq(Vector3::Y, super::TOLERANCE));
    }

    // A third of a turn around the space diagonal cycles the axes, giving
    // an expected result independent of the quaternion construction formula.
    /// Varies axis length without changing the rotation it represents.
    #[test]
    fn axis_angle_accepts_non_unit_axes() {
        let angle = Radians::new(TAU / 3.0);
        let rotation = UnitQuaternion::try_from_axis_angle(Vector3::splat(2.0), angle).unwrap();
        assert!((rotation * INPUT).abs_diff_eq(Vector3::new(3.0, 1.0, -2.0), super::TOLERANCE));
    }

    /// Distinguishes a valid axis direction from degenerate or nonfinite axis-angle data.
    #[test]
    fn axis_angle_rejects_invalid_inputs() {
        let angle = Radians::new(FRAC_PI_2);
        for axis in [
            Vector3::ZERO,
            Vector3::splat(f32::INFINITY),
            Vector3::splat(f32::NAN),
        ] {
            assert_eq!(UnitQuaternion::try_from_axis_angle(axis, angle), None);
        }
        for value in [f32::NAN, f32::INFINITY] {
            assert_eq!(
                UnitQuaternion::try_from_axis_angle(Vector3::X, Radians::new(value)),
                None
            );
        }
    }

    /// Checks equivalence of antipodal quaternion representatives through their action.
    #[test]
    fn negating_all_components_preserves_the_rotation() {
        let q = Quaternion::new(0.5, 0.5, 0.5, 0.5);
        let expected = Vector3::new(3.0, 1.0, -2.0);
        for input in [q, -q] {
            let unit: UnitQuaternion = input.try_normalize().unwrap();
            assert!((unit * INPUT).abs_diff_eq(expected, super::TOLERANCE));
        }
    }

    /// Compares a product's action with applying its right operand first.
    #[test]
    fn mul_composes_right_to_left() {
        let angle = Radians::new(FRAC_PI_2);
        let x = UnitQuaternion::from_rotation_x(angle);
        let z = UnitQuaternion::from_rotation_z(angle);
        assert!((x * z * Vector3::X).abs_diff_eq(Vector3::Z, super::TOLERANCE));
        assert!((z * x * Vector3::X).abs_diff_eq(Vector3::Y, super::TOLERANCE));
    }

    // Repeated products amplify rounding drift that a single step can hide.
    /// Checks the unit-length invariant after many rotations are combined.
    #[test]
    fn repeated_composition_preserves_unit_length() {
        let step = UnitQuaternion::from_rotation_z(Radians::from_degrees(1.0));
        let mut rotation = UnitQuaternion::IDENTITY;
        for _ in 0..360 {
            rotation = step * rotation;
        }
        assert!((rotation.to_quaternion().length() - 1.0).abs() <= super::TOLERANCE);
    }

    /// Restores a direction by applying the inverse after the rotation.
    #[test]
    fn inverse_reverses_the_rotation() {
        let rotation = UnitQuaternion::from_rotation_z(Radians::new(FRAC_PI_2));
        let rotated = Vector3::new(2.0, 1.0, 3.0);
        assert!((rotation.inverse() * rotated).abs_diff_eq(INPUT, super::TOLERANCE));
    }

    /// Compares quaternion action with its row-stored matrix acting on a column vector.
    #[test]
    fn to_matrix3_rotates_column_vectors() {
        let rotation = UnitQuaternion::from_rotation_y(Radians::new(FRAC_PI_2));
        let expected = Vector3::new(3.0, -2.0, -1.0);
        assert!((rotation.to_matrix3() * INPUT).abs_diff_eq(expected, super::TOLERANCE));
    }
}
