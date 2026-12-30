//! Component arithmetic, geometric operations and batch updates in 2D through 4D.
//!
//! Arithmetic fixtures use exactly representable inputs and independent
//! expectations. Rounded geometric results use a small absolute tolerance.
//!
//! Nearly dependent input directions test whether the computed frame stays
//! orthogonal when very little of the second vector survives projection.

const TOLERANCE: f32 = 1e-6;

#[test]
fn critical_angle_and_invalid_refraction_inputs() {
    let v = Vector2::new(3., -4.);
    for bad in [
        Vector2::ZERO,
        Vector2::splat(f32::NAN),
        Vector2::splat(f32::INFINITY),
    ] {
        assert_eq!(bad.refract(Vector2::Y, 1.), None);
        assert_eq!(v.refract(bad, 1.), None);
    }
    for ratio in [f32::NAN, f32::INFINITY, -1., -0.] {
        assert_eq!(v.refract(Vector2::Y, ratio), None);
    }
    let ratio = 5_f32 / 3.;
    for scale in [f32::from_bits(1), 1., f32::MAX / 8.] {
        let ray = v * scale;
        let n = Vector2::Y * scale;
        assert!(ray.refract(n, ratio.next_down()).unwrap().y < 0.);
        assert_eq!(ray.refract(n, ratio.next_up()), None);
        assert_eq!(ray.refract(-ray, f32::MAX), ray.try_normalize());
    }
}

#[test]
fn grazing_refraction_preserves_direction_at_equal_indices() {
    for v in [Vector2::new(3., 4.), Vector2::ONE, Vector2::new(-7., 13.)] {
        let n = v.perp();
        let incident = v.try_normalize().unwrap();
        assert_eq!(v.refract(n, 1.), Some(incident), "{v:?}");
        assert_eq!(v.refract(n, 1_f32.next_up()), None);
        assert!(v.refract(n, 1_f32.next_down()).unwrap().dot(n) < 0.);
    }
}

#[test]
fn normalization_matches_wide_hypotenuse_across_binary_exponents() {
    for i in 0_u32..10_000 {
        let x = f32::from_bits(1 + i * 212_993);
        let y = f32::from_bits(0x7f7f_ffff - i * 211_111);
        let v = Vector2::new(x, -y);
        let length = f64::from(x).hypot(f64::from(y));
        let expected = Vector2::new(
            (f64::from(x) / length) as f32,
            (-f64::from(y) / length) as f32,
        );
        let unit = v.try_normalize().unwrap();
        assert!(unit.abs_diff_eq(expected, TOLERANCE), "{i}: {v:?}");
        assert!((unit.length() - 1.).abs() <= TOLERANCE, "{i}");
        assert!(unit.dot(unit.perp()).abs() <= TOLERANCE, "{i}");
        assert_eq!(v.dot(unit), unit.dot(v));
    }
}

/// Uses unequal input lengths to check spherical interpolation independently of magnitude.
#[test]
fn spherical_interpolation_normalizes_both_endpoints() {
    macro_rules! endpoints {
        ($vector:ident) => {{
            use vonk_math::$vector;
            let a = 2. * $vector::X;
            let b = 3. * $vector::Y;
            assert_eq!(a.slerp(b, 0.), Some($vector::X));
            assert_eq!(a.slerp(b, 1.), Some($vector::Y));
            assert_eq!(a.slerp(a, 0.5), Some($vector::X));
            assert_eq!(a.slerp($vector::ZERO, 1.), None);
            assert_eq!($vector::ZERO.slerp(b, 0.), None);
            assert_eq!(a.slerp(-a, 0.5), None);
            assert_eq!(a.slerp(b, f32::NAN), None);
            let mid = a.slerp(b, 0.5).unwrap();
            assert!(
                (mid - ($vector::X + $vector::Y) * std::f32::consts::FRAC_1_SQRT_2).length()
                    < TOLERANCE
            );
        }};
    }
    endpoints!(Vector2);
    endpoints!(Vector3);
    endpoints!(Vector4);
}

/// Checks a positive typed angle against the orientation of the planar basis.
#[test]
fn typed_quarter_turn_is_counterclockwise() {
    use vonk_math::{Radians, Vector2};
    let rotated = Vector2::X.rotate_angle(Radians::from_degrees(90.));
    assert!((rotated - Vector2::Y).length() < TOLERANCE);
}

macro_rules! vector_tests {
    ($vector:ident) => {
        /// Checks the additive identity for each generated vector dimension.
        #[test]
        fn default_returns_zero() {
            assert_eq!($vector::default(), $vector::ZERO);
        }

        /// Uses distinct coordinates to detect an axis mix-up in addition.
        #[test]
        fn add_sums_matching_components() {
            assert_eq!(A + B, SUM);
        }

        /// Checks component order and operand signs in subtraction.
        #[test]
        fn sub_subtracts_matching_components() {
            assert_eq!(A - B, DIFFERENCE);
        }

        /// Checks right-hand scalar multiplication on every coordinate.
        #[test]
        fn mul_scales_each_component() {
            assert_eq!(A * -2.0_f32, PRODUCT);
        }

        /// Uses an exact power-of-two divisor to isolate component division.
        #[test]
        fn div_halves_each_component() {
            assert_eq!(A / 2.0_f32, QUOTIENT);
        }

        /// Checks sign reversal without permuting coordinates.
        #[test]
        fn neg_reverses_each_sign() {
            assert_eq!(-A, NEGATED);
        }

        /// Checks the stored value after in-place addition.
        #[test]
        fn add_assign_stores_sum() {
            let mut v = A;
            v += B;
            assert_eq!(v, SUM);
        }

        /// Checks the stored value after in-place subtraction.
        #[test]
        fn sub_assign_stores_difference() {
            let mut v = A;
            v -= B;
            assert_eq!(v, DIFFERENCE);
        }

        /// Checks the stored value after in-place scalar multiplication.
        #[test]
        fn mul_assign_stores_product() {
            let mut v = A;
            v *= -2.0_f32;
            assert_eq!(v, PRODUCT);
        }

        /// Checks the stored value after in-place scalar division.
        #[test]
        fn div_assign_stores_quotient() {
            let mut v = A;
            v /= 2.0_f32;
            assert_eq!(v, QUOTIENT);
        }

        /// Checks the scalar-on-the-left operator against the expected vector.
        #[test]
        fn scalar_mul_scales_each_component() {
            assert_eq!(-2.0_f32 * A, PRODUCT);
        }

        /// Exercises exceptional components and divisors under floating-point arithmetic.
        #[test]
        fn division_follows_ieee_rules() {
            let positive = $vector::X / 0.0;
            let mut negative = $vector::X;
            negative /= -0.0;
            assert_eq!(positive.x, f32::INFINITY);
            assert_eq!(negative.x, f32::NEG_INFINITY);
            assert!(positive.y.is_nan() && negative.y.is_nan());
            assert!((A * f32::NAN).x.is_nan());
        }
    };
}

