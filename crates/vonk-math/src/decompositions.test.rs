//! Factorizations are checked by reconstruction and orthogonality because
//! signs and bases within a repeated eigenspace need not be unique.
//!
//! Rank-deficient rectangular matrices exercise the singular-value cutoff
//! independently of the shape of the input.

use std::array::from_fn;
use vonk_math::*;
// Successive rotations and reconstruction products each contribute rounding error.
const TOLERANCE: f64 = 2e-12;

#[test]
fn dense_solves_and_symmetric_spectra_recover_the_input() {
    let a = Matrix::from_array([[4., 1., -2.], [1., 5., 3.], [-2., 3., 7.]]);
    let rhs = VectorN::from_array([1., 2., 3.]);
    let lu = LUDecomposition::try_new(a).unwrap();
    let qr = QRDecomposition::try_new(a).unwrap();
    close(qr.q() * qr.r(), a);
    for x in [lu.solve(rhs).unwrap(), qr.solve_least_squares(rhs).unwrap()] {
        for (got, want) in x.to_array().into_iter().zip([0.6, -7. / 65., 42. / 65.]) {
            assert!((got - want).abs() < TOLERANCE);
        }
    }
    let eigen = EigenDecomposition::try_new(a).unwrap();
    orthogonal(eigen.vectors());
    close(
        eigen.vectors() * eigen.diagonal() * eigen.vectors().transpose(),
        a,
    );
    let tri = Matrix::from_array([[4., 1., 0.], [1., 3., 1.], [0., 1., 2.]]);
    assert_eq!(
        EigenDecomposition::with_max_sweeps(tri, 0).unwrap_err(),
        DecompositionError::NoConvergence
    );
    for e in [
        EigenDecomposition::try_new(tri).unwrap(),
        EigenDecomposition::with_max_sweeps(tri, 16).unwrap(),
    ] {
        let root = 3_f64.sqrt();
        let values = [3. + root, 3., 3. - root];
        for (i, want) in values.into_iter().enumerate() {
            assert!((e.values()[i] - want).abs() < TOLERANCE);
            for (j, &entry) in e.diagonal().to_array()[i].iter().enumerate() {
                assert!((entry - if i == j { want } else { 0. }).abs() < TOLERANCE);
            }
        }
        orthogonal(e.vectors());
        close(e.vectors() * e.diagonal() * e.vectors().transpose(), tri);
    }
}

#[test]
fn numerical_rank_at_adjacent_representable_pivots() {
    let pivot = 2. * f64::EPSILON;
    for t in [pivot.next_down(), pivot, pivot.next_up()] {
        let a = Matrix::from_array([[1., 0.], [0., t]]);
        assert_eq!(
            LUDecomposition::try_new(a).err(),
            (t <= pivot).then_some(DecompositionError::RankDeficient)
        );
        assert_eq!(
            QRDecomposition::try_new(a).err(),
            (t <= pivot).then_some(DecompositionError::RankDeficient)
        );
    }
    let cutoff = 16. * f64::EPSILON;
    for t in [cutoff.next_down(), cutoff, cutoff.next_up()] {
        let s =
            SingularValueDecomposition::try_new(Matrix::from_array([[1., 0.], [0., t]])).unwrap();
        assert_eq!(s.rank(), if t > cutoff { 2 } else { 1 });
        assert_eq!(s.sigma()[1][1], if t > cutoff { t } else { 0. });
    }
}

#[test]
fn dense_systems_recover_known_solutions_after_row_permutations() {
    let mut state = 0x5eed_u32;
    for case in 0..10_000 {
        // Strict row dominance keeps the solves well conditioned. Cycling
        // the equations exercises permutations without changing the solution.
        let rows: [[f64; 3]; 3] = from_fn(|i| {
            from_fn(|j| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let value = f64::from(state >> 16) / 32768. - 1.;
                if i == j { value + 4. } else { value }
            })
        });
        let rows = from_fn::<_, 3, _>(|i| rows[(i + case) % 3]);
        let a = Matrix::from_array(rows);
        let b = VectorN::from_array(rows.map(|[x, y, z]| x - 2. * y + 3. * z));
        let lu = LUDecomposition::try_new(a).unwrap();
        let qr = QRDecomposition::try_new(a).unwrap();
        for x in [lu.solve(b).unwrap(), qr.solve_least_squares(b).unwrap()] {
            for (actual, expected) in x.to_array().into_iter().zip([1., -2., 3.]) {
                assert!(
                    (actual - expected).abs() <= TOLERANCE,
                    "{case}: {rows:?}, {x:?}"
                );
            }
        }
        check_svd(a, 3);
    }
}

