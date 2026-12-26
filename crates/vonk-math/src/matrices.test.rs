//! Row storage, column-vector products and inversion across matrix sizes.
//!
//! Arithmetic fixtures use exactly representable inputs and independent
//! expectations. Inverses and rotations can introduce rounding errors.
//!
//! Singular matrices can have nonzero cofactors. Asymmetric examples
//! distinguish the adjugate from the untransposed cofactor matrix.

const TOLERANCE: f32 = 1e-6;

#[test]
fn triangular_inverses_match_back_substitution_across_scales() {
    use vonk_math::{Matrix2, Matrix3};
    for i in 0..10_000 {
        let a = (i % 100 - 50) as f32 / 16.;
        let b = (i / 100 - 50) as f32 / 16.;
        let scale = 2_f32.powi(i % 241 - 120);
        let m = Matrix2::from_array([[scale, a * scale], [0., -scale]]);
        assert_eq!(
            m.try_inverse().unwrap(),
            Matrix2::from_array([[1. / scale, a / scale], [0., -1. / scale]])
        );
        let t = Matrix3::from_array([
            [scale, a * scale, 0.],
            [0., scale, b * scale],
            [0., 0., scale],
        ]);
        let inverse = Matrix3::from_array([
            [1. / scale, -a / scale, a * b / scale],
            [0., 1. / scale, -b / scale],
            [0., 0., 1. / scale],
        ]);
        assert_eq!(t.try_inverse(), Some(inverse), "{i}");
        assert_eq!(inverse * t, Matrix3::IDENTITY);
        assert_eq!(t.transpose().try_inverse(), Some(inverse.transpose()));
    }
}

#[test]
fn typed_rotations_follow_the_right_hand_rule() {
    use vonk_math::{Matrix2, Matrix3, Matrix4, Radians, Vector2, Vector3, Vector4};
    let a = Radians::from_degrees(90.);
    assert!((Matrix2::from_angle(a) * Vector2::X - Vector2::Y).length() < TOLERANCE);
    assert!((Matrix3::from_angle_x(a) * Vector3::Y - Vector3::Z).length() < TOLERANCE);
    assert!((Matrix3::from_angle_y(a) * Vector3::Z - Vector3::X).length() < TOLERANCE);
    assert!((Matrix3::from_angle_z(a) * Vector3::X - Vector3::Y).length() < TOLERANCE);
    let x = Vector4::new(1., 0., 0., 1.);
    let y = Vector4::new(0., 1., 0., 1.);
    let z = Vector4::new(0., 0., 1., 1.);
    assert!((Matrix4::from_angle_x(a) * y - z).length() < TOLERANCE);
    assert!((Matrix4::from_angle_y(a) * z - x).length() < TOLERANCE);
    assert!((Matrix4::from_angle_z(a) * x - y).length() < TOLERANCE);
}

macro_rules! component_tests {
    ($matrix:ident, $vector:ident, $size:literal) => {
        /// Distinguishes raw-matrix defaults from the identity defaults of transformation wrappers.
        #[test]
        fn default_returns_zero() {
            assert_eq!($matrix::default(), $matrix::ZERO);
            assert_eq!($matrix::ZERO.to_array(), [[0.0; $size]; $size]);
        }

        /// Uses different rows to detect accidental column-major array conversion.
        #[test]
        fn arrays_follow_row_order() {
            assert_eq!(A.to_array(), ROWS);
            assert_eq!($matrix::from_array(ROWS), A);
            assert_eq!($matrix::from(ROWS), A);
            let rows: [[f32; $size]; $size] = A.into();
            assert_eq!(rows, ROWS);
        }

        /// Checks off-diagonal entries under transposition as well as the fixed diagonal.
        #[test]
        fn transpose_exchanges_rows_and_columns() {
            assert_eq!(A.transpose(), TRANSPOSE);
            assert_eq!(A.transpose().transpose(), A);
            assert_eq!($matrix::from_cols(A.rows), TRANSPOSE);
        }

        /// Uses distinct scale factors to detect axis swaps.
        #[test]
        fn diagonal_scales_corresponding_axes() {
            assert_eq!(
                $matrix::from_diagonal($vector::splat(1.0)),
                $matrix::IDENTITY
            );
            assert_eq!(
                $matrix::from_diagonal(INPUT) * INPUT,
                INPUT.component_mul(INPUT)
            );
        }

        /// Places a nonfinite coefficient away from the first position to exercise whole-matrix classification.
        #[test]
        fn classification_checks_every_entry() {
            assert!(A.is_finite());
            assert!(!A.is_nan());
            for i in 0..$size {
                for j in 0..$size {
                    let mut rows = ROWS;
                    rows[i][j] = f32::INFINITY;
                    let infinite = $matrix::from_array(rows);
                    assert!(!infinite.is_finite());
                    assert!(!infinite.is_nan());
                    assert!(infinite.abs_diff_eq(infinite, 0.0));

                    rows[i][j] = f32::NAN;
                    let nan = $matrix::from_array(rows);
                    assert!(nan.is_nan());
                    assert!(!nan.is_finite());
                    assert!(!nan.abs_diff_eq(nan, super::TOLERANCE));
                }
            }
        }

        /// Varies individual entries to check that error tolerances apply to each coefficient.
        #[test]
        fn absolute_tolerance_applies_per_entry() {
            let mut rows = ROWS;
            rows[$size - 1][0] += 0.5;
            let changed = $matrix::from_array(rows);
            assert!(A.abs_diff_eq(changed, 0.5));
            assert!(!A.abs_diff_eq(changed, 0.25));
            for invalid in [-1.0, f32::NAN, f32::INFINITY] {
                assert!(!A.abs_diff_eq(A, invalid));
            }
        }
    };
}