macro_rules! component_tests {
    ($vector:ident, $size:literal, $array:expr) => {
        /// Round-trips distinguishable coordinates in axis order.
        #[test]
        fn arrays_follow_axis_order() {
            const ARRAY: [f32; $size] = A.to_array();
            const VECTOR: $vector = $vector::from_array($array);
            assert_eq!(ARRAY, $array);
            assert_eq!(VECTOR, A);
            assert_eq!($vector::from($array), A);
            assert_eq!(<[f32; $size]>::from(A), $array);
        }

        /// Checks that a scalar fills every coordinate, including the final one.
        #[test]
        fn splat_repeats_a_scalar() {
            const REPEATED: $vector = $vector::splat(-3.5);
            assert_eq!(REPEATED.to_array(), [-3.5; $size]);
            assert_eq!($vector::ONE.to_array(), [1.0; $size]);
        }

        /// Includes invalid values in different components to check whole-vector predicates.
        #[test]
        fn classification_checks_every_component() {
            assert!(A.is_finite() && !A.is_nan());
            for index in 0..$size {
                let mut values = $array;
                values[index] = f32::INFINITY;
                let infinite = $vector::from_array(values);
                assert!(!infinite.is_finite() && !infinite.is_nan());
                values[index] = f32::NAN;
                let nan = $vector::from_array(values);
                assert!(!nan.is_finite() && nan.is_nan());
            }
        }

        /// Checks tolerance at the component level rather than only on the vector length.
        #[test]
        fn absolute_tolerance_applies_per_component() {
            let near = A + $vector::Y * 0.25;
            assert_ne!(A, near);
            assert!(A.abs_diff_eq(near, 0.25));
            assert!(!A.abs_diff_eq(near, 0.125));
            for invalid in [-1.0, f32::NAN, f32::INFINITY] {
                assert!(!A.abs_diff_eq(A, invalid));
            }
            let infinite = $vector::splat(f32::INFINITY);
            assert!(infinite.abs_diff_eq(infinite, 0.0));
            assert!(!infinite.abs_diff_eq(-infinite, 1.0));
            let nan = $vector::splat(f32::NAN);
            assert!(!nan.abs_diff_eq(nan, 0.0));
        }

        /// Compares component extrema and magnitudes using inputs with different signs.
        #[test]
        fn component_bounds_and_absolute_values() {
            assert_eq!(A.abs(), ABSOLUTE);
            assert_eq!(A.min(B), MINIMUM);
            assert_eq!(A.max(B), MAXIMUM);
            assert_eq!(A.clamp($vector::splat(-3.0), $vector::splat(4.0)), CLAMPED);
        }

        /// Uses different scale factors so a single uniform factor cannot pass.
        #[test]
        fn component_scaling_pairs_matching_axes() {
            assert_eq!(A.component_mul(B), PAIR_PRODUCT);
            assert_eq!(PAIR_PRODUCT.component_div(B), A);
        }

        /// Exercises rounding on positive and negative vector components.
        #[test]
        fn rounding_handles_both_signs() {
            assert_eq!(QUOTIENT.floor(), FLOOR);
            assert_eq!(QUOTIENT.ceil(), CEIL);
            assert_eq!(QUOTIENT.round(), ROUND);
        }
    };
}

