//! Exact fraction reduction and the action of diagonal maps, translations
//! and shears on points and directions.
//!
//! A transposed affine matrix places translation in the last row. Applying a
//! shear to basis vectors exposes the direction of each off-diagonal term.

use vonk_math::*;

/// Checks translation placement by evaluating the affine map at zero.
#[test]
fn affine_translation_moves_the_origin() {
    use vonk_math::{Translation2, Vector2};
    assert_eq!(
        Translation2::new(Vector2::X)
            .to_affine()
            .transform_point2(Vector2::ZERO),
        Vector2::X
    );
}

/// Tests inversion on invertible scales and on a collapsed dimension.
#[test]
fn diagonal_scaling_requires_nonzero_factors_for_inversion() {
    let d = DiagonalMatrix::new([2., -4.]);
    assert_eq!((d * VectorN::from_array([1., 2.])).to_array(), [2., -8.]);
    assert_eq!(
        d.try_inverse().unwrap().to_matrix().to_array(),
        [[0.5, 0.], [0., -0.25]]
    );
    assert!(DiagonalMatrix::new([0.]).try_inverse().is_none());
    assert!(
        DiagonalMatrix::new([f32::from_bits(1)])
            .try_inverse()
            .is_none()
    );
    let product = d * DiagonalMatrix::new([0.5, -0.25]);
    assert!(product.ulps_eq(DiagonalMatrix::new([1., 1.]), 0));
    assert!(!product.approx_eq(DiagonalMatrix::new([1., -1.])));
}

/// Checks the alternate row layout used by transposed affine representations.
#[test]
fn transposed_affine_aliases_place_translation_in_the_last_row() {
    let x: Matrix3x2 = Matrix2x3::from(Affine2::IDENTITY).transpose();
    let y: Matrix4x3 = Matrix3x4::from(Affine3::IDENTITY).transpose();
    assert_eq!(x[2], [0.; 2]);
    assert_eq!(y[3], [0.; 3]);
    let moved: Matrix3x2 = Matrix2x3::from(Affine2::new(Matrix2::IDENTITY, Vector2::Y)).transpose();
    assert_eq!(moved[2], [0., 1.]);
}

/// Distinguishes a reducible intermediate fraction from an unrepresentable reduced result.
#[test]
fn reduction_and_overflow() {
    let f = |a, b| Fraction::try_new(a, b).unwrap();
    let a = f(2, -4);
    assert_eq!(a.terms(), [-1, 2]);
    assert_eq!(f(0, i64::MIN).terms(), [0, 1]);
    assert_eq!(f(i64::MIN, i64::MIN), f(1, 1));
    assert!(Fraction::try_new(1, i64::MIN).is_none());
    assert!(Fraction::try_new(1, 0).is_none());
    assert!(f(i64::MAX, 1).checked_add(f(1, 1)).is_none());
    assert!(a.checked_div(f(0, 1)).is_none());
    assert_eq!(a.checked_mul(f(4, 3)), Some(f(-2, 3)));
    assert_eq!(f(i64::MAX, 2).checked_mul(f(2, i64::MAX)), Some(f(1, 1)));
    assert_eq!(a.checked_sub(f(1, 6)), Some(f(-2, 3)));
}
macro_rules! structured {
    ($t:ident,$v:ident,$p:ident,$s:expr,$expected:expr) => {
        /// Checks the distinct linear and translational contributions of structured maps.
        #[test]
        fn translations_and_shears() {
            let t = $t::new($v::Y);
            let p = $p::from_vector($v::ONE);
            assert_eq!(t * p, p + $v::Y);
            assert_eq!(t * $v::X, $v::X);
            assert_eq!((t * t.inverse()) * p, p);
            let s = $s;
            assert_eq!(s * $v::ONE, $expected);
            assert_eq!(s.inverse() * (s * p), p);
            assert_eq!((s * s) * p, s * (s * p));
            assert_eq!(s.to_affine().transform_point(p), s * p);
        }
    };
}
mod three {
    //! Nonzero XY and YZ coefficients induce an extra XZ term in the inverse.

    use super::*;
    structured!(
        Translation3,
        Vector3,
        Point3,
        Shear3::new(2., 3., 4.),
        Vector3::new(6., 5., 1.)
    );
}

mod two {
    //! A unit Y component exposes the full horizontal shear coefficient in X.

    use super::*;
    structured!(
        Translation2,
        Vector2,
        Point2,
        Shear2::new(2.),
        Vector2::new(3., 1.)
    );
}

#[test]
fn three_signed_factors_expand_and_invert_independently() {
    let d = DiagonalMatrix::new([2., -4., 8.]);
    assert_eq!(
        d.to_matrix().to_array(),
        [[2., 0., 0.], [0., -4., 0.], [0., 0., 8.]]
    );
    assert_eq!(
        d.try_inverse().unwrap().to_matrix().to_array(),
        [[0.5, 0., 0.], [0., -0.25, 0.], [0., 0., 0.125]]
    );
    for bad in [0., f32::INFINITY, f32::from_bits(1)] {
        assert!(DiagonalMatrix::new([2., -4., bad]).try_inverse().is_none());
    }
}
