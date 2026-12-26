#![doc = include_str!("../README.md")]

use vonk_math::{Point2, Vector2};

/// Caps each table at 4096 chords (32 KiB of cumulative distances plus the origin).
pub const MAX_SUBDIVISIONS: usize = 4096;

/// A directed planar cubic specified by four controls in traversal order.
///
/// Queries return `None` for any nonfinite control, invalid argument or
/// result that overflows the requested `f32` point or vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment2 {
    /// Start, outgoing handle, incoming handle and end.
    CubicBezier([Point2; 4]),
    /// Previous, start, end and next points with uniform knot spacing.
    CatmullRom([Point2; 4]),
}

impl Segment2 {
    /// Evaluates the centerline at a dimensionless parameter in `0..=1`.
    pub fn position(&self, t: f64) -> Option<Point2> {
        let ([x, y], _) = self.evaluate(t)?;
        point(x, y)
    }

    /// Returns the derivative with respect to `t` in `0..=1`, including zero at stationary points.
    pub fn tangent(&self, t: f64) -> Option<Vector2> {
        let (_, [dx, dy]) = self.evaluate(t)?;
        let vector = Vector2::new(dx as f32, dy as f32);
        (vector.x.is_finite() && vector.y.is_finite()).then_some(vector)
    }

    /// Builds a reusable distance lookup from equally spaced parameter samples.
    ///
    /// Returns `None` for nonfinite controls, zero subdivisions or counts above [`MAX_SUBDIVISIONS`].
    pub fn arc_length_table(&self, subdivisions: usize) -> Option<ArcLengthTable> {
        if !(1..=MAX_SUBDIVISIONS).contains(&subdivisions) {
            return None;
        }
        let (mut previous, _) = self.evaluate(0.)?;
        let mut distances = Vec::with_capacity(subdivisions + 1);
        let mut length = 0.;
        distances.push(length);
        for i in 1..=subdivisions {
            let ([x, y], _) = self.evaluate(i as f64 / subdivisions as f64)?;
            length += (x - previous[0]).hypot(y - previous[1]);
            distances.push(length);
            previous = [x, y];
        }
        Some(ArcLengthTable {
            segment: *self,
            distances,
        })
    }

    fn evaluate(&self, t: f64) -> Option<([f64; 2], [f64; 2])> {
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        let (Self::CubicBezier(controls) | Self::CatmullRom(controls)) = self;
        if controls
            .iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite())
        {
            return None;
        }
        // Both cubics share the Hermite basis once their endpoint derivatives are known.
        let axis = |[a, b, c, d]: [f64; 4]| {
            let (start, end, m0, m1) = match self {
                Self::CubicBezier(_) => (a, d, 3. * (b - a), 3. * (d - c)),
                Self::CatmullRom(_) => (b, c, (c - a) / 2., (d - b) / 2.),
            };
            let u = 1. - t;
            let delta = end - start;
            let base = if t <= 0.5 {
                start + delta * t * t * (1. + 2. * u)
            } else {
                end - delta * u * u * (1. + 2. * t)
            };
            let position = base + t * u * (u * m0 - t * m1);
            let tangent = 6. * t * u * delta + u * (1. - 3. * t) * m0 + t * (3. * t - 2.) * m1;
            (position, tangent)
        };
        let (x, dx) = axis(controls.map(|p| f64::from(p.x)));
        let (y, dy) = axis(controls.map(|p| f64::from(p.y)));
        Some(([x, y], [dx, dy]))
    }
}

fn point(x: f64, y: f64) -> Option<Point2> {
    let p = Point2::new(x as f32, y as f32);
    (p.x.is_finite() && p.y.is_finite()).then_some(p)
}

/// An immutable snapshot of a segment and its cumulative chord lengths.
#[derive(Clone, Debug)]
pub struct ArcLengthTable {
    segment: Segment2,
    distances: Vec<f64>,
}

impl ArcLengthTable {
    /// Returns the approximate centerline length in control-point units.
    #[must_use]
    pub fn length(&self) -> f64 {
        self.distances[self.distances.len() - 1]
    }

    /// Samples at a traveled distance with a signed offset along the left unit normal.
    ///
    /// Both arguments use control-point units. Returns `None` for nonfinite inputs,
    /// distances outside `[0, length]`, overflowing points or a nonzero offset at
    /// a zero derivative. Distance zero always selects the start.
    pub fn sample(&self, distance: f64, offset: f64) -> Option<Point2> {
        if !offset.is_finite() || !(0.0..=self.length()).contains(&distance) {
            return None;
        }
        let t = if distance == 0. {
            0.
        } else if distance == self.length() {
            1.
        } else {
            let upper = self.distances.partition_point(|&d| d < distance);
            let lower = upper - 1;
            let start = self.distances[lower];
            let fraction = (distance - start) / (self.distances[upper] - start);
            (lower as f64 + fraction) / (self.distances.len() - 1) as f64
        };
        let ([x, y], [dx, dy]) = self.segment.evaluate(t)?;
        if offset == 0. {
            return point(x, y);
        }
        let speed = dx.hypot(dy);
        if speed == 0. {
            return None;
        }
        point(x - dy / speed * offset, y + dx / speed * offset)
    }
}