macro_rules! geometry_tests {
    ($vector:ident, $dimensions:literal) => {
        #[test]
        fn component_functions_preserve_distinct_axis_values() {
            let x = $vector::X;
            let values = $vector::splat(4.) - x * 3.;
            assert_eq!(values.recip(), $vector::splat(0.25) + x * 0.75);
            assert_eq!(values.rsqrt(), $vector::splat(0.5) + x * 0.5);
            assert_eq!((values * 0.5).fract(), x * 0.5);
            assert!((x * 0.25).is_near_zero(0.25));
            assert!(!(x * 0.5).is_near_zero(0.25));
        }

        #[test]
        fn projection_and_basis_construction_handle_dependent_directions() {
            let x = $vector::X;
            let y = $vector::Y;
            assert_eq!((x + y).reject(x * 2.), y);
            assert_eq!(x.angle_between($vector::ZERO), None);
            assert_eq!(x.nlerp(-x, 0.5), None);
            assert_eq!(x.orthogonal().unwrap().dot(x), 0.);
            assert_eq!(x.orthonormalize(x + y), Some([x, y]));
            assert_eq!($vector::gram_schmidt([x, x * 2.]), None);
        }

        /// Checks the scalar product with distinct contributions from each coordinate.
        #[test]
        fn dot_sums_pairwise_products() {
            assert_eq!(A.dot(B), DOT);
            assert_eq!($vector::X.dot($vector::Y), 0.0);
        }

        /// Compares length and displacement magnitude with independently known values.
        #[test]
        fn length_and_distance_use_all_axes() {
            assert_eq!(SAMPLE.length_squared(), LENGTH * LENGTH);
            assert_eq!(SAMPLE.length(), LENGTH);
            assert_eq!(A.distance_squared(B), DISTANCE_SQUARED);
            assert_eq!(B.distance(A), DISTANCE_SQUARED.sqrt());
        }

        /// Checks that normalization preserves direction while giving unit length.
        #[test]
        fn normalization_returns_a_unit_vector() {
            for unit in [
                SAMPLE.normalize(),
                SAMPLE.try_normalize().unwrap(),
                SAMPLE.normalize_or_zero(),
            ] {
                assert!(unit.abs_diff_eq(UNIT, super::TOLERANCE));
                assert!((unit.length() - 1.0).abs() <= super::TOLERANCE);
            }
        }

        /// Exercises zero and nonfinite inputs that do not define a direction.
        #[test]
        fn normalization_handles_invalid_directions() {
            for value in [0.0, -0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let mut vector = $vector::ZERO;
                vector.y = value;
                assert_eq!(vector.try_normalize(), None);
                assert_eq!(vector.normalize_or_zero(), $vector::ZERO);
                assert!(vector.normalize().to_array().into_iter().all(f32::is_nan));
            }
        }

        // These vectors have valid directions even when their squared lengths
        // round to zero or infinity in f32.
        /// Uses finite inputs whose squared lengths would overflow or underflow in single precision.
        #[test]
        fn normalization_handles_extreme_finite_magnitudes() {
            let tiny = f32::from_bits(1);
            assert_eq!(($vector::X * tiny).length(), tiny);
            assert_eq!(($vector::X * f32::MAX).length(), f32::MAX);
            assert!($vector::splat(f32::MAX).length().is_infinite());
            for magnitude in [tiny, f32::MAX] {
                let input = $vector::splat(magnitude);
                let expected = $vector::splat(1.0 / ($dimensions as f32).sqrt());
                assert!(
                    input
                        .try_normalize()
                        .unwrap()
                        .abs_diff_eq(expected, super::TOLERANCE)
                );
            }
        }

        /// Checks the same interpolation rule inside and outside the unit interval.
        #[test]
        fn lerp_interpolates_and_extrapolates() {
            assert_eq!(A.lerp(B, 0.5), MIDPOINT);
            assert_eq!(A.lerp(B, -1.0), A + DIFFERENCE);
            assert_eq!(A.lerp(B, 2.0), B - DIFFERENCE);
            let large = $vector::splat(f32::MAX);
            assert_eq!(large.lerp(-large, 0.5), $vector::ZERO);
            assert_eq!(large.lerp(A, 1.0), A);
            assert_eq!(A.lerp(large, 0.0), A);
        }

        // Enormous weights expose cancellation in a weighted sum of equal endpoints.
        /// Uses identical endpoints to check that extrapolation preserves a constant value.
        #[test]
        fn extrapolating_a_constant_preserves_the_point() {
            assert_eq!(A.lerp(A, f32::MAX), A);
        }

        /// Checks projection length and mirrored direction against unit-axis geometry.
        #[test]
        fn unit_projection_and_reflection_preserve_geometry() {
            let axis = $vector::X * 0.6 + $vector::Y * 0.8;
            let projected = $vector::X * 0.36 + $vector::Y * 0.48;
            let reflected = $vector::X * 0.28 - $vector::Y * 0.96;
            assert!(
                $vector::X
                    .project_onto_unit(axis)
                    .abs_diff_eq(projected, super::TOLERANCE)
            );
            assert!(
                $vector::X
                    .reflect_unit(axis)
                    .abs_diff_eq(reflected, super::TOLERANCE)
            );
            assert!(
                reflected
                    .reflect_unit(-axis)
                    .abs_diff_eq($vector::X, super::TOLERANCE)
            );
            assert!(
                UNIT.project_onto_unit(UNIT)
                    .abs_diff_eq(UNIT, super::TOLERANCE)
            );
            assert!(UNIT.reflect_unit(UNIT).abs_diff_eq(-UNIT, super::TOLERANCE));
            let large = $vector::X * f32::MAX;
            assert_eq!(large.reflect_unit($vector::X), -large);
        }

        // A partial final block catches implementations that skip the tail.
        /// Verifies each position in a scaled batch, including the final element.
        #[test]
        fn scaled_batch_updates_every_position() {
            let mut positions = [A, B, A, B, $vector::ZERO];
            let velocities = [B, A, -B, -A, A];
            $vector::add_scaled_batch(&mut positions, &velocities, 1.0);
            assert_eq!(positions, [SUM, SUM, DIFFERENCE, -DIFFERENCE, A]);
            $vector::add_scaled_batch(&mut positions[4..], &[A], -0.5);
            assert_eq!(positions[4], QUOTIENT);
            $vector::add_scaled_batch(&mut [], &[], 0.5);
        }

        /// Checks the destination after a rejected batch so partial updates cannot pass.
        #[test]
        fn scaled_batch_rejects_mismatched_lengths_before_writing() {
            for count in [1, 3] {
                let mut positions = [A; 2];
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    $vector::add_scaled_batch(&mut positions, &[B; 3][..count], 1.0);
                }));
                assert!(result.is_err());
                assert_eq!(positions, [A; 2]);
            }
        }

        /// Mixes normalizable, extreme and invalid inputs in one batch.
        #[test]
        fn batch_normalization_handles_extreme_and_invalid_inputs() {
            let mut vectors = [
                SAMPLE,
                $vector::ZERO,
                $vector::splat(f32::NAN),
                $vector::Y * f32::MAX,
                $vector::NEG_X * f32::from_bits(1),
                $vector::splat(f32::INFINITY),
                -SAMPLE,
            ];
            $vector::normalize_or_zero_batch(&mut vectors);
            let expected = [
                UNIT,
                $vector::ZERO,
                $vector::ZERO,
                $vector::Y,
                $vector::NEG_X,
                $vector::ZERO,
                -UNIT,
            ];
            for (actual, expected) in vectors.into_iter().zip(expected) {
                assert!(actual.abs_diff_eq(expected, super::TOLERANCE));
            }
            $vector::normalize_or_zero_batch(&mut []);
        }

        /// Varies axis length to check scale invariance of projection and reflection.
        #[test]
        fn projection_and_reflection_accept_non_unit_directions() {
            let projected = $vector::splat(1.0 / $dimensions as f32);
            for scale in [2.0, -3.0, f32::from_bits(1), f32::MAX] {
                let axis = $vector::splat(scale);
                let reflected = $vector::X.reflect(axis);
                assert!(
                    $vector::X
                        .project_onto(axis)
                        .abs_diff_eq(projected, super::TOLERANCE)
                );
                assert!(reflected.abs_diff_eq($vector::X - projected * 2.0, super::TOLERANCE));
                assert!(
                    reflected
                        .reflect(axis)
                        .abs_diff_eq($vector::X, super::TOLERANCE)
                );
            }
            let large = $vector::X * f32::MAX;
            assert_eq!(large.reflect($vector::X), -large);
        }

        /// Exercises the componentwise failure result when no valid axis exists.
        #[test]
        fn invalid_axes_produce_nan_components() {
            for value in [0.0, f32::NAN, f32::INFINITY] {
                let axis = $vector::splat(value);
                assert!(A.project_onto(axis).to_array().into_iter().all(f32::is_nan));
                assert!(A.reflect(axis).to_array().into_iter().all(f32::is_nan));
            }
        }
    };
}

