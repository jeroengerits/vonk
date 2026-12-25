//! Radian angles for rotations and trigonometry, including accumulated turns.
//!
//! Keep the unwrapped value for accumulated motion. Sine and cosine locate a
//! direction on the circle and cannot recover how many turns produced it.

use std::ops::{Add, Div, Mul, Neg, Sub};

/// A signed angle in radians that defaults to [`Radians::ZERO`].
///
/// Arithmetic preserves complete turns. Positive angles rotate counterclockwise
/// in the xy-plane and follow the right-hand rule around a 3D axis.
/// Use [`Self::to_radians`] with APIs that take a raw `f32` angle and
/// [`Self::normalize_angle`] to discard complete revolutions.
///
/// # Examples
///
/// ```
/// use vonk_math::{Radians, Vector2};
///
/// let angle = Radians::from_degrees(45.0) * 2.0;
/// let rotated = Vector2::X.rotate_sin_cos(angle.sin_cos());
/// assert!(rotated.abs_diff_eq(Vector2::Y, 1e-6));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[must_use]
pub struct Radians(f32);

impl Radians {
    /// An angle of zero radians.
    pub const ZERO: Self = Self::new(0.0);

    /// Stores the given radians without wrapping or checking finiteness.
    pub const fn new(radians: f32) -> Self {
        Self(radians)
    }

    /// Converts degrees to radians, preserving the sign and number of turns.
    pub fn from_degrees(degrees: f32) -> Self {
        Self(degrees.to_radians())
    }

    /// Returns the angle in radians.
    pub const fn to_radians(self) -> f32 {
        self.0
    }

    /// Returns the angle in degrees.
    pub fn to_degrees(self) -> f32 {
        self.0.to_degrees()
    }

    /// Returns `(sine, cosine)` for use with [`crate::Vector2::rotate_sin_cos`].
    pub fn sin_cos(self) -> (f32, f32) {
        self.0.sin_cos()
    }
}

impl Add for Radians {
    type Output = Self;

    /// Adds signed radians without reducing the result modulo one turn.
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Radians {
    type Output = Self;

    /// Returns the unwrapped angular difference in radians.
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl Neg for Radians {
    type Output = Self;

    /// Reverses the sign of the angle, including complete turns.
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<f32> for Radians {
    type Output = Self;

    /// Scales the angular displacement without changing units.
    fn mul(self, rhs: f32) -> Self {
        Self(self.0 * rhs)
    }
}

impl Div<f32> for Radians {
    type Output = Self;

    /// Divides the angular displacement in radians by a scalar.
    fn div(self, rhs: f32) -> Self {
        Self(self.0 / rhs)
    }
}
