//! Extreme complex operands expose intermediate overflow. Shared interval
//! endpoints distinguish singleton intersections from empty ones.
//!
//! Unit interval construction rejects out-of-range values. Explicit saturation
//! maps positive infinity to one but still rejects NaN.

use vonk_math::*;

#[test]
fn unequal_operands_preserve_order_and_reduce_fractions() {
    let z = Complex::new(1., 2.);
    assert_eq!((z.re, z.im), (1., 2.));
    assert_eq!(z.conjugate(), Complex::new(1., -2.));
    assert!(z.magnitude().approx_eq(5_f32.sqrt()));
    assert!(z.argument().to_radians().approx_eq(1.1071488));
    assert_eq!(z.try_div(Complex::new(2., -1.)), Some(Complex::new(0., 1.)));
    assert_eq!(z.try_div(Complex::default()), None);
    let a = Fraction::try_new(-6, -10).unwrap();
    let b = Fraction::try_new(2, 3).unwrap();
    assert_eq!(a.terms(), [3, 5]);
    assert_eq!(a.checked_add(b).unwrap().terms(), [19, 15]);
    assert_eq!(a.checked_sub(b).unwrap().terms(), [-1, 15]);
    assert_eq!(a.checked_mul(b).unwrap().terms(), [2, 5]);
    assert_eq!(a.checked_div(b).unwrap().terms(), [9, 10]);
    assert_eq!(a.checked_div(Fraction::try_new(0, 1).unwrap()), None);
}

#[test]
fn partial_overlap_and_clamping_preserve_closed_endpoints() {
    let a = Interval::try_new(0., 2.).unwrap();
    assert_eq!(a.bounds(), [0., 2.]);
    assert!(a.contains(0.5) && a.contains(2.) && !a.contains(2.5));
    assert_eq!(
        a.intersection(Interval::try_new(1., 3.).unwrap())
            .unwrap()
            .bounds(),
        [1., 2.]
    );
    assert_eq!(a.clamp(-0.5), 0.);
    assert_eq!(UnitInterval::try_new(0.5).unwrap().get(), 0.5);
    assert_eq!(UnitInterval::try_new(0.4).unwrap().get(), 0.4);
    assert_eq!(UnitInterval::try_new(1.5), None);
    assert_eq!(UnitInterval::saturate(1.5).unwrap().get(), 1.);
}

#[test]
fn scalar_comparisons_include_exact_error_budgets() {
    let x = 1_f32;
    assert!(x.relative_eq(2., 0., 0.5));
    assert!(!x.relative_eq(2., 0., 0.5_f32.next_down()));
    assert!(x.ulps_eq(x.next_up(), 1));
    assert!(!x.ulps_eq(x.next_up(), 0));
    assert!(x.approx_eq(x.next_up()));
    assert!(!x.approx_eq(1.001));
    assert!(x.abs_diff_eq(1.125, 0.125));
    assert!(!x.abs_diff_eq(1.125, 0.125_f32.next_down()));
}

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