mod vector2 {
    use vonk_math::Vector2;

    const A: Vector2 = Vector2::new(3.0, -5.0);
    const B: Vector2 = Vector2::new(-2.0, 4.0);
    const SUM: Vector2 = Vector2::new(1.0, -1.0);
    const DIFFERENCE: Vector2 = Vector2::new(5.0, -9.0);
    const PRODUCT: Vector2 = Vector2::new(-6.0, 10.0);
    const QUOTIENT: Vector2 = Vector2::new(1.5, -2.5);
    const NEGATED: Vector2 = Vector2::new(-3.0, 5.0);

    const SAMPLE: Vector2 = Vector2::new(3.0, -4.0);
    const UNIT: Vector2 = Vector2::new(0.6, -0.8);
    const LENGTH: f32 = 5.0;
    const DOT: f32 = -26.0;
    const DISTANCE_SQUARED: f32 = 106.0;
    const MIDPOINT: Vector2 = Vector2::new(0.5, -0.5);
    const ABSOLUTE: Vector2 = Vector2::new(3.0, 5.0);
    const MINIMUM: Vector2 = Vector2::new(-2.0, -5.0);
    const MAXIMUM: Vector2 = Vector2::new(3.0, 4.0);
    const CLAMPED: Vector2 = Vector2::new(3.0, -3.0);
    const PAIR_PRODUCT: Vector2 = Vector2::new(-6.0, -20.0);
    const FLOOR: Vector2 = Vector2::new(1.0, -3.0);
    const CEIL: Vector2 = Vector2::new(2.0, -2.0);
    const ROUND: Vector2 = Vector2::new(2.0, -3.0);

    vector_tests!(Vector2);
    component_tests!(Vector2, 2, [3.0, -5.0]);
    geometry_tests!(Vector2, 2);

    // Swapping sine and cosine here would turn the clockwise quarter turn into a half turn.
    /// Compares a cached trigonometric pair with rotation by the original angle.
    #[test]
    fn rotation_reuses_precomputed_sine_and_cosine() {
        let rotation = (-std::f32::consts::FRAC_PI_2).sin_cos();
        assert!(
            Vector2::X
                .rotate_sin_cos(rotation)
                .abs_diff_eq(Vector2::NEG_Y, super::TOLERANCE)
        );
        assert!(
            Vector2::Y
                .rotate_sin_cos(rotation)
                .abs_diff_eq(Vector2::X, super::TOLERANCE)
        );
        assert_eq!(A.rotate_sin_cos((0.0, 1.0)), A);
    }

    /// Checks that negative planar basis constants point opposite their positive counterparts.
    #[test]
    fn negative_axes_are_unit_vectors() {
        assert_eq!(Vector2::NEG_X, Vector2::new(-1.0, 0.0));
        assert_eq!(Vector2::NEG_Y, Vector2::new(0.0, -1.0));
    }

    /// Uses the positive X axis to check the orientation of a planar quarter turn.
    #[test]
    fn perpendicular_and_rotation_are_counterclockwise() {
        assert_eq!(A.perp(), Vector2::new(5.0, 3.0));
        assert_eq!(A.perp_dot(B), 2.0);
        assert_eq!(Vector2::X.perp_dot(Vector2::Y), 1.0);
        let rotated = A.rotate(std::f32::consts::FRAC_PI_2);
        assert!(rotated.abs_diff_eq(Vector2::new(5.0, 3.0), super::TOLERANCE));
    }

    /// Adds a third coordinate without changing the existing planar pair.
    #[test]
    fn extend_preserves_xy() {
        const EXTENDED: vonk_math::Vector3 = A.extend(7.0);
        assert_eq!(EXTENDED, vonk_math::Vector3::new(3.0, -5.0, 7.0));
    }

    /// Checks lengths and signs of the positive planar basis constants.
    #[test]
    fn axes_are_positive_unit_vectors() {
        assert_eq!(Vector2::X, Vector2::new(1.0, 0.0));
        assert_eq!(Vector2::Y, Vector2::new(0.0, 1.0));
    }

    /// Uses distinct operands to expose a component error across chained planar operations.
    #[test]
    fn chained_operators_add_then_subtract() {
        let a = Vector2::new(3.0, -2.0);
        let b = Vector2::new(-1.0, 5.0);
        let c = Vector2::new(4.0, -3.0);

        assert_eq!(a + b - c, Vector2::new(-2.0, 6.0));
    }
}

mod vector3 {
    use vonk_math::Vector3;

    const A: Vector3 = Vector3::new(3.0, -5.0, 7.0);
    const B: Vector3 = Vector3::new(-2.0, 4.0, 6.0);
    const SUM: Vector3 = Vector3::new(1.0, -1.0, 13.0);
    const DIFFERENCE: Vector3 = Vector3::new(5.0, -9.0, 1.0);
    const PRODUCT: Vector3 = Vector3::new(-6.0, 10.0, -14.0);
    const QUOTIENT: Vector3 = Vector3::new(1.5, -2.5, 3.5);
    const NEGATED: Vector3 = Vector3::new(-3.0, 5.0, -7.0);

