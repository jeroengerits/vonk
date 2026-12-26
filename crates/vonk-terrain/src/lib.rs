#![doc = include_str!("../README.md")]

use std::fmt;

/// A rejected terrain construction or edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerrainError {
    /// The grid cannot form a cell or its area differs from the sample count.
    InvalidDimensions,
    /// A supplied or computed height is outside the finite `f32` range.
    InvalidHeight,
    /// A brush parameter is nonfinite or the radius is nonpositive.
    InvalidBrush,
    /// The threshold or rate is outside its finite range.
    InvalidErosion,
}

impl fmt::Display for TerrainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidDimensions => {
                "expected a matching grid of at least two rows and two columns"
            }
            Self::InvalidHeight => "height must fit in a finite f32",
            Self::InvalidBrush => "brush parameters must be finite with a positive radius",
            Self::InvalidErosion => "expected a finite nonnegative threshold and a rate in [0, 1]",
        })
    }
}

impl std::error::Error for TerrainError {}

/// A rectangular grid of finite heights spaced one grid unit apart.
#[derive(Debug, Clone, PartialEq)]
pub struct HeightMap {
    width: usize,
    height: usize,
    samples: Vec<f32>,
}

struct Cell {
    top_left: f64,
    top_right: f64,
    bottom_left: f64,
    bottom_right: f64,
    u: f64,
    v: f64,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a * (1. - t) + b * t
}

#[expect(
    clippy::cast_sign_loss,
    reason = "the range check excludes negative coordinates"
)]
fn axis(position: f64, count: usize) -> Option<(usize, f64)> {
    if !(0.0..=(count - 1) as f64).contains(&position) {
        return None;
    }
    let start = (position as usize).min(count - 2);
    Some((start, position - start as f64))
}

impl HeightMap {
    /// Takes ownership of the samples in row-major order, with x varying fastest.
    ///
    /// # Errors
    ///
    /// Returns [`TerrainError::InvalidDimensions`] if either dimension is below two,
    /// the area overflows or the count differs. Nonfinite samples yield
    /// [`TerrainError::InvalidHeight`].
    pub fn new(width: usize, height: usize, samples: Vec<f32>) -> Result<Self, TerrainError> {
        if width < 2 || height < 2 || width.checked_mul(height) != Some(samples.len()) {
            return Err(TerrainError::InvalidDimensions);
        }
        if samples.iter().any(|z| !z.is_finite()) {
            return Err(TerrainError::InvalidHeight);
        }
        Ok(Self {
            width,
            height,
            samples,
        })
    }

    /// Returns `(columns, rows)` in samples.
    #[must_use]
    pub const fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Borrows the current heights in row-major order.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    fn cell(&self, x: f64, y: f64) -> Option<Cell> {
        let (col, u) = axis(x, self.width)?;
        let (row, v) = axis(y, self.height)?;
        let i = row * self.width + col;
        let j = i + self.width;
        Some(Cell {
            top_left: self.samples[i].into(),
            top_right: self.samples[i + 1].into(),
            bottom_left: self.samples[j].into(),
            bottom_right: self.samples[j + 1].into(),
            u,
            v,
        })
    }

    /// Interpolates height bilinearly, including the final row and column.
    ///
    /// Returns `None` for nonfinite coordinates or points outside the grid.
    #[must_use]
    pub fn elevation(&self, x: f64, y: f64) -> Option<f64> {
        let c = self.cell(x, y)?;
        Some(lerp(
            lerp(c.top_left, c.top_right, c.u),
            lerp(c.bottom_left, c.bottom_right, c.u),
            c.v,
        ))
    }

    /// Returns `(dz/dx, dz/dy)` in height units per grid unit.
    ///
    /// At a seam, uses the cell toward increasing coordinates, except at
    /// the last row or column where it uses the preceding cell. Returns
    /// `None` for the same coordinates as [`Self::elevation`].
    #[must_use]
    pub fn slope(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let c = self.cell(x, y)?;
        Some((
            lerp(
                c.top_right - c.top_left,
                c.bottom_right - c.bottom_left,
                c.v,
            ),
            lerp(
                c.bottom_left - c.top_left,
                c.bottom_right - c.top_right,
                c.u,
            ),
        ))
    }

    /// Adds `amount` at `(x, y)` with linear falloff to zero at `radius`.
    ///
    /// The center may lie outside the grid. Distances use Euclidean grid units.
    ///
    /// # Errors
    ///
    /// Nonfinite arguments or a nonpositive radius yield [`TerrainError::InvalidBrush`].
    /// A result outside the finite `f32` range yields [`TerrainError::InvalidHeight`].
    /// Either error leaves all samples unchanged.
    pub fn deform(&mut self, x: f64, y: f64, radius: f64, amount: f32) -> Result<(), TerrainError> {
        if !x.is_finite()
            || !y.is_finite()
            || !radius.is_finite()
            || radius <= 0.
            || !amount.is_finite()
        {
            return Err(TerrainError::InvalidBrush);
        }
        let mut edits = Vec::new();
        for (row, line) in self.samples.chunks_exact(self.width).enumerate() {
            let dy = row as f64 - y;
            if dy.abs() >= radius {
                continue;
            }
            for (col, &z) in line.iter().enumerate() {
                let distance = (col as f64 - x).hypot(dy);
                if distance < radius {
                    let next = f64::from(z) + f64::from(amount) * (1. - distance / radius);
                    if next.abs() > f64::from(f32::MAX) {
                        return Err(TerrainError::InvalidHeight);
                    }
                    edits.push((row * self.width + col, next as f32));
                }
            }
        }
        for (index, z) in edits {
            self.samples[index] = z;
        }
        Ok(())
    }

    /// Applies one simultaneous thermal erosion step with closed borders.
    ///
    /// Each horizontal or vertical pair transfers `rate / 4` of the height
    /// difference above `threshold` downhill. Four is the maximum neighbor
    /// count, so even at full rate a sample stays within its local height range.
    /// Transfers use the original heights and conserve their sum up to rounding.
    ///
    /// # Errors
    ///
    /// Returns [`TerrainError::InvalidErosion`] without edits if either argument
    /// is nonfinite, `threshold` is negative or `rate` is outside `0..=1`.
    pub fn erode(&mut self, threshold: f32, rate: f32) -> Result<(), TerrainError> {
        if !threshold.is_finite() || threshold < 0. || !(0.0..=1.0).contains(&rate) {
            return Err(TerrainError::InvalidErosion);
        }
        let mut delta = vec![0_f64; self.samples.len()];
        let mut transfer = |a: usize, b: usize| {
            let difference = f64::from(self.samples[a]) - f64::from(self.samples[b]);
            let excess = (difference.abs() - f64::from(threshold)).max(0.);
            let flux = excess.copysign(difference) * f64::from(rate) / 4.;
            delta[a] -= flux;
            delta[b] += flux;
        };
        for row in 0..self.height {
            for col in 0..self.width {
                let i = row * self.width + col;
                if col + 1 < self.width {
                    transfer(i, i + 1);
                }
                if row + 1 < self.height {
                    transfer(i, i + self.width);
                }
            }
        }
        for (z, change) in self.samples.iter_mut().zip(delta) {
            *z = (f64::from(*z) + change) as f32;
        }
        Ok(())
    }
}
