//! Fit `y = intercept + slope * x` to three samples by least squares.
//!
//! Each row `[1, x]` multiplies the coefficient vector to predict one
//! observation. The residual measures the error left by the fitted line.
//!
//! A unique fit requires two independent columns. If every sample had the
//! same `x`, the data could determine only the value of the line at that `x`.

use vonk_math::{DecompositionError, Matrix, QRDecomposition, SingularValueDecomposition, VectorN};

/// Fits a line to three observations and evaluates the remaining residual.
fn main() -> Result<(), DecompositionError> {
    let design = Matrix::from_array([[1., -1.], [1., 0.], [1., 1.]]);
    let samples = VectorN::from_array([1., 1., 4.]);
    let fit = QRDecomposition::try_new(design)?.solve_least_squares(samples)?;
    let [intercept, slope] = fit.to_array();
    assert!((intercept - 2.).abs() < 1e-12);
    assert!((slope - 1.5).abs() < 1e-12);
    let residual = design * fit - samples;
    let rank = SingularValueDecomposition::try_new(design)?.rank();
    assert_eq!(rank, 2);
    println!(
        "y = {intercept:.3} + {slope:.3} x; squared error = {:.3}",
        residual.dot(residual)
    );
    Ok(())
}
