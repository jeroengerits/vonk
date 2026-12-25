//! Factorizations are checked by reconstruction and orthogonality because
//! signs and bases within a repeated eigenspace need not be unique.
//!
//! Rank-deficient rectangular matrices exercise the singular-value cutoff
//! independently of the shape of the input.

use std::array::from_fn;
use vonk_math::*;
// Successive rotations and reconstruction products each contribute rounding error.
const TOLERANCE: f64 = 2e-12;

/// Checks that each factorization failure has a distinct explanatory display message.
#[test]
fn decomposition_errors_explain_the_failure() {
    use DecompositionError::*;
    for (error, message) in [
        (InvalidShape, "unsupported matrix shape"),
        (NonFinite, "nonfinite data or result"),
        (NotSymmetric, "expected symmetric matrix"),
        (RankDeficient, "numerically rank deficient"),
        (NoConvergence, "Jacobi sweep limit reached"),
    ] {
        assert_eq!(error.to_string(), message);
    }
}

/// Separates unsupported shape, nonfinite output, rank deficiency and sweep exhaustion.
#[test]
fn factorization_detects_invalid_shapes_and_unrepresentable_factors() {
    use DecompositionError::*;
    let wide = Matrix::from_array([[1., 2.]]);
    assert_eq!(QRDecomposition::try_new(wide).unwrap_err(), InvalidShape);
    let huge = Matrix::from_array([[f64::MAX; 2]; 2]);
    assert_eq!(QRDecomposition::try_new(huge).unwrap_err(), NonFinite);
    assert_eq!(EigenDecomposition::try_new(huge).unwrap_err(), NonFinite);
    assert_eq!(
        SingularValueDecomposition::try_new(huge).unwrap_err(),
        NonFinite
    );
    let zero = Matrix::from_array([[0.; 2]; 2]);
    check_svd(zero, 0);
    let coupled = Matrix::from_array([[1., 2.], [2., 1.]]);
    check_svd(coupled, 2);
    assert_eq!(QRDecomposition::try_new(zero).unwrap_err(), RankDeficient);
    let qr = QRDecomposition::try_new(coupled).unwrap();
    close(qr.q() * qr.r(), coupled);
    check_svd(Matrix::from_array([[0., 0.], [0., 3.]]), 1);
    assert_eq!(
        SingularValueDecomposition::with_max_sweeps(coupled, 0).unwrap_err(),
        NoConvergence
    );
    assert_eq!(
        EigenDecomposition::with_max_sweeps(coupled, 0).unwrap_err(),
        NoConvergence
    );
    assert_eq!(
        QRDecomposition::try_new(Matrix::from_array([[1., 0.], [0., f64::NAN]])).unwrap_err(),
        NonFinite
    );
    assert!(EigenDecomposition::try_new(zero).is_ok());
    let identity = Matrix::from_array([[1., 0.], [0., 1.]]);
    assert_eq!(QRDecomposition::try_new(identity).unwrap().r(), identity);
    assert!(LUDecomposition::try_new(identity).is_ok());
}
/// Checks reconstruction errors against the scale of the reference matrix.
fn close<const R: usize, const C: usize>(a: Matrix<f64, R, C>, b: Matrix<f64, R, C>) {
    // Scale by the whole reference matrix so a zero entry can absorb
    // cancellation error without imposing an absolute floor on tiny inputs.
    let scale = b
        .to_array()
        .into_iter()
        .flatten()
        .map(f64::abs)
        .fold(0., f64::max);
    for i in 0..R {
        for j in 0..C {
            assert!(
                (a[i][j] - b[i][j]).abs() <= TOLERANCE * scale,
                "{a:?} vs {b:?}"
            );
        }
    }
}
/// Compares the basis Gram matrix with identity rather than fixing basis signs.
fn orthogonal<const N: usize>(q: Matrix<f64, N, N>) {
    close(
        q.transpose() * q,
        Matrix::from_array(from_fn(|i| from_fn(|j| f64::from(i == j)))),
    );
}
/// Checks matrix reconstruction and a linear solve with pivoting.
#[test]
fn pivoted_lu_and_solve() {
    let a = Matrix::from_array([[0., 2.], [3., 1.]]);
    let f = LUDecomposition::try_new(a).unwrap();
    assert_eq!(f.permutation(), [1, 0]);
    close(
        f.lower() * f.upper(),
        Matrix::from_array([[3., 1.], [0., 2.]]),
    );
    let x = f.solve(VectorN::from_array([4., 5.])).unwrap();
    assert_eq!(x.to_array(), [1., 2.]);
    assert_eq!(
        LUDecomposition::try_new(Matrix::from_array([[1., 2.], [2., 4.]])).unwrap_err(),
        DecompositionError::RankDeficient
    );
}
/// Checks the least-squares solution by its residual instead of an exact fit.
#[test]
fn least_squares_residual() {
    let a = Matrix::from_array([[1., -1.], [1., 0.], [1., 1.]]);
    let f = QRDecomposition::try_new(a).unwrap();
    orthogonal(f.q());
    close(f.q() * f.r(), a);
    let b = VectorN::from_array([1., 1., 4.]);
    let x = f.solve_least_squares(b).unwrap();
    assert!((x[0] - 2.).abs() < TOLERANCE && (x[1] - 1.5).abs() < TOLERANCE);
    let residual = a.transpose() * (a * x - b);
    assert!(residual.to_array().iter().all(|x| x.abs() < TOLERANCE));
    assert_eq!(
        QRDecomposition::try_new(Matrix::from_array([[1., 2.], [2., 4.]])).unwrap_err(),
        DecompositionError::RankDeficient
    );
}
/// Exercises eigenpairs when signs or bases inside a repeated eigenspace are not unique.
#[test]
fn indefinite_repeated_eigenvalues() {
    let a = Matrix::from_array([[1., 2., 0.], [2., 1., 0.], [0., 0., 3.]]);
    let e = EigenDecomposition::try_new(a).unwrap();
    orthogonal(e.vectors());
    close(e.vectors() * e.diagonal() * e.vectors().transpose(), a);
    assert!((e.values()[0] - 3.).abs() < TOLERANCE && (e.values()[2] + 1.).abs() < TOLERANCE);
    assert_eq!(
        EigenDecomposition::with_max_sweeps(a, 0).unwrap_err(),
        DecompositionError::NoConvergence
    );
    assert_eq!(
        EigenDecomposition::try_new(Matrix::from_array([[1., 3.], [2., 1.]])).unwrap_err(),
        DecompositionError::NotSymmetric
    );
}
/// Checks reconstruction, rank, orthogonality and ordering of singular values.
fn check_svd<const R: usize, const C: usize>(a: Matrix<f64, R, C>, rank: usize) {
    let s = SingularValueDecomposition::try_new(a).unwrap();
    orthogonal(s.u());
    orthogonal(s.v());
    assert_eq!(s.rank(), rank);
    close(s.u() * s.sigma() * s.v().transpose(), a);
    for i in 0..R.min(C) {
        assert!(s.sigma()[i][i] >= 0.);
        if i > 0 {
            assert!(s.sigma()[i][i] <= s.sigma()[i - 1][i - 1]);
        }
    }
}
/// Exercises tall and wide rank-deficient inputs and finite iteration limits.
#[test]
fn rectangular_rank_deficiency_and_limits() {
    let a = Matrix::from_array([[1., 2.], [2., 4.], [3., 6.]]);
    check_svd(a, 1);
    check_svd(a.transpose(), 1);
    check_svd(Matrix::from_array([[0.; 3]; 4]), 0);
    check_svd(Matrix::from_array([[2., 0.], [0., -2.]]), 2);
    assert_eq!(
        SingularValueDecomposition::with_max_sweeps(a, 0).unwrap_err(),
        DecompositionError::NoConvergence
    );
    assert_eq!(
        SingularValueDecomposition::try_new(Matrix::from_array([[f64::NAN]])).unwrap_err(),
        DecompositionError::NonFinite
    );
    assert_eq!(
        LUDecomposition::try_new(Matrix::<f64, 0, 0>::from_array([])).unwrap_err(),
        DecompositionError::InvalidShape
    );
}
/// Reconstructs deterministic fixtures across widely varying coefficient magnitudes.
#[test]
fn deterministic_scaled_reconstructions() {
    for i in 1..=12 {
        let a = Matrix::from_array([
            [2., 1., 3.],
            [0., -4., 1.],
            [1., 0., i as f64],
            [1., 2., -3.],
        ]);
        for scale in [1e-150, 1., 1e150] {
            let m = a * scale;
            check_svd(m, 3);
            let f = QRDecomposition::try_new(m).unwrap();
            close(f.q() * f.r(), m);
            orthogonal(f.q());
            let b = (a.transpose() * a) * scale;
            let e = EigenDecomposition::try_new(b).unwrap();
            close(e.vectors() * e.diagonal() * e.vectors().transpose(), b);
            orthogonal(e.vectors());
        }
    }
}