// Asymmetric fixtures distinguish row-by-column products from reversed
// products and accidental transposes.
macro_rules! matrix_tests {
    ($matrix:ident, $vector:ident) => {
        /// Uses unequal rows and columns to distinguish elementwise arithmetic from matrix products.
        #[test]
        fn add_and_sub_pair_matching_entries() {
            assert_eq!(A + B, SUM);
            assert_eq!(A - B, DIFFERENCE);
            let mut value = A;
            value += B;
            assert_eq!(value, SUM);
            value -= B;
            assert_eq!(value, A);
        }

        /// Checks scalar operations on every row rather than on the diagonal alone.
        #[test]
        fn scalar_operators_scale_each_row() {
            let scaled = A.rows.map(|row| row * -2.0);
            assert_eq!((A * -2.0).rows, scaled);
            assert_eq!((-2.0 * A).rows, scaled);
            assert_eq!((-A).rows, A.rows.map(|row| -row));
            assert_eq!((A / 2.0).rows, A.rows.map(|row| row / 2.0));
            let mut value = A;
            value *= -2.0;
            assert_eq!(value.rows, scaled);
            value /= -2.0;
            assert_eq!(value, A);
        }

        /// Checks floating-point exceptional values in matrix division.
        #[test]
        fn division_follows_ieee_rules() {
            let rows = ($matrix::IDENTITY / 0.0).to_array();
            assert_eq!(rows[0][0], f32::INFINITY);
            assert!(rows[0][1].is_nan());
        }

        /// Applies noncommuting matrices to a column vector to check composition order.
        #[test]
        fn mul_composes_right_to_left() {
            assert_eq!(A * B, PRODUCT);
            assert_ne!(B * A, PRODUCT);
            assert_eq!(A * INPUT, OUTPUT);
            assert_eq!(PRODUCT * INPUT, A * (B * INPUT));
            let mut value = A;
            value *= B;
            assert_eq!(value, PRODUCT);
        }

        /// Checks identity multiplication on both sides of a nonidentity operand.
        #[test]
        fn identity_preserves_operands() {
            assert_eq!(A * $matrix::IDENTITY, A);
            assert_eq!($matrix::IDENTITY * A, A);
            assert_eq!($matrix::IDENTITY * INPUT, INPUT);
            assert_eq!(A * $matrix::ZERO, $matrix::ZERO);
        }

        // Rounding the individual products to f32 would subtract infinities.
        /// Uses products outside single-precision range whose accumulated result remains meaningful.
        #[test]
        fn products_keep_wide_intermediates() {
            let mut matrix = $matrix::ZERO;
            matrix.rows[0] = ($vector::X - $vector::Y) * 2.0;
            let input = $vector::splat(f32::MAX);
            assert_eq!(matrix * input, $vector::ZERO);
            assert_eq!(matrix * $matrix::splat(f32::MAX), $matrix::ZERO);
        }
    };
}

