//! Endpoint and signed-zero cases distinguish closed clamping, half-open
//! wrapping and interpolation that can extrapolate beyond its inputs.
//!
//! An exact interpolation endpoint must survive a nonfinite value at the unused
//! end. Evaluating both weighted terms would introduce a NaN.

use vonk_math::*;

#[test]
fn quarter_steps_differ_and_negative_periods_wrap() {
    assert_eq!(clamp(3., 0., 2.), 2.);
    assert_eq!(saturate(-0.5), 0.);
    assert_eq!(sign(0.5), 1.);
    assert_eq!(sign(-0.).to_bits(), (-0_f32).to_bits());
    assert!(!is_near_zero(0.5, 0.001));
    assert!(is_near_zero(-0.001, 0.001));
    assert!(rsqrt(0.5).approx_eq(2_f32.sqrt()));
    assert_eq!(wrap(-4.5, 0., 2.), 1.5);
    assert_eq!(wrap(2., 0., 2.), 0.);
    assert_eq!(lerp(-2., 4., 0.75), 2.5);
    assert_eq!(inverse_lerp(-2., 4., 2.5), 0.75);
    assert_eq!(remap(0.5, 0., 1., -2., 4.), 1.);
    assert_eq!(smoothstep(0., 1., 0.25), 5. / 32.);
    assert_eq!(smootherstep(0., 1., 0.25), 53. / 512.);
}

const TOLERANCE: f32 = 1e-6;

#[test]
fn interpolation_matches_exact_dyadic_weighted_sums() {
    for i in 0..10_000 {
        let a = (i % 100 - 50) as f32;
        let b = (i / 100 - 50) as f32;
        let t = (i % 513 - 128) as f32 / 256.;
        let expected = (1. - t) * a + t * b;
        assert_eq!(lerp(a, b, t), expected);
        if a != b {
            assert_eq!(inverse_lerp(a, b, expected), t);
        }
    }
}

/// Exercises reciprocal square root at signed zero, nonfinite values and the domain boundary.
#[test]
fn reciprocal_square_root_obeys_ieee_signs_and_domain() {
    assert_eq!(rsqrt(0.), f32::INFINITY);
    assert_eq!(rsqrt(-0.), f32::NEG_INFINITY);
    assert!(rsqrt(-1.).is_nan());
    assert_eq!(rsqrt(4.), 0.5);
}

/// Checks degenerate valid bounds separately from reversed or undefined bounds.
#[test]
fn clamp_includes_singletons_and_propagates_invalid_bounds() {
    assert_eq!(clamp(-3., -2., 4.), -2.);
    assert_eq!(clamp(5., -2., 4.), 4.);
    assert_eq!(clamp(0., 2., 2.), 2.);
    assert!(clamp(1., 2., 0.).is_nan());
    assert!(clamp(f32::NAN, 0., 1.).is_nan());
    assert!(clamp(1., 0., f32::NAN).is_nan());
}

/// Uses values on opposite sides of the wrap discontinuity to check sign conventions.
#[test]
fn signed_wrap_distinguishes_both_sides_of_the_cut() {
    let below = f32::from_bits(PI.to_bits() - 1);
    let above = f32::from_bits(PI.to_bits() + 1);
    assert_eq!(wrap(-above, -PI, PI), below);
    assert_eq!(wrap(above, -PI, PI), -below);
    assert_eq!(wrap(PI, -PI, PI), -PI);
}

/// Checks endpoint selection without requiring arithmetic on the unused endpoint.
#[test]
fn exact_endpoints_ignore_an_unused_nonfinite_value() {
    assert_eq!(lerp(2., f32::NAN, 0.), 2.);
    assert_eq!(lerp(f32::INFINITY, -3., 1.), -3.);
    assert_eq!(remap(4., 4., 2., 7., f32::NAN), 7.);
    assert_eq!(remap(2., 4., 2., f32::INFINITY, 5.), 5.);
    assert_eq!(sign(-0.).to_bits(), (-0.0_f32).to_bits());
    assert_eq!(sign(-2.), -1.);
}

/// Separates bounded interpolation from evaluation outside the nominal range.
#[test]
fn scalar_bounds_and_extrapolation() {
    assert_eq!(remap(3., 2., 0., 0., 10.), -5.);
    assert!(inverse_lerp(1., 1., 0.).is_nan());
    assert_eq!(wrap(-1., 0., 4.), 3.);
    assert!(wrap(0., 2., 1.).is_nan());
    assert_eq!(lerp(-Scalar::MAX, Scalar::MAX, 0.5), 0.);
    assert_eq!(smoothstep(1., 0., 0.5), 0.5);
    assert_eq!(smootherstep(0., 1., 3.), 1.);
    assert!(is_near_zero(sign(-0.), TOLERANCE));
    assert_eq!(saturate(f32::INFINITY), 1.);
}
