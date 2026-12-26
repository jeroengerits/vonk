#![doc = include_str!("../README.md")]

use vonk_math::Point2;

/// A point's position relative to a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Containment {
    /// Strictly inside the polygon.
    Inside,
    /// On an edge or vertex.
    Boundary,
    /// Beyond the boundary or non-finite.
    Outside,
}

/// An immutable, simple convex polygon with an implicitly closed boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    boundary: Box<[Point2]>,
    signed_area: f64,
}

impl Region {
    /// Copies a clockwise or counterclockwise ring, preserving collinear subdivisions.
    ///
    /// Returns `None` for fewer than three vertices, non-finite coordinates,
    /// repeated vertices (including a closing copy), zero area, crossings,
    /// backtracking or concavity.
    pub fn new(boundary: &[Point2]) -> Option<Self> {
        if boundary.len() < 3 || !boundary.iter().copied().all(finite) {
            return None;
        }
        let origin = boundary[0];
        let signed_area = edges(boundary)
            .map(|(a, b)| side(origin, a, b))
            .sum::<f64>()
            * 0.5;
        if signed_area == 0. {
            return None;
        }
        // Local turns alone also accept stars. Every edge must support the whole polygon.
        for (i, (a, b)) in edges(boundary).enumerate() {
            if boundary[..i].contains(&a)
                || boundary
                    .iter()
                    .any(|&p| side(a, b, p) * signed_area.signum() < 0.)
            {
                return None;
            }
        }
        Some(Self {
            boundary: boundary.into(),
            signed_area,
        })
    }

    /// Borrows the vertices in input order. The last connects to the first.
    #[must_use]
    pub fn boundary(&self) -> &[Point2] {
        &self.boundary
    }

    /// Returns the positive area in squared coordinate units.
    #[must_use]
    pub fn area(&self) -> f64 {
        self.signed_area.abs()
    }

    /// Distinguishes strict interior, boundary and exterior. Non-finite points are outside.
    #[must_use]
    pub fn classify(&self, point: Point2) -> Containment {
        if !finite(point) {
            return Containment::Outside;
        }
        let mut result = Containment::Inside;
        for (a, b) in self.inward_edges() {
            let distance = side(a, b, point);
            if distance < 0. {
                return Containment::Outside;
            }
            if distance == 0. {
                result = Containment::Boundary;
            }
        }
        result
    }

    /// Includes edges and vertices. Non-finite points return `false`.
    #[must_use]
    pub fn contains(&self, point: Point2) -> bool {
        self.classify(point) != Containment::Outside
    }

    /// Splits along the infinite directed line from `start` to `end`.
    ///
    /// Returns the left and right regions in that order, preserving winding.
    /// Returns `None` for coincident or non-finite line points, misses, tangency,
    /// or a cut that cannot produce two valid rings after rounding.
    #[must_use]
    pub fn split(&self, start: Point2, end: Point2) -> Option<(Self, Self)> {
        if !finite(start) || !finite(end) || start == end {
            return None;
        }
        let mut left = Vec::new();
        let mut right = Vec::new();
        for (a, b) in edges(&self.boundary) {
            let da = side(start, end, a);
            let db = side(start, end, b);
            if da >= 0. {
                left.push(a);
            }
            if da <= 0. {
                right.push(a);
            }
            if (da < 0. && db > 0.) || (da > 0. && db < 0.) {
                let interpolate =
                    |x: f32, y: f32| ((da * f64::from(y) - db * f64::from(x)) / (da - db)) as f32;
                let crossing = Point2::new(interpolate(a.x, b.x), interpolate(a.y, b.y));
                left.push(crossing);
                right.push(crossing);
            }
        }
        Some((Self::new(&left)?, Self::new(&right)?))
    }

    /// Measures the common border in coordinate units for disjoint interiors.
    ///
    /// Returns zero for gaps, isolated contacts and overlapping interiors.
    #[must_use]
    pub fn shared_boundary_length(&self, other: &Self) -> f64 {
        let mut length = 0.;
        for (a, b) in self.inward_edges() {
            for (c, d) in other.inward_edges() {
                if side(a, b, c) != 0. || side(a, b, d) != 0. {
                    continue;
                }
                // With both interiors on the left, opposing edges separate convex regions.
                let dx = f64::from(b.x) - f64::from(a.x);
                let dy = f64::from(b.y) - f64::from(a.y);
                let axis = |p: Point2| if dx.abs() >= dy.abs() { p.x } else { p.y };
                let (u, v, s, t) = (axis(a), axis(b), axis(c), axis(d));
                if (u < v) == (s < t) {
                    continue;
                }
                let lo = u.min(v).max(s.min(t));
                let hi = u.max(v).min(s.max(t));
                if hi > lo {
                    length +=
                        (f64::from(hi) - f64::from(lo)) * dx.hypot(dy) / dx.abs().max(dy.abs());
                }
            }
        }
        length
    }

    /// Returns whether disjoint interiors share a positive length of boundary.
    #[must_use]
    pub fn is_adjacent(&self, other: &Self) -> bool {
        self.shared_boundary_length(other) > 0.
    }

    fn inward_edges(&self) -> impl Iterator<Item = (Point2, Point2)> {
        edges(&self.boundary).map(|(a, b)| {
            if self.signed_area > 0. {
                (a, b)
            } else {
                (b, a)
            }
        })
    }
}

fn finite(point: Point2) -> bool {
    point.x.is_finite() && point.y.is_finite()
}

fn edges(points: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

fn side(a: Point2, b: Point2, p: Point2) -> f64 {
    let dx = f64::from(b.x) - f64::from(a.x);
    let dy = f64::from(b.y) - f64::from(a.y);
    dx * (f64::from(p.y) - f64::from(a.y)) - dy * (f64::from(p.x) - f64::from(a.x))
}