macro_rules! inverse_tests {
    ($matrix:ident) => {
        /// Checks the sign change caused by exchanging determinant rows.
        #[test]
        fn determinant_tracks_row_order() {
            assert_eq!(A.determinant(), DETERMINANT);
            assert_eq!($matrix::IDENTITY.determinant(), 1.0);
            let mut swapped = A;
            swapped.rows.swap(0, 1);
            assert_eq!(swapped.determinant(), -DETERMINANT);
        }

        /// Checks inverse products against identity rather than comparing just the determinant.
        #[test]
        fn inverse_undoes_multiplication() {
            let inverse = A.try_inverse().unwrap();
            assert_eq!(A.inverse(), inverse);
            assert!((A * inverse).abs_diff_eq($matrix::IDENTITY, super::TOLERANCE));
            assert!((inverse * A).abs_diff_eq($matrix::IDENTITY, super::TOLERANCE));
        }

        // The public f32 determinant can underflow or overflow even when
        // every entry of the inverse is representable.
        /// Exercises invertible matrices whose determinant cannot be represented in single precision.
        #[test]
        fn inverse_keeps_wide_intermediates() {
            for scale in [1e-30_f32, 1e30_f32] {
                let matrix = $matrix::IDENTITY * scale;
                let inverse = matrix.try_inverse().unwrap();
                assert!((matrix * inverse).abs_diff_eq($matrix::IDENTITY, super::TOLERANCE));
            }
        }

        // A cutoff based only on the largest entry would reject these shears.
        /// Uses a large shear to distinguish cancellation from genuine singularity.
        #[test]
        fn inverse_preserves_large_shears() {
            let mut shear = $matrix::IDENTITY;
            shear.rows[0].y = 1e30;
            let mut expected = $matrix::IDENTITY;
            expected.rows[0].y = -1e30;
            assert_eq!(shear.try_inverse(), Some(expected));
        }

        /// Checks singular inputs, nonfinite coefficients and unrepresentable inverses.
        #[test]
        fn inverse_rejects_invalid_inputs_and_results() {
            let mut singular = A;
            singular.rows[1] = singular.rows[0];
            assert_eq!(singular.determinant(), 0.0);
            for matrix in [
                singular,
                $matrix::ZERO,
                $matrix::splat(f32::NAN),
                $matrix::splat(f32::INFINITY),
                $matrix::IDENTITY * f32::from_bits(1),
            ] {
                assert_eq!(matrix.try_inverse(), None);
                assert!(
                    matrix
                        .inverse()
                        .rows
                        .iter()
                        .all(|row| row.to_array().iter().all(|x| x.is_nan()))
                );
            }
        }
    };
}

mod matrix2 {
    use std::f32::consts::FRAC_PI_2;
    use vonk_math::{Matrix2, Vector2};

    const ROWS: [[f32; 2]; 2] = [[0.0, 2.0], [3.0, 1.0]];
    const A: Matrix2 = Matrix2::new(Vector2::new(0.0, 2.0), Vector2::new(3.0, 1.0));
    const B: Matrix2 = Matrix2::from_array([[1.0, -2.0], [2.0, 3.0]]);
    const SUM: Matrix2 = Matrix2::from_array([[1.0, 0.0], [5.0, 4.0]]);
    const DIFFERENCE: Matrix2 = Matrix2::from_array([[-1.0, 4.0], [1.0, -2.0]]);
    const PRODUCT: Matrix2 = Matrix2::from_array([[4.0, 6.0], [5.0, -3.0]]);
    const TRANSPOSE: Matrix2 = Matrix2::from_array([[0.0, 3.0], [2.0, 1.0]]);
    const DETERMINANT: f32 = -6.0;
    const INPUT: Vector2 = Vector2::new(2.0, -1.0);
    const OUTPUT: Vector2 = Vector2::new(-2.0, 5.0);

    matrix_tests!(Matrix2, Vector2);
    component_tests!(Matrix2, Vector2, 2);
    inverse_tests!(Matrix2);

    // A quarter turn distinguishes the rotation from its transpose.
    /// Compares matrix rotation with the vector operation on the same direction.
    #[test]
    fn rotation_matches_vector_rotation() {
        let rotation = Matrix2::from_rotation(FRAC_PI_2);
        assert!((rotation * Vector2::X).abs_diff_eq(Vector2::Y, super::TOLERANCE));
        assert!((rotation * INPUT).abs_diff_eq(INPUT.rotate(FRAC_PI_2), super::TOLERANCE));
    }
}

mod matrix3 {
    use std::f32::consts::FRAC_PI_2;
    use vonk_math::{Matrix3, Vector2, Vector3};