    const SAMPLE: Vector3 = Vector3::new(2.0, -3.0, 6.0);
    const UNIT: Vector3 = Vector3::new(2.0 / 7.0, -3.0 / 7.0, 6.0 / 7.0);
    const LENGTH: f32 = 7.0;
    const DOT: f32 = 16.0;
    const DISTANCE_SQUARED: f32 = 107.0;
    const MIDPOINT: Vector3 = Vector3::new(0.5, -0.5, 6.5);
    const ABSOLUTE: Vector3 = Vector3::new(3.0, 5.0, 7.0);
    const MINIMUM: Vector3 = Vector3::new(-2.0, -5.0, 6.0);
    const MAXIMUM: Vector3 = Vector3::new(3.0, 4.0, 7.0);
    const CLAMPED: Vector3 = Vector3::new(3.0, -3.0, 4.0);
    const PAIR_PRODUCT: Vector3 = Vector3::new(-6.0, -20.0, 42.0);
    const FLOOR: Vector3 = Vector3::new(1.0, -3.0, 3.0);
    const CEIL: Vector3 = Vector3::new(2.0, -2.0, 4.0);
    const ROUND: Vector3 = Vector3::new(2.0, -3.0, 4.0);

    vector_tests!(Vector3);
    component_tests!(Vector3, 3, [3.0, -5.0, 7.0]);
    geometry_tests!(Vector3, 3);

    /// Checks the signs and lengths of the negative spatial basis directions.
    #[test]
    fn negative_axes_are_unit_vectors() {
        assert_eq!(Vector3::NEG_X, Vector3::new(-1.0, 0.0, 0.0));
        assert_eq!(Vector3::NEG_Y, Vector3::new(0.0, -1.0, 0.0));
        assert_eq!(Vector3::NEG_Z, Vector3::new(0.0, 0.0, -1.0));
    }

    /// Exercises the orientation change when the operands of a spatial cross product are exchanged.
    #[test]
    fn cross_is_right_handed() {
        assert_eq!(Vector3::X.cross(Vector3::Y), Vector3::Z);
        assert_eq!(A.cross(B), Vector3::new(-58.0, -32.0, 2.0));
        assert_eq!(A.cross(A), Vector3::ZERO);
    }

    #[test]
    fn cross_f64_preserves_wide_coordinates_and_cancellation() {
        let a = [1., 1., 1.];
        let b = [1., 1. + f64::EPSILON, 1.];
        let e = f64::EPSILON;
        assert_eq!(Vector3::cross_f64(a, b), [-e, 0., e]);
        assert_eq!(Vector3::cross_f64(b, a), [e, 0., -e]);
        assert_eq!(
            Vector3::cross_f64([1e80, 0., 0.], [0., 1., 0.]),
            [0., 0., 1e80]
        );
    }

    // Evaluating the products in f32 would turn exact cancellation into infinity minus infinity.
    /// Uses large parallel inputs whose intermediate products exceed single precision.
    #[test]
    fn parallel_extreme_vectors_have_zero_cross_product() {
        let large = Vector3::splat(f32::MAX);
        assert_eq!(large.cross(large), Vector3::ZERO);
    }

    /// Drops depth without changing the retained planar components.
    #[test]
    fn truncate_preserves_xy() {
        const TRUNCATED: vonk_math::Vector2 = A.truncate();
        assert_eq!(TRUNCATED, vonk_math::Vector2::new(3.0, -5.0));
    }

    // Ordinary equality cannot detect a lost sign bit on zero.
    /// Checks preserved bits when extending and truncating spatial coordinates.
    #[test]
    fn depth_round_trip_preserves_component_bits() {
        for vector in [A, B, Vector3::new(-0.0, 0.0, -0.0)] {
            let restored = vector.truncate().extend(vector.z);
            assert_eq!(
                restored.to_array().map(f32::to_bits),
                vector.to_array().map(f32::to_bits)
            );
        }
    }

    /// Checks all spatial basis constants, including the depth axis.
    #[test]
    fn axes_are_positive_unit_vectors() {
        assert_eq!(Vector3::X, Vector3::new(1.0, 0.0, 0.0));
        assert_eq!(Vector3::Y, Vector3::new(0.0, 1.0, 0.0));
        assert_eq!(Vector3::Z, Vector3::new(0.0, 0.0, 1.0));
    }

    /// Chains spatial subtraction and addition to check operand order.
    #[test]
    fn chained_operators_subtract_then_add() {
        let a = Vector3::new(5.0, -3.0, 2.0);
        let b = Vector3::new(2.0, 4.0, -6.0);
        let c = Vector3::new(-1.0, 3.0, 1.0);

        assert_eq!(a - b + c, Vector3::new(2.0, -4.0, 9.0));
    }
}

mod vector4 {
    use vonk_math::{Vector3, Vector4};

    const A: Vector4 = Vector4::new(3.0, -5.0, 7.0, -9.0);
    const B: Vector4 = Vector4::new(-2.0, 4.0, 6.0, 8.0);
    const SUM: Vector4 = Vector4::new(1.0, -1.0, 13.0, -1.0);
    const DIFFERENCE: Vector4 = Vector4::new(5.0, -9.0, 1.0, -17.0);
    const PRODUCT: Vector4 = Vector4::new(-6.0, 10.0, -14.0, 18.0);
    const QUOTIENT: Vector4 = Vector4::new(1.5, -2.5, 3.5, -4.5);
    const NEGATED: Vector4 = Vector4::new(-3.0, 5.0, -7.0, 9.0);

