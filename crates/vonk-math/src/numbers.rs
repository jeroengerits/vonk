//! Complex arithmetic and finite intervals for bounded parameters.
//!
//! Use `Interval` when two finite endpoints describe a closed range. For a
//! fraction in `[0, 1]`, `UnitInterval` lets the caller choose between
//! rejecting and saturating an out-of-range value.

use crate::*;
use std::ops::{Add, Mul, Neg, Sub};
/// A complex number `re + i im` that defaults to zero.
///
/// # Examples
///
/// ```
/// use vonk_math::Complex;
///
/// let i = Complex::new(0.0, 1.0);
/// assert_eq!(i * i, Complex::new(-1.0, 0.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[must_use]
pub struct Complex {
    /// Real part.
    pub re: f32,
    /// Imaginary part.
    pub im: f32,
}
impl Complex {
    /// Cartesian components.
    pub const fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }
    /// Reflects across the real axis.
    pub const fn conjugate(self) -> Self {
        Self::new(self.re, -self.im)
    }
    /// Distance from zero.
    pub fn magnitude(self) -> f32 {
        self.re.hypot(self.im)
    }
    /// Principal argument in `[-π,π]`, with zero following atan2 signed zeros.
    pub fn argument(self) -> Radians {
        Radians::new(self.im.atan2(self.re))
    }
    /// Divides the complex product by the supplied divisor before narrowing either component.
    fn product(self, b: Self, d: f64) -> Self {
        let [x, y, a, b] = [self.re, self.im, b.re, b.im].map(f64::from);
        Self::new(((x * a - y * b) / d) as f32, ((x * b + y * a) / d) as f32)
    }
    /// Rejects zero divisors and nonfinite inputs or outputs.
    pub fn try_div(self, b: Self) -> Option<Self> {
        let d = (b.re as f64).powi(2) + (b.im as f64).powi(2);
        if d == 0. || !d.is_finite() {
            return None;
        }
        let c = self.product(b.conjugate(), d);
        (c.re.is_finite() && c.im.is_finite()).then_some(c)
    }
}
impl Add for Complex {
    type Output = Self;
    /// Adds real and imaginary components independently.
    fn add(self, b: Self) -> Self {
        Self::new(self.re + b.re, self.im + b.im)
    }
}
impl Sub for Complex {
    type Output = Self;
    /// Subtracts real and imaginary components in operand order.
    fn sub(self, b: Self) -> Self {
        Self::new(self.re - b.re, self.im - b.im)
    }
}
impl Neg for Complex {
    type Output = Self;
    /// Negates both components without complex conjugation.
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}
impl Mul for Complex {
    type Output = Self;
    /// Computes the complex product with widened intermediate products.
    fn mul(self, b: Self) -> Self {
        self.product(b, 1.)
    }
}
crate::comparison::compare!(Complex, |x: Complex| [x.re, x.im]);

/// A closed interval with finite endpoints, which may coincide.
///
/// # Examples
///
/// ```
/// use vonk_math::Interval;
///
/// let left = Interval::try_new(-1.0, 0.0).ok_or("invalid bounds")?;
/// let right = Interval::try_new(0.0, 1.0).ok_or("invalid bounds")?;
/// assert_eq!(left.intersection(right), Interval::try_new(0.0, 0.0));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Interval([f32; 2]);
impl Interval {
    /// Requires finite lower ≤ upper.
    pub fn try_new(lo: f32, hi: f32) -> Option<Self> {
        (lo <= hi && lo.is_finite() && hi.is_finite()).then_some(Self([lo, hi]))
    }
    /// Inclusive endpoints.
    pub const fn bounds(self) -> [f32; 2] {
        self.0
    }
    /// NaN and infinity are outside every interval.
    pub fn contains(self, x: f32) -> bool {
        (self.0[0]..=self.0[1]).contains(&x)
    }
    /// Empty intersections yield `None`.
    pub fn intersection(self, b: Self) -> Option<Self> {
        Self::try_new(self.0[0].max(b.0[0]), self.0[1].min(b.0[1]))
    }
    /// Clamps infinities; NaN propagates.
    pub fn clamp(self, x: f32) -> f32 {
        x.clamp(self.0[0], self.0[1])
    }
}
/// A finite interpolation parameter in `[0, 1]`.
///
/// [`Self::try_new`] rejects out-of-range values. [`Self::saturate`] clamps
/// them to the nearest endpoint. Both reject NaN.
///
/// `vonk_geometry::ShapeCast` returns a fraction of a displacement. The sampling
/// traits `vonk_geometry::SampleSurface` and `vonk_geometry::SampleInterior` accept one
/// or more unit coordinates as input.
///
/// # Examples
///
/// ```
/// use vonk_math::UnitInterval;
///
/// assert_eq!(UnitInterval::try_new(1.25), None);
/// let progress = UnitInterval::saturate(1.25).ok_or("NaN")?;
/// assert_eq!(progress.get(), 1.0);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct UnitInterval(f32);
impl UnitInterval {
    /// Includes both endpoints; rejects NaN.
    pub fn try_new(x: f32) -> Option<Self> {
        (0.0..=1.).contains(&x).then_some(Self(x))
    }
    /// Clamps even infinities, rejecting NaN.
    pub fn saturate(x: f32) -> Option<Self> {
        Self::try_new(saturate(x))
    }
    /// Validated value.
    pub const fn get(self) -> f32 {
        self.0
    }
}
crate::comparison::compare!(Interval, Interval::bounds);
crate::comparison::compare!(UnitInterval, |x: UnitInterval| [x.0]);
