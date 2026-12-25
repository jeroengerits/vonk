//! Angular units and shortest-path interpolation across the wrap boundary.
//!
//! Arithmetic retains complete turns. Use `shortest_angle_delta` to steer
//! across the wrap boundary. A half-turn tie always takes the negative
//! direction.

use crate::*;
use std::ops::{Add, Div, Mul, Neg, Sub};
/// A signed angle in degrees that retains complete turns.
///
/// # Examples
///
/// ```
/// use vonk_math::Degrees;
///
/// let start = Degrees::new(350.0);
/// let end = Degrees::new(10.0);
/// assert_eq!(start.shortest_angle_delta(end), Degrees::new(20.0));
/// assert_eq!(start.lerp_angle(end, 0.5), Degrees::ZERO);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[must_use]
pub struct Degrees(f32);
impl Degrees {
    /// No rotation.
    pub const ZERO: Self = Self(0.);
    /// Stores degrees without validation.
    pub const fn new(x: f32) -> Self {
        Self(x)
    }
    /// Returns the degree count, including complete turns.
    pub const fn to_degrees(self) -> f32 {
        self.0
    }
    /// Unwrapped radians.
    pub fn to_radians(self) -> f32 {
        self.0.to_radians()
    }
}
impl From<Degrees> for Radians {
    /// Converts degrees to radians without removing complete turns.
    fn from(x: Degrees) -> Self {
        Self::new(x.to_radians())
    }
}
impl From<Radians> for Degrees {
    /// Converts radians to degrees without reducing the angle to one revolution.
    fn from(x: Radians) -> Self {
        Self(x.to_degrees())
    }
}
impl Add for Degrees {
    type Output = Self;
    /// Adds angular displacements without wrapping the result.
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0)
    }
}
impl Sub for Degrees {
    type Output = Self;
    /// Subtracts angular displacements without selecting a shortest arc.
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0)
    }
}
impl Mul<f32> for Degrees {
    type Output = Self;
    /// Scales the signed angle, retaining complete revolutions.
    fn mul(self, b: f32) -> Self {
        Self(self.0 * b)
    }
}
impl Div<f32> for Degrees {
    type Output = Self;
    /// Divides the angular displacement using floating-point scalar arithmetic.
    fn div(self, b: f32) -> Self {
        Self(self.0 / b)
    }
}
impl Neg for Degrees {
    type Output = Self;
    /// Reverses the signed angular displacement without wrapping it.
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
crate::comparison::compare!(Degrees, |x: Degrees| [x.0]);

macro_rules! angular {
    ($ty:ident,$get:ident,$half:expr) => {
        impl $ty {
            /// Wraps to `[-½ turn, ½ turn)`, returning NaN for nonfinite angles.
            pub fn normalize_angle(self) -> Self {
                Self::new(wrap(self.$get(), -$half, $half))
            }
            /// Returns the shortest signed turn from `self` to `b`.
            ///
            /// An exact half-turn takes the negative direction.
            pub fn shortest_angle_delta(self, b: Self) -> Self {
                (b.normalize_angle() - self.normalize_angle()).normalize_angle()
            }
            /// Interpolates along the shortest arc and wraps the result.
            ///
            /// Values of `t` outside `[0, 1]` extrapolate along the same arc.
            pub fn lerp_angle(self, b: Self, t: f32) -> Self {
                let period = 2. * $half as f64;
                let delta = (self.shortest_angle_delta(b).$get() as f64 * t as f64) % period;
                Self::new((self.normalize_angle().$get() as f64 + delta) as f32).normalize_angle()
            }
        }
    };
}
angular!(Degrees, to_degrees, 180.0_f32);
angular!(Radians, to_radians, PI);

/// A signed angle measured in revolutions, with one full circle equal to `1.0`.
///
/// # Examples
///
/// ```
/// use vonk_math::{Degrees, Turns};
///
/// assert_eq!(Degrees::from(Turns::new(1.25)), Degrees::new(450.0));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[must_use]
pub struct Turns(f32);
impl Turns {
    /// Stores revolutions without wrapping.
    pub const fn new(x: f32) -> Self {
        Self(x)
    }
    /// Returns the signed number of revolutions.
    pub const fn to_turns(self) -> f32 {
        self.0
    }
}
impl From<Degrees> for Turns {
    /// Expresses degrees as fractions of a revolution.
    fn from(x: Degrees) -> Self {
        Self(x.to_degrees() / 360.)
    }
}
impl From<Radians> for Turns {
    /// Expresses radians as fractions of a revolution.
    fn from(x: Radians) -> Self {
        Self(x.to_radians() / (2. * PI))
    }
}
impl From<Turns> for Degrees {
    /// Converts complete and fractional turns to degrees.
    fn from(x: Turns) -> Self {
        Self(x.0 * 360.)
    }
}
impl From<Turns> for Radians {
    /// Converts complete and fractional turns to radians.
    fn from(x: Turns) -> Self {
        Self::new(x.0 * (2. * PI))
    }
}
impl Add for Turns {
    type Output = Self;
    /// Adds turn counts, allowing the result to exceed one revolution.
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0)
    }
}
impl Sub for Turns {
    type Output = Self;
    /// Returns a signed difference in turns without modular reduction.
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0)
    }
}
impl Mul<f32> for Turns {
    type Output = Self;
    /// Scales complete and fractional revolutions together.
    fn mul(self, b: f32) -> Self {
        Self(self.0 * b)
    }
}
impl Div<f32> for Turns {
    type Output = Self;
    /// Divides the signed turn count without changing units.
    fn div(self, b: f32) -> Self {
        Self(self.0 / b)
    }
}
impl Neg for Turns {
    type Output = Self;
    /// Reverses rotation direction while retaining the number of turns.
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
angular!(Turns, to_turns, 0.5_f32);
crate::comparison::compare!(Turns, |x: Turns| [x.0]);
