use vonk_math::{Point2, Vector2};
use vonk_spline::{MAX_SUBDIVISIONS, Segment2};

const TOLERANCE: f64 = 1e-5;
const P: fn(f32, f32) -> Point2 = Point2::new;

#[path = "../tests/support/road.rs"]
mod road;

fn check_point(point: Point2, (x, y): (f64, f64)) {
    assert!(
        (f64::from(point.x) - x).abs() < TOLERANCE,
        "{point:?} vs ({x}, {y})"
    );
    assert!(
        (f64::from(point.y) - y).abs() < TOLERANCE,
        "{point:?} vs ({x}, {y})"
    );
}

#[test]
fn shared_controls_give_distinct_positions_and_unnormalized_derivatives() {
    for (curve, position, (dx, dy)) in [
        (road::BEZIER, (1.058788, 3.564729), (14.7972, 3.9051)),
        (road::CATMULL_ROM, (2.159394, 5.1584145), (6.3986, 3.28255)),
    ] {
        check_point(curve.position(0.37).unwrap(), position);
        let tangent = curve.tangent(0.37).unwrap();
        assert!((f64::from(tangent.x) - dx).abs() < TOLERANCE);
        assert!((f64::from(tangent.y) - dy).abs() < TOLERANCE);
    }
}

#[test]
fn uneven_roads_sample_both_lanes_at_a_fraction_of_chord_length() {
    for (curve, chord, length, center, left, right) in [
        (
            road::BEZIER,
            197_f64.sqrt(),
            16.078728472,
            (1.29453310, 3.62409107),
            (0.94497001, 5.08279106),
            (1.64409618, 2.16539109),
        ),
        (
            road::CATMULL_ROM,
            40_f64.sqrt(),
            6.492126154,
            (2.11622530, 5.13621066),
            (1.42873934, 6.46938847),
            (2.80371126, 3.80303286),
        ),
    ] {
        assert!((curve.arc_length_table(1).unwrap().length() - chord).abs() < TOLERANCE);
        let arc = curve.arc_length_table(64).unwrap();
        assert!((arc.length() - length).abs() < TOLERANCE);
        let distance = arc.length() * 0.37;
        check_point(arc.sample(distance, 0.).unwrap(), center);
        check_point(arc.sample(distance, 1.5).unwrap(), left);
        check_point(arc.sample(distance, -1.5).unwrap(), right);
    }
}

fn arch() -> Segment2 {
    Segment2::CubicBezier([P(0., 0.), P(0., 2.), P(2., 2.), P(2., 0.)])
}

#[test]
fn bezier_interpolates_outer_controls_and_follows_handles() {
    let curve = arch();
    assert_eq!(curve.position(0.), Some(P(0., 0.)));
    assert_eq!(curve.position(1.), Some(P(2., 0.)));
    assert_eq!(curve.position(0.5), Some(P(1., 1.5)));
    assert_eq!(curve.tangent(0.), Some(Vector2::new(0., 6.)));
    assert_eq!(curve.tangent(1.), Some(Vector2::new(0., -6.)));
    assert_eq!(curve.tangent(0.5), Some(Vector2::new(3., 0.)));
}

#[test]
fn uniform_catmull_rom_interpolates_inner_controls() {
    let curve = Segment2::CatmullRom([P(-2., 0.), P(0., 2.), P(2., 2.), P(4., 0.)]);
    assert_eq!(curve.position(0.), Some(P(0., 2.)));
    assert_eq!(curve.position(1.), Some(P(2., 2.)));
    assert_eq!(curve.position(0.5), Some(P(1., 2.25)));
    assert_eq!(curve.tangent(0.), Some(Vector2::new(2., 1.)));
    assert_eq!(curve.tangent(1.), Some(Vector2::new(2., -1.)));
    assert_eq!(curve.tangent(0.5), Some(Vector2::new(2., 0.)));
}

#[test]
fn straight_line_uses_distance_even_when_speed_varies() {
    let curve = Segment2::CubicBezier([Point2::ORIGIN, Point2::ORIGIN, Point2::ORIGIN, P(8., 0.)]);
    let arc = curve.arc_length_table(8).unwrap();
    assert_eq!(arc.length(), 8.);
    assert_eq!(arc.sample(1., 0.), Some(P(1., 0.)));
    assert_eq!(arc.sample(8., -3.), Some(P(8., -3.)));
    assert_eq!(arc.sample(0., 0.), Some(Point2::ORIGIN));
    assert_eq!(arc.sample(0., 1.), None);
}

#[test]
fn subdivision_resolves_the_arch_and_offsets_follow_the_left_normal() {
    assert_eq!(arch().arc_length_table(1).unwrap().length(), 2.);
    let arc = arch().arc_length_table(MAX_SUBDIVISIONS).unwrap();
    assert!((arc.length() - 4.).abs() < TOLERANCE);
    assert_eq!(arc.sample(0., 2.), Some(P(-2., 0.)));
    assert_eq!(arc.sample(arc.length() / 2., 2.), Some(P(1., 3.5)));
    assert_eq!(arc.sample(arc.length(), 2.), Some(P(4., 0.)));
}

#[test]
fn distance_interpolation_returns_a_point_on_the_curve() {
    let arc = arch().arc_length_table(2).unwrap();
    assert_eq!(arc.sample(arc.length() / 4., 0.), Some(P(0.3125, 1.125)));
}

#[test]
fn coincident_controls_have_no_normal() {
    let controls = [P(3., -7.); 4];
    for curve in [
        Segment2::CubicBezier(controls),
        Segment2::CatmullRom(controls),
    ] {
        assert_eq!(curve.tangent(0.4), Some(Vector2::ZERO));
        let arc = curve.arc_length_table(13).unwrap();
        assert_eq!(arc.length(), 0.);
        assert_eq!(arc.sample(0., 0.), Some(controls[0]));
        assert_eq!(arc.sample(0., -1.), None);
        assert_eq!(arc.sample(1., 0.), None);
    }
}

#[test]
fn wide_distances_survive_even_when_the_derivative_overflows_f32() {
    let left = P(-f32::MAX, 0.);
    let right = P(f32::MAX, 0.);
    let curve = Segment2::CubicBezier([left, left, right, right]);
    assert_eq!(curve.tangent(0.5), None);
    let arc = curve.arc_length_table(2).unwrap();
    assert_eq!(arc.length(), 2. * f64::from(f32::MAX));
    assert_eq!(arc.sample(arc.length() / 2., 1.), Some(P(0., 1.)));
    assert_eq!(arc.sample(arc.length() / 2., f64::MAX), None);
}

#[test]
fn invalid_inputs_are_rejected() {
    for count in [0, MAX_SUBDIVISIONS + 1, usize::MAX] {
        assert!(arch().arc_length_table(count).is_none());
    }
    let arc = arch().arc_length_table(4).unwrap();
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1., 5.] {
        assert_eq!(arch().position(invalid), None);
        assert_eq!(arch().tangent(invalid), None);
        assert_eq!(arc.sample(invalid, 0.), None);
    }
    assert_eq!(arc.sample(1., f64::NAN), None);
    let invalid = Segment2::CatmullRom([P(f32::NAN, 1.); 4]);
    assert!(invalid.arc_length_table(1).is_none());
    assert_eq!(invalid.position(0.), None);
}
