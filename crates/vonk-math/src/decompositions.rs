//! Dense `f64` factorizations for solving systems and extracting orthogonal bases.
//!
//! LU and QR can reuse the same factors for several right-hand sides. The
//! Jacobi methods accept rank-deficient inputs and expose a sweep limit.
//!
//! To check a factorization with repeated singular values, compare the
//! reconstructed matrix. Individual singular vectors can vary within their
//! shared subspace.

use crate::{Matrix, VectorN};
use DecompositionError::*;
use std::array::from_fn;
type Mat<const R: usize, const C: usize> = Matrix<f64, R, C>;
type VecN<const N: usize> = VectorN<f64, N>;

/// Failure of a factorization or solve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecompositionError {
    /// Empty dimensions, or more columns than rows for QR.
    InvalidShape,
    /// Input, intermediate or result is not finite.
    NonFinite,
    /// Eigen input is not exactly symmetric.
    NotSymmetric,
    /// Pivot or independent component below numerical tolerance.
    RankDeficient,
    /// Requested sweep budget exhausted.
    NoConvergence,
}
impl std::fmt::Display for DecompositionError {
    /// Describes the input, rank or convergence condition that prevented factorization.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            InvalidShape => "unsupported matrix shape",
            NonFinite => "nonfinite data or result",
            NotSymmetric => "expected symmetric matrix",
            RankDeficient => "numerically rank deficient",
            NoConvergence => "Jacobi sweep limit reached",
        })
    }
}
impl std::error::Error for DecompositionError {}

/// Returns the square identity used to initialize accumulated basis changes.
fn identity<const N: usize>() -> Mat<N, N> {
    Matrix::from_array(from_fn(|i| from_fn(|j| f64::from(i == j))))
}
/// Returns the largest absolute input coefficient, including zero for an all-zero matrix.
///
/// # Errors
///
/// Rejects an empty dimension or a nonfinite coefficient.
fn scale<const R: usize, const C: usize>(a: &Mat<R, C>) -> Result<f64, DecompositionError> {
    if R == 0 || C == 0 {
        return Err(InvalidShape);
    }
    let mut max = 0_f64;
    for i in 0..R {
        for &x in &a[i] {
            if !x.is_finite() {
                return Err(NonFinite);
            }
            max = max.max(x.abs());
        }
    }
    Ok(max)
}
/// Returns the solution vector only if all coefficients are finite.
///
/// # Errors
///
/// Reports a nonfinite result if a component overflowed or is undefined.
fn check<const N: usize>(x: VecN<N>) -> Result<VecN<N>, DecompositionError> {
    x.to_array()
        .into_iter()
        .all(f64::is_finite)
        .then_some(x)
        .ok_or(NonFinite)
}
/// Solves the leading square upper-triangular system from the final row upward.
///
/// # Errors
///
/// Reports a nonfinite solution if substitution exceeds the working range.
fn back_substitute<const R: usize, const C: usize>(
    r: &Mat<R, C>,
    b: VecN<R>,
) -> Result<VecN<C>, DecompositionError> {
    let mut x = VectorN::from_array([0.; C]);
    for i in (0..C).rev() {
        let mut t = b[i];
        for j in i + 1..C {
            t -= r[i][j] * x[j]
        }
        x[i] = t / r[i][i];
    }
    check(x)
}
/// LU factors of a square matrix with partial row pivoting.
///
/// The permutation and triangular factors satisfy `P A = L U`.
///
/// # Examples
///
/// ```
/// use vonk_math::{DecompositionError, LUDecomposition, Matrix, VectorN};
///
/// let lu = LUDecomposition::try_new(Matrix::from_array([[0.0, 1.0], [2.0, 0.0]]))?;
/// assert_eq!(lu.permutation(), [1, 0]);
/// let x = lu.solve(VectorN::from_array([3.0, 4.0]))?;
/// assert_eq!(x.to_array(), [2.0, 3.0]);
/// # Ok::<(), DecompositionError>(())
/// ```
#[derive(Clone, Debug)]
pub struct LUDecomposition<const N: usize> {
    lu: Mat<N, N>,
    p: [usize; N],
}
impl<const N: usize> LUDecomposition<N> {
    /// Factors `a` for repeated calls to [`Self::solve`].
    ///
    /// # Errors
    ///
    /// - [`InvalidShape`] if `N` is zero.
    /// - [`NonFinite`] if an input or factor is nonfinite.
    /// - [`RankDeficient`] if a pivot magnitude is at most
    ///   `N * f64::EPSILON * max(abs(a))`.
    pub fn try_new(mut a: Mat<N, N>) -> Result<Self, DecompositionError> {
        let tol = scale(&a)? * (N as f64 * f64::EPSILON);
        let mut p = from_fn(|i| i);
        for k in 0..N {
            let mut pivot = k;
            for i in k + 1..N {
                if a[i][k].abs() > a[pivot][k].abs() {
                    pivot = i
                }
            }
            if a[pivot][k].abs() <= tol {
                return Err(RankDeficient);
            }
            p.swap(k, pivot);
            let row = a[pivot];
            a[pivot] = a[k];
            a[k] = row;
            for i in k + 1..N {
                let m = a[i][k] / a[k][k];
                a[i][k] = m;
                for j in k + 1..N {
                    a[i][j] -= m * row[j];
                }
            }
        }
        scale(&a)?;
        Ok(Self { lu: a, p })
    }
    /// Row `i` of `P A` is original row `permutation()[i]`.
    #[must_use]
    pub const fn permutation(&self) -> [usize; N] {
        self.p
    }
    /// Unit lower triangular factor.
    pub fn lower(&self) -> Mat<N, N> {
        Matrix::from_array(from_fn(|i| {
            from_fn(|j| {
                if j < i {
                    self.lu[i][j]
                } else {
                    f64::from(i == j)
                }
            })
        }))
    }
    /// Upper triangular factor.
    pub fn upper(&self) -> Mat<N, N> {
        Matrix::from_array(from_fn(|i| {
            from_fn(|j| if j >= i { self.lu[i][j] } else { 0. })
        }))
    }
    /// Solves `A x = b` with `b` in the original row order.
    ///
    /// # Errors
    ///
    /// Returns [`NonFinite`] if `b` or the solution contains a nonfinite value.
    pub fn solve(&self, b: VecN<N>) -> Result<VecN<N>, DecompositionError> {
        let mut y = VectorN::from_array(self.p.map(|i| b[i]));
        for i in 0..N {
            let mut t = y[i];
            for j in 0..i {
                t -= self.lu[i][j] * y[j]
            }
            y[i] = t;
        }
        back_substitute(&self.lu, y)
    }
}

