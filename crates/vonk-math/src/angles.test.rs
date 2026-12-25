//! Conversions and arithmetic retain whole turns. Wrapping and shortest-path
//! interpolation make the choice of direction at a half-turn observable.
//!
//! The path from just below a full turn to just above zero distinguishes
//! circular interpolation from an ordinary arithmetic mean.

use vonk_math::*;

/// Distinguishes unit conversion from reducing an angle modulo one revolution.
#[test]
fn conversions_retain_turns_until_explicit_wrapping() {
    assert_eq!(Degrees::from(Turns::new(1.5)), Degrees::new(540.));
    assert_eq!(Turns::from(Radians::new(PI)), Turns::new(0.5));
    assert_eq!(Turns::new(0.5).normalize_angle().to_turns(), -0.5);
    assert_eq!(Turns::from(Degrees::new(-450.)), Turns::new(-1.25));
    assert!(
        Radians::from(Turns::new(-0.25))
            .to_radians()
            .approx_eq(-PI / 2.)
    );
    assert!(Degrees::new(180.).to_radians().approx_eq(PI));
}

/// Checks that ordinary arithmetic can produce values beyond a single turn.
#[test]
fn arithmetic_does_not_wrap_degrees_or_turns() {
    let d = Degrees::new(270.);
    let t = Turns::new(0.75);
    assert_eq!((-d + d / 2.) * 4., Degrees::new(-540.));
    assert_eq!((-t + t / 2.) * 4., Turns::new(-1.5));
    assert_eq!(t.lerp_angle(Turns::new(0.25), 0.5), Turns::new(-0.5));
}

/// Exercises explicit wrapping and interpolation across the angular cut.
#[test]
fn wraps_and_interpolates_shortest_path() {
    let a = Degrees::new(350.);
    assert_eq!(a.normalize_angle(), Degrees::new(-10.));
    assert_eq!(a.lerp_angle(Degrees::new(10.), 0.5), Degrees::ZERO);
    assert_eq!(Radians::new(PI).normalize_angle(), Radians::new(-PI));
    assert!(
        Radians::from(a)
            .shortest_angle_delta(Radians::ZERO)
            .to_degrees()
            .abs_diff_eq(10., 0.00005)
    );
    assert!(Degrees::from(Radians::from(a)).approx_eq(a));
}
