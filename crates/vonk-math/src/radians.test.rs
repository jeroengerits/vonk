//! Arithmetic and conversion must retain whole turns. Checking only sine
//! and cosine would let a wrapped angle pass for the original value.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use vonk_math::Radians;

const TOLERANCE: f32 = 1e-6;

/// Checks the additive identity used by a default angle.
#[test]
fn default_returns_zero() {
    assert_eq!(Radians::default(), Radians::ZERO);
    assert_eq!(Radians::ZERO.to_radians(), 0.0);
}

/// Uses angles outside a full revolution to distinguish storage from wrapping.
#[test]
fn new_preserves_unwrapped_angles() {
    for angle in [-2.0 * TAU, -0.5, 0.25, TAU + 1.0] {
        assert_eq!(Radians::new(angle).to_radians(), angle);
    }
}

/// Checks sign and complete revolutions during conversion between radians and degrees.
#[test]
fn degree_conversions_preserve_direction_and_turns() {
    for (degrees, radians) in [(-90.0, -FRAC_PI_2), (180.0, PI), (360.0, TAU)] {
        assert!((Radians::from_degrees(degrees).to_radians() - radians).abs() <= TOLERANCE);
        assert!((Radians::new(radians).to_degrees() - degrees).abs() <= TOLERANCE);
    }
}

/// Exercises results outside a single turn under angle arithmetic.
#[test]
fn arithmetic_preserves_unwrapped_angles() {
    let a = Radians::new(5.0);
    let b = Radians::new(2.0);
    assert_eq!(a + b, Radians::new(7.0));
    assert_eq!(b - a, Radians::new(-3.0));
    assert_eq!(-a, Radians::new(-5.0));
    assert_eq!(a * 2.0, Radians::new(10.0));
    assert_eq!(a / 2.0, Radians::new(2.5));
}

/// Compares the sine and cosine components with expected unit-circle coordinates.
#[test]
fn sin_cos_follows_the_unit_circle() {
    for sign in [-1.0, 1.0] {
        let (sin, cos) = Radians::new(sign * FRAC_PI_2).sin_cos();
        assert!((sin - sign).abs() <= TOLERANCE);
        assert!(cos.abs() <= TOLERANCE);
    }
}
