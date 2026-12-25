//! Extreme complex operands expose intermediate overflow. Shared interval
//! endpoints distinguish singleton intersections from empty ones.
//!
//! Unit interval construction rejects out-of-range values. Explicit saturation
//! maps positive infinity to one but still rejects NaN.

use vonk_math::*;

/// Uses extreme finite components to catch premature overflow in complex arithmetic.
#[test]
fn complex_products_and_division_handle_extreme_magnitudes() {
    let a = Complex::new(3., 4.);
    assert_eq!(a.magnitude(), 5.);
    assert_eq!(a * a.conjugate(), Complex::new(25., 0.));
    assert_eq!(a.try_div(Complex::default()), None);
    let b = Complex::new(f32::MAX, f32::MAX);
    assert_eq!(b.try_div(b), Some(Complex::new(1., 0.)));
    assert!(a.try_div(Complex::new(f32::NAN, 1.)).is_none());
}

/// Checks signs and quadrants of complex results and their phase.
#[test]
fn complex_arithmetic_and_argument_distinguish_quadrants() {
    let a = Complex::new(1., -2.);
    let b = Complex::new(2., 3.);
    assert_eq!(a + b, Complex::new(3., 1.));
    assert_eq!(a - b, Complex::new(-1., -5.));
    assert_eq!(-b, Complex::new(-2., -3.));
    assert!(
        Complex::new(-1., 1.)
            .argument()
            .to_radians()
            .approx_eq(0.75 * PI)
    );
    assert!(
        Complex::new(0., -1.)
            .argument()
            .to_radians()
            .approx_eq(-PI / 2.)
    );
}

/// Separates a singleton interval intersection from an empty one.
#[test]
fn closed_intervals_keep_shared_endpoints_and_reject_empty_intersections() {
    assert!(Interval::try_new(1., 0.).is_none());
    let i = Interval::try_new(-1., 1.).unwrap();
    let j = Interval::try_new(1., 2.).unwrap();
    assert_eq!(i.intersection(j).unwrap().bounds(), [1., 1.]);
    assert!(i.contains(i.clamp(-2.)));
    assert_eq!(i.intersection(Interval::try_new(1.5, 3.).unwrap()), None);
    assert!(Interval::try_new(0., f32::INFINITY).is_none());
}

/// Contrasts checked construction with explicit clamping of a unit fraction.
#[test]
fn unit_interval_only_clamps_when_requested() {
    assert!(UnitInterval::try_new(1.1).is_none());
    assert_eq!(UnitInterval::saturate(f32::INFINITY).unwrap().get(), 1.);
    assert!(UnitInterval::saturate(f32::NAN).is_none());
}