    const ROWS: [[f32; 3]; 3] = [[0.0, 2.0, -1.0], [3.0, 1.0, 2.0], [1.0, -2.0, 4.0]];
    const A: Matrix3 = Matrix3::new(
        Vector3::new(0.0, 2.0, -1.0),
        Vector3::new(3.0, 1.0, 2.0),
        Vector3::new(1.0, -2.0, 4.0),
    );
    const B: Matrix3 = Matrix3::from_array([[1.0, -2.0, 1.0], [2.0, 3.0, 1.0], [4.0, 1.0, 2.0]]);
    const SUM: Matrix3 = Matrix3::from_array([[1.0, 0.0, 0.0], [5.0, 4.0, 3.0], [5.0, -1.0, 6.0]]);
    const DIFFERENCE: Matrix3 =
        Matrix3::from_array([[-1.0, 4.0, -2.0], [1.0, -2.0, 1.0], [-3.0, -3.0, 2.0]]);
    const PRODUCT: Matrix3 =
        Matrix3::from_array([[0.0, 5.0, 0.0], [13.0, -1.0, 8.0], [13.0, -4.0, 7.0]]);
    const TRANSPOSE: Matrix3 =
        Matrix3::from_array([[0.0, 3.0, 1.0], [2.0, 1.0, -2.0], [-1.0, 2.0, 4.0]]);
    const DETERMINANT: f32 = -13.0;
    const INPUT: Vector3 = Vector3::new(2.0, -1.0, 3.0);
    const OUTPUT: Vector3 = Vector3::new(-5.0, 11.0, 16.0);

    matrix_tests!(Matrix3, Vector3);
    component_tests!(Matrix3, Vector3, 3);
    inverse_tests!(Matrix3);

    // Fractional entries can leave a rounding residual in the determinant
    // even though duplicate rows make the matrix exactly singular.
    /// Uses proportional fractional rows to expose cancellation at singularity.
    #[test]
    fn inverse_rejects_duplicate_fractional_rows() {
        let row = Vector3::new(0.1, 0.2, 0.33);
        let singular = Matrix3::new(row, row, Vector3::new(0.776, 2.4, -3.1));
        assert_eq!(singular.try_inverse(), None);
    }

    /// Checks positive rotations against the orientation of each spatial basis pair.
    #[test]
    fn axis_rotations_are_right_handed() {
        let x = Matrix3::from_rotation_x(FRAC_PI_2);
        let y = Matrix3::from_rotation_y(FRAC_PI_2);
        let z = Matrix3::from_rotation_z(FRAC_PI_2);
        assert!((x * Vector3::Y).abs_diff_eq(Vector3::Z, super::TOLERANCE));
        assert!((y * Vector3::Z).abs_diff_eq(Vector3::X, super::TOLERANCE));
        assert!((z * Vector3::X).abs_diff_eq(Vector3::Y, super::TOLERANCE));
    }

    /// Checks the homogeneous weight of a direction separately from that of a position.
    #[test]
    fn affine_transform_distinguishes_points_and_directions() {
        let offset = Vector2::new(3.0, -2.0);
        let transform =
            Matrix3::from_translation(offset) * Matrix3::from_scale(Vector2::new(2.0, 3.0));
        let input = Vector2::new(-2.0, 1.0);
        assert_eq!(transform.transform_point2(input), Vector2::new(-1.0, 1.0));
        assert_eq!(transform.transform_vector2(input), Vector2::new(-4.0, 3.0));
    }
}

mod matrix4 {
    use std::f32::consts::FRAC_PI_2;
    use vonk_math::{Matrix4, Vector3, Vector4};

