#![doc = include_str!("../README.md")]

use vonk_math::{Point2, Vector2};

/// A nonempty rectangle of samples with zero-based column and row indices.
#[derive(Clone, Debug, PartialEq)]
pub struct Field<T> {
    width: usize,
    height: usize,
    values: Vec<T>,
}

/// Scalar samples for influence, diffusion and heatmaps.
pub type ScalarField = Field<f32>;

/// Two-component samples for directions or velocities in caller-defined units.
pub type VectorField = Field<Vector2>;

impl<T: Copy> Field<T> {
    /// Fills every cell with `value`, preserving its exact representation.
    ///
    /// Returns `None` for zero dimensions, size overflow or a failed reservation.
    #[must_use]
    pub fn new(width: usize, height: usize, value: T) -> Option<Self> {
        let len = width.checked_mul(height)?;
        if len == 0 {
            return None;
        }
        let mut values = Vec::new();
        values.try_reserve_exact(len).ok()?;
        values.resize(len, value);
        Some(Self {
            width,
            height,
            values,
        })
    }

    /// Returns `(columns, rows)` in cells.
    #[must_use]
    pub const fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Borrows all samples in row-major order, with x increasing first.
    #[must_use]
    pub fn values(&self) -> &[T] {
        &self.values
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        (x < self.width && y < self.height).then(|| y * self.width + x)
    }

    /// Copies the sample at `(x, y)` or returns `None` outside the field.
    #[must_use]
    pub fn get(&self, x: usize, y: usize) -> Option<T> {
        self.index(x, y).map(|i| self.values[i])
    }

    /// Stores `value` verbatim, returning `false` without writing outside the field.
    #[must_use]
    pub fn set(&mut self, x: usize, y: usize, value: T) -> bool {
        let Some(i) = self.index(x, y) else {
            return false;
        };
        self.values[i] = value;
        true
    }

    fn corners(&self, point: Point2) -> Option<[T; 4]> {
        fn axis(p: f32, len: usize) -> Option<(usize, usize)> {
            if !p.is_finite() || p < 0. {
                return None;
            }
            let lo = usize::try_from(p as i64).ok()?;
            let hi = lo.checked_add(usize::from(p.fract() != 0.))?;
            (hi < len).then_some((lo, hi))
        }
        let (x0, x1) = axis(point.x, self.width)?;
        let (y0, y1) = axis(point.y, self.height)?;
        Some([
            self.get(x0, y0)?,
            self.get(x1, y0)?,
            self.get(x0, y1)?,
            self.get(x1, y1)?,
        ])
    }
}

fn interpolate(point: Point2, values: [f32; 4]) -> Option<f32> {
    let [a, b, c, d] = values.map(f64::from);
    let x = f64::from(point.x.fract());
    let y = f64::from(point.y.fract());
    let top = a * (1. - x) + b * x;
    let bottom = c * (1. - x) + d * x;
    let result = (top * (1. - y) + bottom * y) as f32;
    result.is_finite().then_some(result)
}

impl VectorField {
    /// Samples each component bilinearly in cell units.
    ///
    /// Returns `None` outside the outer sample centers or for a nonfinite
    /// coordinate or contributing component.
    #[must_use]
    pub fn sample(&self, point: Point2) -> Option<Vector2> {
        let values = self.corners(point)?;
        Some(Vector2::new(
            interpolate(point, values.map(|v| v.x))?,
            interpolate(point, values.map(|v| v.y))?,
        ))
    }
}

impl ScalarField {
    /// Samples bilinearly in cell units, including the outer sample centers.
    ///
    /// Returns `None` outside those bounds or for a nonfinite coordinate or
    /// contributing value.
    #[must_use]
    pub fn sample(&self, point: Point2) -> Option<f32> {
        interpolate(point, self.corners(point)?)
    }

    /// Advances all samples together by one four-neighbor diffusion step.
    ///
    /// Each cell sends `rate` of its previous value to each existing cardinal
    /// neighbor. Missing neighbors leave their shares at the source. The upper
    /// bound of `0.25` keeps the retained fraction nonnegative even in the interior.
    ///
    /// Returns `false` without changes for rates outside `0..=0.25`, nonfinite
    /// rates or samples, or failure to reserve the next field.
    #[must_use]
    pub fn diffuse(&mut self, rate: f32) -> bool {
        if !(0.0..=0.25).contains(&rate) {
            return false;
        }
        let mut next = Vec::new();
        if next.try_reserve_exact(self.values.len()).is_err() {
            return false;
        }
        let rate = f64::from(rate);
        let w = self.width;
        for (i, &value) in self.values.iter().enumerate() {
            if !value.is_finite() {
                return false;
            }
            let x = i % w;
            let mut neighbors = 0.;
            let mut count = 0;
            let mut include = |j: usize| {
                neighbors += f64::from(self.values[j]);
                count += 1;
            };
            if x > 0 {
                include(i - 1);
            }
            if x + 1 < w {
                include(i + 1);
            }
            if i >= w {
                include(i - w);
            }
            if i + w < self.values.len() {
                include(i + w);
            }
            let retained = 1. - rate * f64::from(count);
            next.push((retained * f64::from(value) + rate * neighbors) as f32);
        }
        self.values = next;
        true
    }
}

/// Maps `min..=max` linearly to `0..=1`, clamping values beyond either end.
///
/// Returns `None` for any nonfinite input or if `min >= max`.
#[must_use]
pub fn heatmap(value: f32, min: f32, max: f32) -> Option<f32> {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || min >= max {
        return None;
    }
    let [value, min, max] = [value, min, max].map(f64::from);
    Some(((value - min) / (max - min)).clamp(0., 1.) as f32)
}
