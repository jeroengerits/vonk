//! Shared failure modes and geometric predicates.
//!
//! Orientation and circle tests decide which edges belong to a subdivision.
//! Near a tie, the sign of a determinant matters even when its magnitude would
//! disappear on conversion to a scene coordinate.

use crate::paths::Wide;
use crate::paths::Widen;
use vonk_math::Point2;

/// A checked geometry operation could not construct its result.
///
/// Distinct, finite points can still be collinear.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{ConvexPolygon, GeometryError};
/// use vonk_math::{Point2, Vector2};
///
/// let o = Point2::ORIGIN;
/// let line = [o, o + Vector2::X, o + 2. * Vector2::X];
/// assert!(matches!(
///     ConvexPolygon::try_from_points(&line),
///     Err(GeometryError::InsufficientDimension)
/// ));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeometryError {
    /// Nonfinite input, invalid parameter, or mismatched lattice dimensions.
    InvalidInput,
    /// The distinct sites do not span the required dimension.
    InsufficientDimension,
    /// A count or grid coordinate exceeds its supported range.
    SizeOverflow,
    /// Narrowing a result would overflow or collapse a geometric feature.
    Unrepresentable,
    /// A required boundary, triangulation or adjacency invariant failed.
    InconsistentTopology,
}

impl std::fmt::Display for GeometryError {
    /// Describes the failed input, dimension, capacity, representation or topology constraint.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "invalid geometry input",
            Self::InsufficientDimension => "points do not span the required dimension",
            Self::SizeOverflow => "geometry size exceeds the supported range",
            Self::Unrepresentable => "result cannot be represented without geometric loss",
            Self::InconsistentTopology => "inconsistent geometry topology",
        })
    }
}
impl std::error::Error for GeometryError {}

/// Nonoverlapping components in increasing magnitude. Each addition keeps
/// the low bits lost to rounding (Knuth's `TwoSum`). Fused multiply-add
/// recovers each product residual before accumulation.
#[derive(Default)]
struct Expansion(Vec<f64>);

impl Expansion {
    /// Accumulates one signed term while retaining the residual lost to rounding.
    fn add(&mut self, mut x: f64) {
        let mut used = 0;
        for i in 0..self.0.len() {
            let y = self.0[i];
            let sum = x + y;
            let b = sum - x;
            let low = (x - (sum - b)) + (y - b);
            if low != 0. {
                self.0[used] = low;
                used += 1;
            }
            x = sum;
        }
        self.0.truncate(used);
        if x != 0. {
            self.0.push(x);
        }
    }

    /// Represents a coordinate difference without dropping its low-order part.
    fn diff(a: f64, b: f64) -> Self {
        let mut e = Self::default();
        e.add(a);
        e.add(-b);
        e
    }

    /// Accumulates the signed product of two expansions, including multiplication residuals.
    fn product(&mut self, a: &Self, b: &Self, sign: f64) {
        for &x in &a.0 {
            for &y in &b.0 {
                let high = x * y;
                self.add(sign * x.mul_add(y, -high));
                self.add(sign * high);
            }
        }
    }

    /// Rounds the accumulated expansion to one determinant estimate.
    fn value(&self) -> f64 {
        self.0.iter().sum()
    }
}

/// Evaluates the scalar triple product from expanded coordinate differences.
fn exact_triple(rows: &[[Expansion; 3]; 3]) -> f64 {
    let [a, b, c] = rows;
    let mut total = Expansion::default();
    for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
        let mut minor = Expansion::default();
        minor.product(&b[j], &c[k], 1.);
        minor.product(&b[k], &c[j], -1.);
        total.product(&a[i], &minor, 1.);
    }
    total.value()
}

// The unsigned six-term sum bounds cancellation in the determinant.
// The margin covers coordinate differences, optional quadratic lifts,
// products and the final additions. The input f32 exponent range keeps
// all terms of these degree-four predicates within normal f64 range.
/// Returns a determinant only when its sign clears the floating-point error bound.
fn filtered_triple([a, b, c]: [Wide<3>; 3]) -> Option<f64> {
    let [x, y, z] = a.0;
    let [u, v, w] = b.0;
    let det = Wide([y * w - z * v, z * u - x * w, x * v - y * u]).dot(c);
    let absolute = |v: Wide<3>| Wide(v.0.map(f64::abs));
    let bound = absolute(a).dot(Wide(std::array::from_fn(|i| {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        (b.0[j] * c.0[k]).abs() + (b.0[k] * c.0[j]).abs()
    })));
    (det.abs() > 32. * f64::EPSILON * bound || bound == 0.).then_some(det)
}

/// Positive when `d` is inside the circumcircle of counterclockwise `abc`.
pub(crate) fn incircle(a: Point2, b: Point2, c: Point2, d: Point2) -> f64 {
    let rows = [a, b, c].map(Point2::wide);
    let origin = d.wide();
    let lifted = rows.map(|p| {
        let diff = p - origin;
        Wide([diff.0[0], diff.0[1], diff.dot(diff)])
    });
    if let Some(det) = filtered_triple(lifted) {
        return det;
    }
    exact_triple(&rows.map(|p| {
        let [x, y] = [0, 1].map(|i| Expansion::diff(p.0[i], origin.0[i]));
        let mut lift = Expansion::default();
        lift.product(&x, &x, 1.);
        lift.product(&y, &y, 1.);
        [x, y, lift]
    }))
}

/// Compares two products without losing the low bits of either difference.
pub(crate) fn cross_difference(a: f64, b: f64, x: f64, c: f64, d: f64, y: f64) -> f64 {
    let p = (a - b) * x;
    let q = (c - d) * y;
    if (p - q).abs() > 8. * f64::EPSILON * (p.abs() + q.abs()) {
        return p - q;
    }
    let mut result = Expansion::default();
    result.product(&Expansion::diff(a, b), &Expansion(vec![x]), 1.);
    result.product(&Expansion::diff(c, d), &Expansion(vec![y]), -1.);
    result.value()
}

/// Tests planar winding without losing the sign of a nearly cancelling determinant.
pub(crate) fn orient_wide(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    let p = (b[0] - a[0]) * (c[1] - a[1]);
    let q = (b[1] - a[1]) * (c[0] - a[0]);
    if (p - q).abs() > 8. * f64::EPSILON * (p.abs() + q.abs()) || !(p - q).is_finite() {
        return p - q;
    }
    let mut result = Expansion::default();
    for (i, j, sign) in [(0, 1, 1.), (1, 0, -1.)] {
        result.product(
            &Expansion::diff(b[i], a[i]),
            &Expansion::diff(c[j], a[j]),
            sign,
        );
    }
    result.value()
}