    const ROWS: [[f32; 4]; 4] = [
        [0.0, 2.0, -1.0, 3.0],
        [3.0, 1.0, 2.0, -1.0],
        [1.0, -2.0, 4.0, 1.0],
        [2.0, 1.0, -1.0, 2.0],
    ];
    const A: Matrix4 = Matrix4::new(
        Vector4::new(0.0, 2.0, -1.0, 3.0),
        Vector4::new(3.0, 1.0, 2.0, -1.0),
        Vector4::new(1.0, -2.0, 4.0, 1.0),
        Vector4::new(2.0, 1.0, -1.0, 2.0),
    );
    const B: Matrix4 = Matrix4::from_array([
        [1.0, -2.0, 1.0, 1.0],
        [2.0, 3.0, 1.0, -1.0],
        [4.0, 1.0, 2.0, 1.0],
        [1.0, -2.0, 3.0, 2.0],
    ]);
    const SUM: Matrix4 = Matrix4::from_array([
        [1.0, 0.0, 0.0, 4.0],
        [5.0, 4.0, 3.0, -2.0],
        [5.0, -1.0, 6.0, 2.0],
        [3.0, -1.0, 2.0, 4.0],
    ]);
    const DIFFERENCE: Matrix4 = Matrix4::from_array([
        [-1.0, 4.0, -2.0, 2.0],
        [1.0, -2.0, 1.0, 0.0],
        [-3.0, -3.0, 2.0, 0.0],
        [1.0, 3.0, -4.0, 0.0],
    ]);
    const PRODUCT: Matrix4 = Matrix4::from_array([
        [3.0, -1.0, 9.0, 3.0],
        [12.0, 1.0, 5.0, 2.0],
        [14.0, -6.0, 10.0, 9.0],
        [2.0, -6.0, 7.0, 4.0],
    ]);
    const TRANSPOSE: Matrix4 = Matrix4::from_array([
        [0.0, 3.0, 1.0, 2.0],
        [2.0, 1.0, -2.0, 1.0],
        [-1.0, 2.0, 4.0, -1.0],
        [3.0, -1.0, 1.0, 2.0],
    ]);
    const DETERMINANT: f32 = -91.0;
    const INPUT: Vector4 = Vector4::new(2.0, -1.0, 3.0, 1.0);
    const OUTPUT: Vector4 = Vector4::new(-2.0, 10.0, 17.0, 2.0);

    matrix_tests!(Matrix4, Vector4);
    component_tests!(Matrix4, Vector4, 4);
    inverse_tests!(Matrix4);

    // A single leading term isolates cancellation inside its 3×3 minor.
    /// Uses dependent rows inside a minor to exercise singularity at higher dimension.
    #[test]
    fn inverse_rejects_duplicate_fractional_rows_in_minor() {
        let row = Vector4::new(0.0, 0.1, 0.2, 0.33);
        let singular = Matrix4::new(Vector4::X, row, row, Vector4::new(0.0, 0.776, 2.4, -3.1));
        assert_eq!(singular.try_inverse(), None);
    }

    /// Checks that spatial rotations leave the homogeneous coordinate unchanged.
    #[test]
    fn axis_rotations_preserve_w() {
        for (rotation, input, expected) in [
            (Matrix4::from_rotation_x(FRAC_PI_2), Vector3::Y, Vector3::Z),
            (Matrix4::from_rotation_y(FRAC_PI_2), Vector3::Z, Vector3::X),
            (Matrix4::from_rotation_z(FRAC_PI_2), Vector3::X, Vector3::Y),
        ] {
            assert!(
                (rotation * input.extend(1.0)).abs_diff_eq(expected.extend(1.0), super::TOLERANCE)
            );
        }
    }

    /// Applies a translation to both a position and a displacement in homogeneous form.
    #[test]
    fn affine_transform_distinguishes_points_and_directions() {
        let offset = Vector3::new(3.0, -2.0, 5.0);
        let transform =
            Matrix4::from_translation(offset) * Matrix4::from_scale(Vector3::new(2.0, 3.0, 4.0));
        let input = Vector3::new(-2.0, 1.0, 2.0);
        assert_eq!(
            transform.transform_point3(input),
            Vector3::new(-1.0, 1.0, 13.0)
        );
        assert_eq!(
            transform.transform_vector3(input),
            Vector3::new(-4.0, 3.0, 8.0)
        );
    }
}

use vonk_math::{Matrix2, Matrix3, Matrix4, Vector3};

/// Checks trace and adjugate independently of whether a matrix can be inverted.
#[test]
fn singular_diagonal_matrix_has_a_trace_and_nonzero_adjugate() {
    let m = Matrix3::from_diagonal(Vector3::new(2., 3., 0.));
    assert_eq!(m.trace(), 5.);
    assert_eq!(
        m.adjugate(),
        Matrix3::from_diagonal(Vector3::new(0., 0., 6.))
    );
}

/// Uses off-diagonal cofactors to expose a missing transpose even when the determinant vanishes.
#[test]
fn adjugates_transpose_non_diagonal_cofactors_even_at_rank_deficiency() {
    let a = Matrix2::from_array([[1., 2.], [3., 6.]]);
    assert_eq!(a.adjugate().to_array(), [[6., -2.], [-3., 1.]]);
    let b = Matrix4::from_array([
        [2., 0., 0., 0.],
        [0., 3., 0., 0.],
        [0., 0., 0., 5.],
        [0., 0., 0., 0.],
    ]);
    let mut expected = [[0.; 4]; 4];
    expected[2][3] = -30.;
    assert_eq!(b.adjugate().to_array(), expected);
}