// Pair this right multiplication with the transposed rotation on rows
// to preserve eigenvalues during a Jacobi step.
/// Applies a plane rotation to two columns while preserving the other columns.
fn rotate<const R: usize, const C: usize>(a: &mut Mat<R, C>, p: usize, q: usize, c: f64, s: f64) {
    for i in 0..R {
        let (x, y) = (a[i][p], a[i][q]);
        a[i][p] = c * x - s * y;
        a[i][q] = s * x + c * y;
    }
}
/// Applies a plane rotation to two rows while preserving the other rows.
fn rotate_rows<const R: usize, const C: usize>(
    a: &mut Mat<R, C>,
    p: usize,
    q: usize,
    c: f64,
    s: f64,
) {
    for i in 0..C {
        let (x, y) = (a[p][i], a[q][i]);
        a[p][i] = c * x - s * y;
        a[q][i] = s * x + c * y;
    }
}

/// Full QR factors of a tall or square matrix with independent columns.
///
/// Givens rotations give `A = Q R`, with a square orthogonal `Q`.
///
/// # Examples
///
/// Fit a constant to two measurements with equal weight:
///
/// ```
/// use vonk_math::{DecompositionError, Matrix, QRDecomposition, VectorN};
///
/// let qr = QRDecomposition::try_new(Matrix::from_array([[1.0], [1.0]]))?;
/// let x = qr.solve_least_squares(VectorN::from_array([0.0, 2.0]))?;
/// assert!((x[0] - 1.0).abs() < 1e-14);
/// # Ok::<(), DecompositionError>(())
/// ```
#[derive(Clone, Debug)]
pub struct QRDecomposition<const R: usize, const C: usize> {
    q: Mat<R, R>,
    r: Mat<R, C>,
}
impl<const R: usize, const C: usize> QRDecomposition<R, C> {
    /// Factors `a` for least-squares solves.
    ///
    /// # Errors
    ///
    /// - [`InvalidShape`] for an empty dimension or more columns than rows.
    /// - [`NonFinite`] for nonfinite input, rotation magnitude or factor.
    /// - [`RankDeficient`] if a diagonal magnitude of the triangular factor
    ///   is at most `R * f64::EPSILON * max(abs(a))`, where `R` counts rows.
    pub fn try_new(mut a: Mat<R, C>) -> Result<Self, DecompositionError> {
        if R < C {
            return Err(InvalidShape);
        }
        let tol = scale(&a)? * (R as f64 * f64::EPSILON);
        let mut q = identity();
        for k in 0..C {
            for i in k + 1..R {
                let (x, y) = (a[k][k], a[i][k]);
                if y == 0. {
                    continue;
                }
                let h = x.hypot(y);
                if !h.is_finite() {
                    return Err(NonFinite);
                }
                let (c, s) = (x / h, -y / h);
                rotate_rows(&mut a, k, i, c, s);
                rotate(&mut q, k, i, c, s);
                a[i][k] = 0.;
            }
            if a[k][k].abs() <= tol {
                return Err(RankDeficient);
            }
        }
        scale(&a)?;
        Ok(Self { q, r: a })
    }
    /// Square orthogonal factor.
    pub const fn q(&self) -> Mat<R, R> {
        self.q
    }
    /// Upper trapezoidal factor.
    pub const fn r(&self) -> Mat<R, C> {
        self.r
    }
    /// Returns the `x` that minimizes the Euclidean residual `‖A x − b‖₂`.
    ///
    /// # Errors
    ///
    /// Returns [`NonFinite`] if `b`, `Qᵀ b` or the solution is nonfinite.
    pub fn solve_least_squares(&self, b: VecN<R>) -> Result<VecN<C>, DecompositionError> {
        back_substitute(&self.r, check(self.q.transpose() * b)?)
    }
}

