//! Shape and storage checks for generic arrays and specialized geometry.
//!
//! Rectangular products expose swapped dimensions. An empty inner dimension
//! must give a zero matrix with the outer dimensions intact.

use vonk_math::*;

#[test]
fn compact_rows_and_products_retain_distinct_entries() {
    let a = Matrix2x3::from_array([[1., -2., 3.], [4., 5., -6.]]);
    assert_eq!(a.transpose().to_array(), [[1., 4.], [-2., 5.], [3., -6.]]);
    assert_eq!(
        a.to_matrix3().to_array(),
        [[1., -2., 3.], [4., 5., -6.], [0., 0., 1.]]
    );
    let b = Matrix3x4::from_array([[1., 0., 0., 1.], [0., 1., 0., 2.], [0., 0., 1., 3.]]);
    assert_eq!(
        b.to_matrix4().to_array(),
        [
            [1., 0., 0., 1.],
            [0., 1., 0., 2.],
            [0., 0., 1., 3.],
            [0., 0., 0., 1.]
        ]
    );
    let symmetric = SymmetricMatrix3::new(1., 2., 3., 4., 5., 6.);
    let expanded = Matrix3::from_array([[1., 2., 3.], [2., 4., 5.], [3., 5., 6.]]);
    assert_eq!(symmetric.to_matrix3(), expanded);
    assert_eq!(
        SymmetricMatrix3::try_from_matrix3(expanded),
        Some(symmetric)
    );
    assert_eq!(SymmetricMatrix3::try_from_matrix3(a.to_matrix3()), None);
    assert_eq!(f32::sum_products([16777216., 1., -16777216.], [1.; 3]), 1.);
    let v = VectorN::from_array([1_f32, -2., 3.]);
    assert_eq!(v.dot(VectorN::from_array([3., 2., 1.])), 2.);
}

const TOLERANCE: f32 = 1e-6;

/// Checks that a failed affine conversion identifies the homogeneous-row constraint.
#[test]
fn non_affine_message_identifies_the_invalid_row() {
    assert_eq!(
        vonk_math::NonAffine.to_string(),
        "expected an affine homogeneous last row"
    );
}

/// Uses distinct entries to detect reordered rows or components during conversion.
#[test]
fn generic_array_conversions_and_arithmetic_keep_component_order() {
    let mut v = VectorN::from([2, -4, 8]);
    v[1] = -6;
    let w = VectorN::from([1, 2, 3]);
    let values: [i32; 3] = (-v / 2 + w * 2 - w).into();
    assert_eq!(values, [0, 5, -1]);
    let a = Matrix::from([[2, -4], [6, 8]]);
    let b = Matrix::from([[4, 1], [3, 5]]);
    let rows: [[i32; 2]; 2] = (-a / 2 + b * 2 - b).into();
    assert_eq!(rows, [[3, 3], [0, 1]]);
}

/// Changes a trailing coefficient to detect comparisons that stop before the full array.
#[test]
fn generic_comparison_checks_the_last_entry_of_rectangular_arrays() {
    let next = f32::from_bits(1.0_f32.to_bits() + 1);
    let a = Matrix::from([[0., 0., 1.]]);
    let b = Matrix::from([[0., 0., next]]);
    assert!(!a.ulps_eq(b, 0));
    assert!(a.ulps_eq(b, 1));
    assert!(a.relative_eq(b, 0., f32::EPSILON));
    assert!(!VectorN::from(a[0]).ulps_eq(VectorN::from(b[0]), 0));
}