    const SAMPLE: Vector4 = Vector4::new(1.0, -2.0, 4.0, -10.0);
    const UNIT: Vector4 = Vector4::new(1.0 / 11.0, -2.0 / 11.0, 4.0 / 11.0, -10.0 / 11.0);
    const LENGTH: f32 = 11.0;
    const DOT: f32 = -56.0;
    const DISTANCE_SQUARED: f32 = 396.0;
    const MIDPOINT: Vector4 = Vector4::new(0.5, -0.5, 6.5, -0.5);
    const ABSOLUTE: Vector4 = Vector4::new(3.0, 5.0, 7.0, 9.0);
    const MINIMUM: Vector4 = Vector4::new(-2.0, -5.0, 6.0, -9.0);
    const MAXIMUM: Vector4 = Vector4::new(3.0, 4.0, 7.0, 8.0);
    const CLAMPED: Vector4 = Vector4::new(3.0, -3.0, 4.0, -3.0);
    const PAIR_PRODUCT: Vector4 = Vector4::new(-6.0, -20.0, 42.0, -72.0);
    const FLOOR: Vector4 = Vector4::new(1.0, -3.0, 3.0, -5.0);
    const CEIL: Vector4 = Vector4::new(2.0, -2.0, 4.0, -4.0);
    const ROUND: Vector4 = Vector4::new(2.0, -3.0, 4.0, -5.0);

    vector_tests!(Vector4);
    component_tests!(Vector4, 4, [3.0, -5.0, 7.0, -9.0]);
    geometry_tests!(Vector4, 4);

    // The dot product with (½, ½, ½, ½) is twice f32::MAX, but multiplying
    // back by each axis component brings the projection into range.
    /// Uses extreme coordinates to check unit-direction operations before final rounding.
    #[test]
    fn unit_operations_keep_wide_intermediates() {
        let large = Vector4::splat(f32::MAX);
        let axis = Vector4::splat(0.5);
        assert_eq!(large.project_onto_unit(axis), large);
        assert_eq!(large.reflect_unit(axis), -large);
    }

    /// Uses distinguishable values for all four constructor arguments.
    #[test]
    fn new_preserves_xyzw() {
        assert_eq!((A.x, A.y, A.z, A.w), (3.0, -5.0, 7.0, -9.0));
    }

    /// Checks the positive four-dimensional basis, including the fourth axis.
    #[test]
    fn axes_are_positive_unit_vectors() {
        assert_eq!(Vector4::X, Vector4::new(1.0, 0.0, 0.0, 0.0));
        assert_eq!(Vector4::Y, Vector4::new(0.0, 1.0, 0.0, 0.0));
        assert_eq!(Vector4::Z, Vector4::new(0.0, 0.0, 1.0, 0.0));
        assert_eq!(Vector4::W, Vector4::new(0.0, 0.0, 0.0, 1.0));
    }

    /// Checks the sign of each negative four-dimensional basis constant.
    #[test]
    fn negative_axes_are_unit_vectors() {
        assert_eq!(Vector4::NEG_X, Vector4::new(-1.0, 0.0, 0.0, 0.0));
        assert_eq!(Vector4::NEG_Y, Vector4::new(0.0, -1.0, 0.0, 0.0));
        assert_eq!(Vector4::NEG_Z, Vector4::new(0.0, 0.0, -1.0, 0.0));
        assert_eq!(Vector4::NEG_W, Vector4::new(0.0, 0.0, 0.0, -1.0));
    }

    /// Changes only the fourth coordinate to detect truncated equality comparisons.
    #[test]
    fn equality_includes_w() {
        let near = Vector4::new(3.0, -5.0, 7.0, -8.75);
        assert_ne!(A, near);
        assert!(A.abs_diff_eq(near, 0.25));
        assert!(!A.abs_diff_eq(near, 0.125));
    }

    /// Extends a spatial vector while preserving its three original coordinates.
    #[test]
    fn extend_preserves_xyz() {
        const EXTENDED: Vector4 = Vector3::new(3.0, -5.0, 7.0).extend(-9.0);
        assert_eq!(EXTENDED, A);
    }

    /// Drops the fourth component without permuting the retained spatial triple.
    #[test]
    fn truncate_preserves_xyz() {
        const TRUNCATED: Vector3 = A.truncate();
        assert_eq!(TRUNCATED, Vector3::new(3.0, -5.0, 7.0));
    }

    // Comparing bits distinguishes positive and negative zero after the round trip.
    /// Checks bit preservation across the spatial and four-dimensional representations.
    #[test]
    fn w_round_trip_preserves_component_bits() {
        for vector in [A, B, Vector4::new(-0.0, 0.0, -0.0, -0.0)] {
            let restored = vector.truncate().extend(vector.w);
            assert_eq!(
                restored.to_array().map(f32::to_bits),
                vector.to_array().map(f32::to_bits)
            );
        }
    }

    /// Exercises chained four-component operations with distinct operands.
    #[test]
    fn chained_operators_add_then_subtract() {
        assert_eq!(A + B - Vector4::W, Vector4::new(1.0, -1.0, 13.0, -2.0));
    }
}

use vonk_math::{ApproxEq, PI, Vector2, Vector3, Vector4};