// The reciprocal form of the smaller root avoids subtracting nearly
// equal magnitudes when the diagonal gap dominates the coupling.
/// Returns cosine and sine for eliminating the coupling of two Jacobi axes.
fn jacobi(x: f64, y: f64, xy: f64) -> (f64, f64) {
    let tau = (y - x) / (2. * xy);
    let t = tau.signum() / (tau.abs() + tau.hypot(1.));
    let c = 1. / t.hypot(1.);
    (c, t * c)
}
/// Exchanges corresponding basis columns without changing row order.
fn swap_cols<const R: usize, const C: usize>(a: &mut Mat<R, C>, i: usize, j: usize) {
    for k in 0..R {
        a[k].swap(i, j)
    }
}
/// Eigenvalues and orthonormal eigenvectors of a real symmetric matrix.
///
/// The factors satisfy `A = V D Vᵀ`. Eigenvector signs and the choice of
/// basis within a repeated eigenspace can vary.
///
/// # Examples
///
/// ```
/// use vonk_math::{DecompositionError, EigenDecomposition, Matrix};
///
/// let a = Matrix::from_array([[1.0, 0.0], [0.0, 3.0]]);
/// let e = EigenDecomposition::try_new(a)?;
/// assert_eq!(e.values(), [3.0, 1.0]);
/// assert_eq!(e.vectors() * e.diagonal() * e.vectors().transpose(), a);
/// # Ok::<(), DecompositionError>(())
/// ```
#[derive(Clone, Debug)]
pub struct EigenDecomposition<const N: usize> {
    v: Mat<N, N>,
    d: [f64; N],
}
impl<const N: usize> EigenDecomposition<N> {
    /// Diagonalizes `a` in at most 64 Jacobi sweeps.
    ///
    /// # Errors
    ///
    /// See [`Self::with_max_sweeps`] for input and convergence errors.
    pub fn try_new(a: Mat<N, N>) -> Result<Self, DecompositionError> {
        Self::with_max_sweeps(a, 64)
    }
    /// Diagonalizes `a` in at most `limit` Jacobi sweeps.
    ///
    /// A zero budget checks convergence without rotating. Each off-diagonal
    /// magnitude must fall to `8 * N * f64::EPSILON * max(abs(a))` or below.
    ///
    /// # Errors
    ///
    /// - [`InvalidShape`] if `N` is zero.
    /// - [`NonFinite`] for nonfinite entries or eigenvalues.
    /// - [`NotSymmetric`] if `a` differs from its transpose by any amount.
    /// - [`NoConvergence`] if the sweep budget expires before convergence.
    pub fn with_max_sweeps(mut a: Mat<N, N>, limit: usize) -> Result<Self, DecompositionError> {
        let max = scale(&a)?;
        if a != a.transpose() {
            return Err(NotSymmetric);
        }
        if max > 0. {
            a = a / max
        }
        let mut v = identity();
        let tol = 8. * N as f64 * f64::EPSILON;
        for sweep in 0..=limit {
            let mut done = true;
            for p in 0..N {
                for q in p + 1..N {
                    if a[p][q].abs() <= tol {
                        continue;
                    }
                    if sweep == limit {
                        return Err(NoConvergence);
                    }
                    done = false;
                    let (c, s) = jacobi(a[p][p], a[q][q], a[p][q]);
                    rotate(&mut a, p, q, c, s);
                    rotate_rows(&mut a, p, q, c, s);
                    a[p][q] = 0.;
                    a[q][p] = 0.;
                    rotate(&mut v, p, q, c, s);
                }
            }
            if done {
                break;
            }
        }
        let mut d: [f64; N] = from_fn(|i| a[i][i] * max);
        if d.iter().any(|x| !x.is_finite()) {
            return Err(NonFinite);
        }
        for i in 0..N {
            for j in i + 1..N {
                if d[j] > d[i] {
                    d.swap(i, j);
                    swap_cols(&mut v, i, j)
                }
            }
        }
        Ok(Self { v, d })
    }
    /// Descending signed eigenvalues.
    #[must_use]
    pub const fn values(&self) -> [f64; N] {
        self.d
    }
    /// Matching orthonormal eigenvectors as columns.
    pub const fn vectors(&self) -> Mat<N, N> {
        self.v
    }
    /// Diagonal factor in `A = V D Vᵀ`.
    pub fn diagonal(&self) -> Mat<N, N> {
        Matrix::from_array(from_fn(|i| {
            from_fn(|j| if i == j { self.d[i] } else { 0. })
        }))
    }
}

