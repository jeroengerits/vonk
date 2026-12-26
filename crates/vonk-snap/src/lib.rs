#![doc = include_str!("../README.md")]

use std::f32::consts::TAU;
use vonk_math::{Point2, Radians, Vector2};

/// Snaps each coordinate to a multiple of the grid spacing in world units.
///
/// Midpoints round away from zero. Returns `None` for nonpositive spacing,
/// nonfinite inputs or a result outside the finite `f32` range.
pub fn snap_grid(point: Point2, spacing: f32) -> Option<Point2> {
    if !spacing.is_finite() || spacing <= 0. {
        return None;
    }
    let step = f64::from(spacing);
    let snap = |value: f32| ((f64::from(value) / step).round() * step) as f32;
    let result = Point2::new(snap(point.x), snap(point.y));
    finite(result).then_some(result)
}

/// Snaps a heading to the nearest increment in one counterclockwise turn.
///
/// Candidates are nonnegative multiples of `increment` below one turn.
/// The last interval ends at zero, even when shorter than the increment.
/// Midpoints go counterclockwise. Returns radians in `[0, TAU)` or `None`
/// for nonfinite inputs or a nonpositive increment.
pub fn snap_angle(angle: Radians, increment: Radians) -> Option<Radians> {
    let angle = f64::from(angle.to_radians());
    let step = f64::from(increment.to_radians());
    if !angle.is_finite() || !step.is_finite() || step <= 0. {
        return None;
    }
    let turn = f64::from(TAU);
    let heading = angle.rem_euclid(turn);
    let lower = (heading / step).floor() * step;
    let upper = (lower + step).min(turn);
    let nearest = if heading - lower < upper - heading {
        lower
    } else {
        upper
    };
    Some(Radians::new((nearest as f32) % TAU))
}

/// Returns a unit vector snapped counterclockwise from positive X using [`snap_angle`].
///
/// Returns `None` for zero or nonfinite vectors or invalid increments.
pub fn snap_direction(direction: Vector2, increment: Radians) -> Option<Vector2> {
    if !direction.x.is_finite() || !direction.y.is_finite() || direction == Vector2::new(0., 0.) {
        return None;
    }
    let heading = Radians::new(direction.y.atan2(direction.x));
    let (sin, cos) = snap_angle(heading, increment)?.sin_cos();
    Some(Vector2::new(cos, sin))
}

/// A vertex selected from the original sample order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexHit {
    /// Zero-based index in the input slice.
    pub index: usize,
    /// Coordinates of the selected vertex.
    pub point: Point2,
}

/// A projection onto a pair of consecutive samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentHit {
    /// Zero-based index of the first sample in the pair.
    pub segment: usize,
    /// Fraction along this segment from zero to one, or zero for coincident samples.
    pub t: f32,
    /// Closest point on the closed segment in world units.
    pub point: Point2,
}

/// Finds the first nearest vertex within the inclusive world-space radius.
///
/// Returns `None` for no match, negative radius or any nonfinite input.
pub fn nearest_vertex(query: Point2, vertices: &[Point2], radius: f32) -> Option<VertexHit> {
    nearest(
        query,
        vertices,
        radius,
        vertices
            .iter()
            .enumerate()
            .map(|(index, &point)| (distance_squared(query, point), VertexHit { index, point })),
    )
}

/// Finds the first nearest segment of an open polyline within the inclusive world-space radius.
///
/// Projections clamp to endpoints. Repeated samples form point candidates.
/// Returns `None` for fewer than two samples, no match, negative radius or
/// any nonfinite input.
pub fn nearest_segment(query: Point2, samples: &[Point2], radius: f32) -> Option<SegmentHit> {
    nearest(
        query,
        samples,
        radius,
        samples
            .windows(2)
            .enumerate()
            .map(|(segment, pair)| project(query, pair[0], pair[1], segment)),
    )
}

fn finite(point: Point2) -> bool {
    point.x.is_finite() && point.y.is_finite()
}

fn nearest<T>(
    query: Point2,
    samples: &[Point2],
    radius: f32,
    candidates: impl Iterator<Item = (f64, T)>,
) -> Option<T> {
    if !radius.is_finite() || radius < 0. || !finite(query) || !samples.iter().copied().all(finite)
    {
        return None;
    }
    let limit = f64::from(radius).powi(2);
    candidates
        .filter(|(d, _)| *d <= limit)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, hit)| hit)
}

fn delta(a: Point2, b: Point2) -> (f64, f64) {
    (
        f64::from(a.x) - f64::from(b.x),
        f64::from(a.y) - f64::from(b.y),
    )
}

fn distance_squared(a: Point2, b: Point2) -> f64 {
    let (x, y) = delta(a, b);
    x * x + y * y
}

fn project(query: Point2, a: Point2, b: Point2, segment: usize) -> (f64, SegmentHit) {
    let (dx, dy) = delta(b, a);
    let (x, y) = delta(query, a);
    let dot = x * dx + y * dy;
    let length_squared = dx * dx + dy * dy;
    if dot <= 0. {
        return (
            distance_squared(query, a),
            SegmentHit {
                segment,
                t: 0.,
                point: a,
            },
        );
    }
    let (bx, by) = delta(query, b);
    let remaining = -(bx * dx + by * dy);
    if remaining <= 0. {
        return (
            distance_squared(query, b),
            SegmentHit {
                segment,
                t: 1.,
                point: b,
            },
        );
    }
    // Interpolate from the nearer endpoint to limit cancellation on long segments.
    let (start, scale, cross) = if dot <= remaining {
        (a, dot / length_squared, dx * y - dy * x)
    } else {
        (b, -remaining / length_squared, dx * by - dy * bx)
    };
    let point = Point2::new(
        (f64::from(start.x) + dx * scale) as f32,
        (f64::from(start.y) + dy * scale) as f32,
    );
    (
        cross * cross / length_squared,
        SegmentHit {
            segment,
            t: (dot / length_squared).min(1.) as f32,
            point,
        },
    )
}