macro_rules! check_components {
    ($v:ident, $values:expr, $squared:expr) => {{
        let a = $values;
        let v = $v::from_array(a);
        assert_eq!(v.to_array(), a);
        assert_eq!($v::splat(0.5).to_array(), a.map(|_| 0.5));
        assert!(v.is_finite() && !v.is_nan());
        assert!(!$v::splat(f32::INFINITY).is_finite());
        assert!($v::splat(f32::NAN).is_nan());
        assert!(!v.abs_diff_eq($v::Y, 0.001));
        assert!(v.abs_diff_eq(v + $v::X * 0.001, 0.002));
        assert_eq!((-v).abs(), v);
        assert_eq!(v.min($v::Y), $v::Y);
        assert_eq!(v.max($v::Y), v);
        assert_eq!(
            v.clamp($v::ZERO, $v::splat(2.)).to_array(),
            a.map(|x| x.min(2.))
        );
        assert_eq!(v.component_mul($v::Y), $v::Y * 2.5);
        assert_eq!(
            v.component_div($v::splat(2.)).to_array(),
            a.map(|x| x * 0.5)
        );
        assert_eq!(v.floor().to_array(), a.map(f32::floor));
        assert_eq!(v.ceil().to_array(), a.map(f32::ceil));
        assert_eq!(v.round().to_array(), a.map(f32::round));
        assert_eq!(v.fract().to_array(), a.map(|x| x - x.trunc()));
        assert_eq!(v.recip().to_array(), a.map(|x| 1. / x));
        assert!(
            v.rsqrt()
                .abs_diff_eq($v::from_array(a.map(|x| 1. / x.sqrt())), TOLERANCE)
        );
        assert!(!v.is_near_zero(0.001));
        assert!($v::ZERO.is_near_zero(0.001));
        let len2: f32 = $squared;
        assert_eq!(v.dot($v::Y), 2.5);
        assert_eq!(v.length_squared(), len2);
        assert_eq!(v.distance_squared($v::Y), len2 - 4.);
        assert!((v.length() - len2.sqrt()).abs() <= TOLERANCE);
        assert!((v.distance($v::Y) - (len2 - 4.).sqrt()).abs() <= TOLERANCE);
        let unit = v / len2.sqrt();
        assert!(v.try_normalize().unwrap().abs_diff_eq(unit, TOLERANCE));
        assert!(v.normalize().abs_diff_eq(unit, TOLERANCE));
        assert!(v.normalize_or_zero().abs_diff_eq(unit, TOLERANCE));
        assert_eq!($v::ZERO.normalize_or_zero(), $v::ZERO);
        assert_eq!(v.lerp($v::Y, 0.5), (v + $v::Y) * 0.5);
        let angle = (2.5 / len2.sqrt()).acos();
        assert!((v.angle_between($v::Y).unwrap().to_radians() - angle).abs() <= TOLERANCE);
        let mid = (unit + $v::Y) / (2. + 5. / len2.sqrt()).sqrt();
        assert!(v.nlerp($v::Y, 0.5).unwrap().abs_diff_eq(mid, TOLERANCE));
        let quarter = v.slerp($v::Y, 0.25).unwrap();
        assert!((quarter.dot(unit) - (angle * 0.25).cos()).abs() <= TOLERANCE);
        assert!((quarter.y - (angle * 0.75).cos()).abs() <= TOLERANCE);
        let perpendicular = v.orthogonal().unwrap();
        assert!(perpendicular.dot(v).abs() <= TOLERANCE);
        assert!((perpendicular.length() - 1.).abs() <= TOLERANCE);
        let [first, second] = v.orthonormalize($v::Y).unwrap();
        assert!(first.abs_diff_eq(unit, TOLERANCE));
        assert!(second.dot(first).abs() <= TOLERANCE && second.y > 0.);
        assert_eq!(
            $v::gram_schmidt([$v::X, $v::X + $v::Y]),
            Some([$v::X, $v::Y])
        );
        assert_eq!($v::gram_schmidt([$v::X, $v::X]), None);
        assert_eq!(v.project_onto($v::Y), 2.5 * $v::Y);
        assert_eq!(v.project_onto(2. * $v::Y), 2.5 * $v::Y);
        assert_eq!(v.reflect(2. * $v::Y), v - 5. * $v::Y);
        assert!($v::ZERO.normalize().is_nan());
        assert_eq!($v::ZERO.try_normalize(), None);
        assert_eq!(v.project_onto_unit($v::Y), 2.5 * $v::Y);
        assert_eq!(v.reject($v::Y), v - 2.5 * $v::Y);
        assert_eq!(v.reflect($v::Y), v - 5. * $v::Y);
        assert_eq!(v.reflect_unit($v::Y), v - 5. * $v::Y);
        let mut batch = [v; 256];
        batch[0] = $v::ZERO;
        $v::normalize_or_zero_batch(&mut batch);
        assert_eq!(batch[0], $v::ZERO);
        assert!(batch[1..].iter().all(|x| x.abs_diff_eq(unit, TOLERANCE)));
        let mut batch = [$v::X; 256];
        $v::add_scaled_batch(&mut batch, &[$v::Y; 256], 0.25);
        assert_eq!(batch, [$v::X + 0.25 * $v::Y; 256]);
    }};
}

#[test]
fn planar_components_rotation_and_transmission() {
    use vonk_math::Radians;
    check_components!(Vector2, [1.25, 2.5], 7.8125);
    let v = Vector2::new(1.25, 2.5);
    assert_eq!(v.to_array(), [1.25, 2.5]);
    assert_eq!(v.perp(), Vector2::new(-2.5, 1.25));
    assert_eq!(v.perp_dot(Vector2::Y), 1.25);
    assert_eq!(v.extend(0.5).to_array(), [1.25, 2.5, 0.5]);
    let expected = Vector2::new(-0.10158564, 2.7932384);
    assert!(
        v.rotate_angle(Radians::new(0.5))
            .abs_diff_eq(expected, TOLERANCE)
    );
    assert!(
        v.rotate_sin_cos(0.5_f32.sin_cos())
            .abs_diff_eq(expected, TOLERANCE)
    );
    let ray = Vector2::new(3., -4.);
    let input: [Vector2; 256] = std::array::from_fn(|i| ray * i as f32);
    let mut batch = input;
    Vector2::normalize_or_zero_batch(&mut batch);
    assert_eq!(batch[0], Vector2::ZERO);
    assert!(
        batch[1..]
            .iter()
            .all(|v| v.abs_diff_eq(Vector2::new(0.6, -0.8), TOLERANCE))
    );
    batch = input;
    Vector2::add_scaled_batch(&mut batch, &input, 0.016);
    assert_eq!(batch[0], Vector2::ZERO);
    assert_eq!(batch[125], Vector2::new(381., -508.));
    assert!(batch[255].approx_eq(Vector2::new(777.24, -1036.32)));
    let n = Vector2::new(1., 2.);
    assert_eq!(ray.dot(n), -5.);
    assert_eq!(ray.try_normalize(), Some(Vector2::new(0.6, -0.8)));
    assert!(
        ray.rotate(0.7)
            .abs_diff_eq(Vector2::new(4.8713975, -1.126716), TOLERANCE)
    );
    assert!(ray.refract(n, 0.75).unwrap().dot(n) < 0.);
    assert_eq!(ray.refract(n, 2.), None);
    assert_eq!(ray.refract(n, 1.), ray.try_normalize());
}