/// Full singular value decomposition `A = U Σ Vᵀ` of a real rectangular matrix.
///
/// Singular values at or below `8 * max(R, C) * f64::EPSILON` times the
/// largest singular value count as zero in both [`Self::sigma`] and [`Self::rank`].
/// Singular-vector signs and bases in repeated subspaces are not unique.
///
/// # Examples
///
/// ```
/// use vonk_math::{DecompositionError, Matrix, SingularValueDecomposition};
///
/// let s = SingularValueDecomposition::try_new(Matrix::from_array([[3.0, 4.0]]))?;
/// assert_eq!(s.rank(), 1);
/// assert!((s.sigma()[0][0] - 5.0).abs() < 1e-14);
/// # Ok::<(), DecompositionError>(())
/// ```
#[derive(Clone, Debug)]
pub struct SingularValueDecomposition<const R: usize, const C: usize> {
    u: Mat<R, R>,
    v: Mat<C, C>,
    sigma: Mat<R, C>,
    rank: usize,
}
impl<const R: usize, const C: usize> SingularValueDecomposition<R, C> {
    /// Factors `a` in at most 64 sweeps, including rank-deficient and zero matrices.
    ///
    /// # Errors
    ///
    /// See [`Self::with_max_sweeps`] for input and convergence errors.
    pub fn try_new(a: Mat<R, C>) -> Result<Self, DecompositionError> {
        Self::with_max_sweeps(a, 64)
    }
    /// Factors `a` with a budget of `limit` one-sided Jacobi sweeps.
    ///
    /// A zero budget permits only inputs that need no rotations. The tolerance
    /// for absolute correlation between retained columns is `8 * max(R, C) * f64::EPSILON`.
    ///
    /// # Errors
    ///
    /// - [`InvalidShape`] for an empty dimension.
    /// - [`NonFinite`] for nonfinite inputs or singular values.
    /// - [`NoConvergence`] if the budget expires or the left orthonormal
    ///   basis cannot be completed to numerical tolerance.
    pub fn with_max_sweeps(a: Mat<R, C>, limit: usize) -> Result<Self, DecompositionError> {
        if R >= C {
            return Self::tall(a, limit);
        }
        // Transposing A exchanges the left and right singular vectors.
        let f = SingularValueDecomposition::tall(a.transpose(), limit)?;
        Ok(Self {
            u: f.v,
            v: f.u,
            sigma: f.sigma.transpose(),
            rank: f.rank,
        })
    }
    /// Factors a matrix with at least as many rows as columns, completing a full left basis.
    ///
    /// # Errors
    ///
    /// Rejects invalid or nonfinite data and reports failure to converge within the sweep limit or complete the basis.
    fn tall(mut a: Mat<R, C>, limit: usize) -> Result<Self, DecompositionError> {
        let max = scale(&a)?;
        if max > 0. {
            a = a / max
        }
        let mut v = identity();
        let tol = 8. * R as f64 * f64::EPSILON;
        for sweep in 0..=limit {
            let mut done = true;
            for p in 0..C {
                for q in p + 1..C {
                    let (mut x, mut y, mut xy) = (0., 0., 0.);
                    for i in 0..R {
                        x += a[i][p] * a[i][p];
                        y += a[i][q] * a[i][q];
                        xy += a[i][p] * a[i][q];
                    }
                    if x.min(y) <= tol * tol || xy.abs() <= tol * (x * y).sqrt() {
                        continue;
                    }
                    if sweep == limit {
                        return Err(NoConvergence);
                    }
                    done = false;
                    let (c, s) = jacobi(x, y, xy);
                    rotate(&mut a, p, q, c, s);
                    rotate(&mut v, p, q, c, s);
                }
            }
            if done {
                break;
            }
        }
        let mut d: [f64; C] = from_fn(|j| (0..R).map(|i| a[i][j] * a[i][j]).sum::<f64>().sqrt());
        for i in 0..C {
            for j in i + 1..C {
                if d[j] > d[i] {
                    d.swap(i, j);
                    swap_cols(&mut a, i, j);
                    swap_cols(&mut v, i, j);
                }
            }
        }
        let rank = d.iter().take_while(|&&x| x > tol * d[0]).count();
        let mut sigma = Matrix::from_array([[0.; C]; R]);
        let mut u = Matrix::from_array([[0.; R]; R]);
        for j in 0..rank {
            sigma[j][j] = d[j] * max;
            if !sigma[j][j].is_finite() {
                return Err(NonFinite);
            }
            for i in 0..R {
                u[i][j] = a[i][j] / d[j]
            }
        }
        // Complete the left null space from the least represented canonical
        // direction, reorthogonalizing twice to control cancellation.
        for j in rank..R {
            let mut axis = 0;
            let mut best = f64::INFINITY;
            for i in 0..R {
                let projection = (0..j).map(|k| u[i][k] * u[i][k]).sum::<f64>();
                if projection < best {
                    axis = i;
                    best = projection
                }
            }
            u[axis][j] = 1.;
            for _ in 0..2 {
                for k in 0..j {
                    let dot = (0..R).map(|i| u[i][k] * u[i][j]).sum::<f64>();
                    for i in 0..R {
                        u[i][j] -= dot * u[i][k];
                    }
                }
            }
            let len = (0..R).map(|i| u[i][j] * u[i][j]).sum::<f64>().sqrt();
            if len <= tol {
                return Err(NoConvergence);
            }
            for i in 0..R {
                u[i][j] /= len
            }
        }
        Ok(Self { u, v, sigma, rank })
    }
    /// Left orthogonal factor.
    pub const fn u(&self) -> Mat<R, R> {
        self.u
    }
    /// Right singular vectors as columns.
    pub const fn v(&self) -> Mat<C, C> {
        self.v
    }
    /// Rectangular diagonal factor in descending order.
    pub const fn sigma(&self) -> Mat<R, C> {
        self.sigma
    }
    /// Count of retained singular values.
    #[must_use]
    pub const fn rank(&self) -> usize {
        self.rank
    }
}
