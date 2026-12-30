use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use vonk_math::{Point2, Radians, Vector2};
use vonk_snap::{nearest_segment, nearest_vertex, snap_angle, snap_direction, snap_grid};

const TOLERANCE: f32 = 1e-6;
const ORIGIN: Point2 = Point2::new(0., 0.);

#[path = "../tests/support/path.rs"]
mod path;

#[test]
fn mirrored_legs_keep_the_first_vertex_and_projection_at_distinct_radii() {
    let mut points = path::open_arch();
    assert_eq!(points.len(), 64);
    for x in [-3., 3.] {
        assert_eq!(nearest_vertex(ORIGIN, &points, 4.99), None);
        assert_eq!(nearest_segment(ORIGIN, &points, 2.99), None);
        for extra in [0., 0.01] {
            let vertex = nearest_vertex(ORIGIN, &points, 5. + extra).unwrap();
            assert_eq!((vertex.index, vertex.point), (30, Point2::new(x, -4.)));
            let hit = nearest_segment(ORIGIN, &points, 3. + extra).unwrap();
            assert_eq!(
                (hit.segment, hit.t, hit.point),
                (30, 0.25, Point2::new(x, 0.))
            );
        }
        points.reverse();
    }
    assert_eq!(nearest_segment(ORIGIN, &points, 0.), None);
    points.push(points[0]);
    let closing = nearest_segment(ORIGIN, &points, 0.).unwrap();
    assert_eq!(
        (closing.segment, closing.t, closing.point),
        (63, 0.5, ORIGIN)
    );
}

#[test]
fn grid_rounds_midpoints_away_from_zero() {
    assert_eq!(
        snap_grid(Point2::new(-3., 1.), 2.),
        Some(Point2::new(-4., 2.))
    );
    assert_eq!(
        snap_grid(Point2::new(-2.75, -0.5), 2.),
        Some(Point2::new(-2., 0.))
    );
}

#[test]
fn grid_handles_wide_ratios_and_rejects_overflow() {
    let point = Point2::new(f32::MAX, 1.);
    assert_eq!(snap_grid(point, f32::MIN_POSITIVE), Some(point));
    assert_eq!(snap_grid(point, 2e38), None);
}

#[test]
fn angle_wraps_and_breaks_midpoint_ties_counterclockwise() {
    let step = Radians::new(FRAC_PI_2);
    for angle in [-0.1, TAU - 0.1, 2. * TAU + 0.1] {
        assert_eq!(snap_angle(Radians::new(angle), step), Some(Radians::ZERO));
    }
    assert_eq!(snap_angle(Radians::new(FRAC_PI_4), step), Some(step));
    assert_eq!(
        snap_angle(Radians::new(-FRAC_PI_4), step),
        Some(Radians::ZERO)
    );
    assert_eq!(
        snap_angle(Radians::new(6.2), Radians::new(2.)),
        Some(Radians::ZERO)
    );
}

#[test]
fn direction_returns_a_unit_heading() {
    let step = Radians::new(FRAC_PI_2);
    assert!(
        snap_direction(Vector2::new(1., 4.), step)
            .unwrap()
            .abs_diff_eq(Vector2::Y, TOLERANCE)
    );
    assert_eq!(snap_direction(Vector2::new(0., 0.), step), None);
    assert_eq!(snap_direction(Vector2::new(1., f32::INFINITY), step), None);
}

#[test]
fn invalid_spacing_and_nonfinite_coordinates_are_rejected() {
    for spacing in [0., -1., f32::NAN, f32::INFINITY] {
        assert_eq!(snap_grid(ORIGIN, spacing), None);
        assert_eq!(snap_angle(Radians::ZERO, Radians::new(spacing)), None);
        assert_eq!(snap_direction(Vector2::X, Radians::new(spacing)), None);
    }
    assert_eq!(snap_angle(Radians::new(f32::NAN), Radians::new(1.)), None);
    assert_eq!(snap_grid(Point2::new(f32::NAN, 1.), 1.), None);
}

#[test]
fn vertex_search_includes_boundary_and_keeps_first_tie() {
    let points = [
        Point2::new(6., 0.),
        Point2::new(3., 4.),
        Point2::new(-5., 0.),
    ];
    let hit = nearest_vertex(ORIGIN, &points, 5.).unwrap();
    assert_eq!((hit.index, hit.point), (1, points[1]));
    assert_eq!(nearest_vertex(ORIGIN, &points, 4.99), None);
}

#[test]
fn polyline_reports_local_parameter_on_winning_segment() {
    let points = [ORIGIN, Point2::new(4., 0.), Point2::new(4., 8.)];
    let query = Point2::new(5., 2.);
    let hit = nearest_segment(query, &points, 1.).unwrap();
    assert_eq!(
        (hit.segment, hit.t, hit.point),
        (1, 0.25, Point2::new(4., 2.))
    );
    assert_eq!(nearest_segment(query, &points, 0.99), None);
    let joint = nearest_segment(points[1], &points, 0.).unwrap();
    assert_eq!((joint.segment, joint.t), (0, 1.));
}

#[test]
fn projections_clamp_at_both_ends_and_handle_duplicate_samples() {
    let end = Point2::new(2., 2.);
    for (query, expected, t) in [
        (Point2::new(-1., 0.), ORIGIN, 0.),
        (Point2::new(3., 2.), end, 1.),
    ] {
        let hit = nearest_segment(query, &[ORIGIN, end], 1.).unwrap();
        assert_eq!((hit.point, hit.t), (expected, t));
    }
    let hit = nearest_segment(end, &[end, end, ORIGIN], 0.).unwrap();
    assert_eq!((hit.segment, hit.t, hit.point), (0, 0., end));
}

#[test]
fn distant_queries_preserve_the_segment_height() {
    let points = [Point2::new(0., 1.), Point2::new(4., 1.)];
    let hit = nearest_segment(Point2::new(3., 1e30), &points, 1e30).unwrap();
    assert_eq!(hit.point, Point2::new(3., 1.));
}

#[test]
fn projection_handles_extreme_scales_and_zero_radius() {
    for x in [f32::MAX, f32::MIN_POSITIVE] {
        let points = [Point2::new(-x, -x), Point2::new(x, x)];
        assert_eq!(nearest_segment(ORIGIN, &points, 0.).unwrap().point, ORIGIN);
        assert_eq!(nearest_vertex(ORIGIN, &points, x), None);
    }
}

#[test]
fn searches_reject_invalid_geometry_or_radius_and_missing_candidates() {
    let bad = Point2::new(0., f32::NAN);
    assert_eq!(nearest_vertex(ORIGIN, &[], 1.), None);
    assert_eq!(nearest_segment(ORIGIN, &[], 1.), None);
    assert_eq!(nearest_segment(ORIGIN, &[ORIGIN], 1.), None);
    for (query, points, radius) in [
        (bad, [ORIGIN; 3], 1.),
        (ORIGIN, [ORIGIN, ORIGIN, bad], 1.),
        (ORIGIN, [ORIGIN; 3], -1.),
        (ORIGIN, [ORIGIN; 3], f32::NAN),
        (ORIGIN, [ORIGIN; 3], f32::INFINITY),
    ] {
        assert_eq!(nearest_vertex(query, &points, radius), None);
        assert_eq!(nearest_segment(query, &points, radius), None);
    }
}