#[test]
fn spatial_components_cross_and_incident_normal() {
    check_components!(Vector3, [1.25, 2.5, 3.75], 21.875);
    let v = Vector3::new(1.25, 2.5, 3.75);
    assert_eq!(v.to_array(), [1.25, 2.5, 3.75]);
    assert_eq!(v.cross(Vector3::Y).to_array(), [-3.75, 0., 1.25]);
    assert_eq!(
        Vector3::cross_f64([1., 2., 3.], [3., 2., 1.]),
        [-4., 8., -4.]
    );
    assert_eq!(v.truncate().to_array(), [1.25, 2.5]);
    assert_eq!(v.extend(0.5).to_array(), [1.25, 2.5, 3.75, 0.5]);
    assert_eq!(v.refract(Vector3::Y, 0.5), None);
    let ray = v.refract(-Vector3::Y, 0.5).unwrap();
    assert!(ray.y > 0. && (ray.length() - 1.).abs() <= TOLERANCE);
    assert!((ray.x - 0.5 / 14_f32.sqrt()).abs() <= TOLERANCE);
    assert!((ray.z - 1.5 / 14_f32.sqrt()).abs() <= TOLERANCE);
}

#[test]
fn four_components_include_w_until_truncation() {
    check_components!(Vector4, [1.25, 2.5, 3.75, 4.5], 42.125);
    let v = Vector4::new(1.25, 2.5, 3.75, 4.5);
    assert_eq!(v.to_array(), [1.25, 2.5, 3.75, 4.5]);
    assert_eq!(v.truncate().to_array(), [1.25, 2.5, 3.75]);
}

/// Combines signed and exceptional values to verify componentwise behavior at numeric limits.
#[test]
fn component_operations_preserve_signs_and_ieee_limits() {
    assert_eq!(
        Vector3::new(1., 4., f32::INFINITY).rsqrt(),
        Vector3::new(1., 0.5, 0.)
    );
    assert_eq!(Vector2::new(-2.25, 3.75).fract(), Vector2::new(-0.25, 0.75));
    assert_eq!(Vector2::new(-2., 4.).recip(), Vector2::new(-0.5, 0.25));
}

/// Checks the near-zero predicate with a non-negligible component on individual axes.
#[test]
fn near_zero_checks_every_component() {
    assert!(Vector4::splat(-TOLERANCE).is_near_zero(TOLERANCE));
    assert!(!(Vector4::W * (2. * TOLERANCE)).is_near_zero(TOLERANCE));
}

/// Compares orthogonal unit directions against a known quarter turn.
#[test]
fn perpendicular_directions_have_a_right_angle() {
    assert_eq!(Vector3::ONE.reject(Vector3::X), Vector3::new(0., 1., 1.));
    assert!(
        Vector3::X
            .angle_between(Vector3::Y)
            .unwrap()
            .to_radians()
            .approx_eq(PI / 2.)
    );
    assert!(Vector3::X.angle_between(Vector3::ZERO).is_none());
    assert!(Vector3::ONE.orthogonal().unwrap().dot(Vector3::ONE).abs() < TOLERANCE);
}

/// Scales input directions to distinguish normalization from magnitude interpolation.
#[test]
fn direction_interpolation_and_orthonormalization_ignore_magnitude() {
    assert!(Vector4::X.slerp(-Vector4::X, 0.5).is_none());
    assert!(
        Vector2::X
            .nlerp(Vector2::Y, 0.5)
            .unwrap()
            .length()
            .approx_eq(1.)
    );
    let a = Vector4::X * f32::MAX;
    let b = Vector4::Y * f32::from_bits(1);
    assert_eq!(a.orthonormalize(b), Some([Vector4::X, Vector4::Y]));
    assert!(a.orthonormalize(-a).is_none());
    assert!(a.nlerp(-a, 0.5).is_none());
    assert!(a.slerp(b, 2.).unwrap().abs_diff_eq(-Vector4::X, TOLERANCE));
    let expected = Vector4::new(3.0_f32.sqrt() / 2., 0.5, 0., 0.);
    assert!(
        a.slerp(b, 1. / 3.)
            .unwrap()
            .abs_diff_eq(expected, TOLERANCE)
    );
}

/// Checks transmitted tangential magnitude against the expected refraction ratio.
#[test]
fn refraction_scales_the_tangential_component() {
    assert!(Vector2::X.refract(Vector2::Y, 2.).is_none());
    let incident = Vector2::new(3., -4.);
    let expected = Vector2::new(0.3, -0.91_f32.sqrt());
    assert!(
        incident
            .refract(Vector2::Y, 0.5)
            .unwrap()
            .abs_diff_eq(expected, TOLERANCE)
    );
    assert!(incident.refract(-Vector2::Y, 1.).is_none());
    assert!(incident.refract(Vector2::Y, 0.).is_none());
    assert_eq!((-Vector3::Z).refract(Vector3::Z, 1.5), Some(-Vector3::Z));
}

/// Uses nearly dependent inputs to exercise reorthogonalization of the resulting frame.
#[test]
fn near_dependent_frames_remain_orthogonal() {
    assert!(Vector3::gram_schmidt([Vector3::ONE, Vector3::ONE]).is_none());
    let a = Vector3::new(1., 2., 3.);
    let [x, y, z] = Vector3::gram_schmidt([a, a + Vector3::X * 0.0001, Vector3::Y]).unwrap();
    for (u, v) in [(x, y), (x, z), (y, z)] {
        assert!(u.dot(v).abs() <= TOLERANCE, "{u:?} {v:?}");
    }
    assert!(Vector3::gram_schmidt([a, Vector3::Y, Vector3::Z, Vector3::X]).is_none());
    for i in 1..16 {
        let b = Vector3::new(-1., 1., i as f32);
        let [x, y, z] = Vector3::gram_schmidt([a, b, a + b + Vector3::X * 0.001]).unwrap();
        assert!(x.dot(z).abs() <= TOLERANCE && y.dot(z).abs() <= TOLERANCE);
    }
}
