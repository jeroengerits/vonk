//! Scalar bounds, periodic ranges and interpolation for single-precision geometry.
//!
//! Choose clamping for a closed range and wrapping for periodic values. Linear
//! interpolation permits extrapolation, so clamp a blend fraction explicitly
//! when the result must stay between its endpoints.

/// The floating-point type used by the geometry primitives.
///
/// # Examples
///
/// ```
/// use vonk_math::{Scalar, remap};
///
/// let half: Scalar = remap(5.0, 0.0, 10.0, 0.0, 1.0);
/// assert_eq!(half, 0.5);
/// ```
pub type Scalar = f32;
pub use std::f32::consts::{PI, TAU};

/// Clamps `x` to `[lo, hi]`, returning NaN for reversed bounds or any NaN.
#[must_use]
pub fn clamp(x: Scalar, lo: Scalar, hi: Scalar) -> Scalar {
    if lo <= hi {
        x.clamp(lo, hi)
    } else {
        Scalar::NAN
    }
}
/// Clamps to `[0,1]`, including infinities; NaN propagates.
#[must_use]
pub fn saturate(x: Scalar) -> Scalar {
    x.clamp(0., 1.)
}
/// Returns ±1, preserving signed zeros and NaN.
#[must_use]
pub fn sign(x: Scalar) -> Scalar {
    if x == 0. { x } else { x.signum() }
}
/// True for absolute values within a finite nonnegative tolerance.
#[must_use]
pub fn is_near_zero(x: Scalar, tolerance: Scalar) -> bool {
    tolerance.is_finite() && x.abs() <= tolerance
}
/// Reciprocal square root; negatives give NaN and signed zeros signed infinity.
#[must_use]
pub fn rsqrt(x: Scalar) -> Scalar {
    x.sqrt().recip()
}
/// Wraps `x` into `[lo, hi)`, mapping the upper endpoint back to `lo`.
///
/// Nonfinite arguments and empty or reversed ranges yield NaN.
///
/// # Examples
///
/// ```
/// use vonk_math::wrap;
///
/// assert_eq!(wrap(-10.0, 0.0, 360.0), 350.0);
/// assert_eq!(wrap(180.0, -180.0, 180.0), -180.0);
/// ```
#[must_use]
pub fn wrap(x: Scalar, lo: Scalar, hi: Scalar) -> Scalar {
    if ![x, lo, hi].into_iter().all(f32::is_finite) || lo >= hi {
        return Scalar::NAN;
    }
    if (lo..hi).contains(&x) {
        return x;
    }
    // Reduce each operand before subtracting so a large x cannot round
    // away the offset of the interval.
    let width = hi as f64 - lo as f64;
    let y = (lo as f64 + ((x as f64 % width) - (lo as f64 % width)).rem_euclid(width)) as f32;
    if y >= hi { lo } else { y }
}
/// Interpolates from `a` to `b`, extrapolating outside `0..=1`.
///
/// At `t = 0` or `t = 1`, returns the corresponding endpoint exactly,
/// even if the other endpoint is nonfinite.
#[must_use]
pub fn lerp(a: Scalar, b: Scalar, t: Scalar) -> Scalar {
    if t == 0. {
        a
    } else if t == 1. {
        b
    } else {
        (a as f64 + (b as f64 - a as f64) * t as f64) as f32
    }
}
/// Computes the unclamped interpolation parameter, yielding NaN for invalid or coincident endpoints.
fn fraction(a: f32, b: f32, x: f32) -> f64 {
    if a == b || !a.is_finite() || !b.is_finite() {
        return f64::NAN;
    }
    (x as f64 - a as f64) / (b as f64 - a as f64)
}
/// Returns the fraction `t` for which `lerp(a, b, t)` reaches `x`.
///
/// Descending ranges are valid. Equal or nonfinite bounds yield NaN.
#[must_use]
pub fn inverse_lerp(a: Scalar, b: Scalar, x: Scalar) -> Scalar {
    fraction(a, b, x) as f32
}
/// Maps `a` to `c` and `b` to `d`, extrapolating beyond either endpoint.
///
/// Either range may descend. Equal or nonfinite input bounds yield NaN.
#[must_use]
pub fn remap(x: Scalar, a: Scalar, b: Scalar, c: Scalar, d: Scalar) -> Scalar {
    let t = fraction(a, b, x);
    if t == 1. {
        d
    } else if t == 0. {
        c
    } else {
        (c as f64 + (d as f64 - c as f64) * t) as f32
    }
}
/// Eases from zero at `a` to one at `b` with a cubic curve.
///
/// The slope vanishes at both ends. Values beyond the endpoints saturate.
/// As with [`inverse_lerp`], equal or nonfinite bounds yield NaN.
#[must_use]
pub fn smoothstep(a: Scalar, b: Scalar, x: Scalar) -> Scalar {
    let t = fraction(a, b, x).clamp(0., 1.);
    (t * t * (3. - 2. * t)) as f32
}
/// Applies quintic easing with zero slope and curvature at both endpoints.
///
/// Bounds and saturation follow [`smoothstep`].
#[must_use]
pub fn smootherstep(a: Scalar, b: Scalar, x: Scalar) -> Scalar {
    let t = fraction(a, b, x).clamp(0., 1.);
    (t * t * t * (10. + t * (-15. + 6. * t))) as f32
}