/// Exercises nonsquare products and the additive identity for an empty inner dimension.
#[test]
fn rectangular_products_and_empty_sums() {
    let mut a = Matrix::from_array([[1, 2, 3], [4, 5, 6]]);
    let x = VectorN::from_array([1, -1, 2]);
    assert_eq!((a * x).to_array(), [5, 11]);
    assert_eq!((a * a.transpose()).to_array(), [[14, 32], [32, 77]]);
    a[0][1] = 7;
    assert_eq!(a[0][1], 7);
    let z = Matrix::<i32, 2, 0>::from_array([[], []]);
    assert_eq!((z * z.transpose()).to_array(), [[0; 2]; 2]);
    assert_eq!(
        VectorN::<f32, 0>::from_array([]).dot(VectorN::from_array([])),
        0.
    );
    let v = VectorN::from_array([f32::MAX, f32::MAX]);
    assert_eq!(v.dot(VectorN::from_array([2., -2.])), 0.);
}
macro_rules! conversion {
    ($v:ident,$m:ident,$n:literal) => {
        /// Converts between generic and specialized representations without changing entries.
        #[test]
        fn specialized_round_trip() {
            let x: VectorN<f32, $n> = ($v::X + $v::Y).into();
            let m: Matrix<f32, $n, $n> = $m::from_diagonal($v::ONE * 3.).into();
            assert_eq!($v::from(m * x), $v::X * 3. + $v::Y * 3.);
            assert_eq!($m::from(m.transpose()), $m::IDENTITY * 3.);
            assert_eq!(x.dot(x), 2.);
            assert!((m * x).abs_diff_eq(x * 3., TOLERANCE));
        }
    };
}
macro_rules! compact {
    ($a:ident,$c:ident,$m:ident,$v:ident,$to:ident,$n:literal) => {
        /// Checks the positions of translation and linear coefficients in affine storage.
        #[test]
        fn affine_storage() {
            let a = $a::new($m::IDENTITY * 2., $v::X);
            let c = $c::from(a);
            assert_eq!(c[0][$n], 1.);
            assert_eq!($a::from(c), a);
            let mut h = a.$to();
            assert_eq!($c::try_from(h).unwrap(), c);
            assert_eq!(c.$to(), h);
            h.rows[$n] = $v::X.extend(1.);
            assert!($c::try_from(h).is_err());
        }
    };
}
mod four {
    //! Four-component conversions retain the homogeneous coordinate as ordinary data.

    use super::*;
    conversion!(Vector4, Matrix4, 4);
}

mod three {
    //! The compact spatial map omits the constant last row of its 4×4 embedding.

    use super::*;
    conversion!(Vector3, Matrix3, 3);
    compact!(Affine3, Matrix3x4, Matrix3, Vector3, to_matrix4, 3);
}

mod two {
    //! The compact planar map uses two rows and a third column for translation.

    use super::*;
    conversion!(Vector2, Matrix2, 2);
    compact!(Affine2, Matrix2x3, Matrix2, Vector2, to_matrix3, 2);
}

/// Checks the dense matrix represented by symmetric storage through multiplication.
#[test]
fn symmetry_and_products() {
    let s = SymmetricMatrix3::new(1., 2., 3., 4., 5., 6.);
    assert_eq!(
        s.to_matrix3().to_array(),
        [[1., 2., 3.], [2., 4., 5.], [3., 5., 6.]]
    );
    assert_eq!(s * Vector3::ONE, Vector3::new(6., 11., 14.));
    assert_eq!((s * s).rows[0], Vector3::new(14., 25., 31.));
    let mut m = s.to_matrix3();
    m.rows[1].x = 0.;
    assert!(SymmetricMatrix3::try_from_matrix3(m).is_none());
}

#[test]
fn float_arrays_preserve_row_and_component_positions() {
    let rows = [[1_f32, -2., 3.], [4., 5., -6.]];
    let matrix = Matrix::from_array(rows);
    assert_eq!(matrix[0], [1., -2., 3.]);
    assert_eq!(matrix[1], [4., 5., -6.]);
    assert_eq!(Matrix::from(rows).to_array(), rows);
    let vector = VectorN::from_array(rows[0]);
    assert_eq!([vector[0], vector[1], vector[2]], [1., -2., 3.]);
    assert_eq!(VectorN::from(rows[0]).to_array(), [1., -2., 3.]);
}