#[test]
fn generated_systems_have_known_solutions_and_spectra() {
    for i in 0..10_000 {
        let scale = [1e-150, 1., 1e150][i % 3];
        let a = 1. + (i % 100) as f64 / 64.;
        let b = (i / 100) as f64 / 32. - 1.5;
        // Swapping the two rows forces a pivot when |b| < a.
        let m = Matrix::from_array([[b, -a], [a, b]]) * scale;
        let rhs = VectorN::from_array([(2. * b + a) * scale, (2. * a - b) * scale]);
        let lu = LUDecomposition::try_new(m).unwrap();
        close(
            lu.lower() * lu.upper(),
            Matrix::from_array(lu.permutation().map(|j| m[j])),
        );
        let qr = QRDecomposition::try_new(m).unwrap();
        close(qr.q() * qr.r(), m);
        orthogonal(qr.q());
        for x in [lu.solve(rhs).unwrap(), qr.solve_least_squares(rhs).unwrap()] {
            assert!(
                (x[0] - 2.).abs() < TOLERANCE && (x[1] + 1.).abs() < TOLERANCE,
                "{i}: {x:?}"
            );
        }

        // The symmetric block squares to (a² + b²) I. Its eigenvalues
        // are opposite, and both singular values have the same magnitude.
        let symmetric = Matrix::from_array([[a, b], [b, -a]]) * scale;
        let radius = a.hypot(b);
        let e = EigenDecomposition::try_new(symmetric).unwrap();
        orthogonal(e.vectors());
        close(symmetric * e.vectors(), e.vectors() * e.diagonal());
        assert!((e.values()[0] / scale - radius).abs() < TOLERANCE, "{i}");
        assert!((e.values()[1] / scale + radius).abs() < TOLERANCE, "{i}");

        // Scale one column and rotate the columns by a 3-4-5 triangle.
        let rectangular = Matrix::from_array([[a, 2. * b], [b, -2. * a], [0., 0.]])
            * Matrix::from_array([[0.6, -0.8], [0.8, 0.6]])
            * scale;
        let s = SingularValueDecomposition::try_new(rectangular).unwrap();
        orthogonal(s.u());
        orthogonal(s.v());
        close(s.u() * s.sigma() * s.v().transpose(), rectangular);
        assert_eq!(s.rank(), 2);
        assert!(
            (s.sigma()[0][0] / scale - 2. * radius).abs() < TOLERANCE,
            "{i}"
        );
        assert!((s.sigma()[1][1] / scale - radius).abs() < TOLERANCE, "{i}");
    }
}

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

#[path = "../tests/support/factors.rs"]
mod factors;

#[test]
fn three_row_cycle_exposes_permutation_direction_and_triangles() {
    let a = factors::PIVOTED;
    let lu = LUDecomposition::try_new(a).unwrap();
    assert_eq!(lu.permutation(), [1, 2, 0]);
    close(
        lu.lower(),
        Matrix::from_array([[1., 0., 0.], [0.25, 1., 0.], [0., 4. / 11., 1.]]),
    );
    close(
        lu.upper(),
        Matrix::from_array([[4., 1., 0.], [0., 2.75, 1.], [0., 0., 18. / 11.]]),
    );
    close(
        lu.lower() * lu.upper(),
        Matrix::from_array([a[1], a[2], a[0]]),
    );
}

#[test]
fn square_qr_recovers_each_pivoted_column() {
    let a = factors::PIVOTED;
    let qr = QRDecomposition::try_new(a).unwrap();
    orthogonal(qr.q());
    close(qr.q() * qr.r(), a);
    let r = qr.r();
    assert_eq!([r[1][0], r[2][0], r[2][1]], [0.; 3]);
}

#[test]
fn row_permutation_preserves_the_tridiagonal_singular_values() {
    let a = factors::PIVOTED;
    assert_eq!(
        SingularValueDecomposition::with_max_sweeps(a, 0).unwrap_err(),
        DecompositionError::NoConvergence
    );
    let root = 3_f64.sqrt();
    let expected = Matrix::from_array([[3. + root, 0., 0.], [0., 3., 0.], [0., 0., 3. - root]]);
    for svd in [
        SingularValueDecomposition::try_new(a).unwrap(),
        SingularValueDecomposition::with_max_sweeps(a, 16).unwrap(),
    ] {
        assert_eq!(svd.rank(), 3);
        orthogonal(svd.u());
        orthogonal(svd.v());
        close(svd.sigma(), expected);
        close(a * svd.v(), svd.u() * expected);
        close(svd.u() * svd.sigma() * svd.v().transpose(), a);
    }
    let deficient = Matrix::from_array([a[0], a[1], a[0]]);
    assert_eq!(
        SingularValueDecomposition::try_new(deficient)
            .unwrap()
            .rank(),
        2
    );
}

#[test]
fn dense_svd_recovers_the_signed_three_by_three_input() {
    let a = Matrix::from_array([[4., 1., -2.], [1., 5., 3.], [-2., 3., 7.]]);
    let svd = SingularValueDecomposition::try_new(a).unwrap();
    assert_eq!(svd.rank(), 3);
    close(svd.u() * svd.sigma() * svd.v().transpose(), a);
}
