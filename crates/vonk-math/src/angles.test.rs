//! Conversions and arithmetic retain whole turns. Wrapping and shortest-path
//! interpolation make the choice of direction at a half-turn observable.
//!
//! The path from just below a full turn to just above zero distinguishes
//! circular interpolation from an ordinary arithmetic mean.

use vonk_math::*;

#[test]
fn endpoints_cross_the_wrap_in_each_unit() {
    let d = Degrees::new(45.);
    let b = Degrees::new(315.);
    assert_eq!(Degrees::new(0.5).to_degrees(), 0.5);
    assert_eq!(d.to_degrees(), 45.);
    assert!(d.to_radians().approx_eq(PI / 4.));
    assert_eq!(b.normalize_angle(), Degrees::new(-45.));
    assert_eq!(d.shortest_angle_delta(b), Degrees::new(-90.));
    assert_eq!(d.lerp_angle(b, 0.5), Degrees::new(0.));
    let t = Turns::new(0.25);
    let b = Turns::new(0.875);
    assert_eq!(Turns::new(0.5).to_turns(), 0.5);
    assert_eq!(t.to_turns(), 0.25);
    assert_eq!(b.normalize_angle(), Turns::new(-0.125));
    assert_eq!(t.shortest_angle_delta(b), Turns::new(-0.375));
    assert_eq!(t.lerp_angle(b, 0.5), Turns::new(0.0625));
    let r = Radians::new(0.5);
    let b = Radians::new(5.5);
    assert_eq!(r.to_radians(), 0.5);
    assert!(r.to_degrees().approx_eq(28.64789));
    assert!(Radians::from_degrees(0.5).to_radians().approx_eq(PI / 360.));
    assert!(b.normalize_angle().to_radians().approx_eq(5.5 - TAU));
    assert!(r.shortest_angle_delta(b).to_radians().approx_eq(5. - TAU));
    assert!(r.lerp_angle(b, 0.5).to_radians().approx_eq(3. - PI));
    let (s, c) = r.sin_cos();
    assert!(s.approx_eq(0.47942555) && c.approx_eq(0.87758255));
}

/// Distinguishes unit conversion from reducing an angle modulo one revolution.
#[test]
fn conversions_retain_turns_until_explicit_wrapping() {
    assert_eq!(Degrees::new(540.).to_degrees(), 540.);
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
    assert_eq!(
        Degrees::new(45.).shortest_angle_delta(Degrees::new(315.)),
        Degrees::new(-90.)
    );
    assert_eq!(
        Turns::new(0.25).shortest_angle_delta(Turns::new(0.875)),
        Turns::new(-0.375)
    );
    assert!(
        Radians::new(0.5)
            .lerp_angle(Radians::new(5.5), 0.5)
            .to_radians()
            .approx_eq(3. - PI)
    );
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
