//! Closed radial shapes and swept segments.
//!
//! Ordinary distance vanishes throughout a filled region. Use the signed
//! distance on shapes that support it when the depth of an interior point
//! matters.

use crate::bounds::{translated, upper};
use crate::paths::Widen;
use crate::paths::{Wide, hit};
use crate::traits::adapt;
use crate::{
    BoundingVolume, Centroid, LineSegment2, Ray2, SampleInterior, SampleSurface, SignedDistance,
    SupportMap,
};
use std::array::from_fn;
use std::f64::consts::PI;
use vonk_math::{Isometry2, Point2, UnitInterval, Vector2};

/// Maps a fraction of a turn to a direction with exact cardinal endpoints.
fn azimuth(u: UnitInterval) -> (f64, f64) {
    let turns = f64::from(u.get());
    match turns {
        0. | 1. => (1., 0.),
        0.25 => (0., 1.),
        0.5 => (-1., 0.),
        0.75 => (0., -1.),
        _ => {
            let (s, c) = (2. * PI * turns).sin_cos();
            (c, s)
        }
    }
}
impl Circle {
    /// Maps an angular sample and radius scale to a representable point of a nonzero circle.
    fn sample(self, u: UnitInterval, scale: f64) -> Option<Point2> {
        if self.radius == 0. {
            return None;
        }
        let (x, y) = azimuth(u);
        translated(
            self.center.wide(),
            Wide([x, y]) * (f64::from(self.radius) * scale),
        )
        .map(Point2::from_array)
    }
}
impl SampleSurface for Circle {
    type Point = Point2;
    type Sample = UnitInterval;
    /// Samples the circle perimeter by a fraction of a turn.
    fn sample_surface(&self, u: UnitInterval) -> Option<Point2> {
        self.sample(u, 1.)
    }
}
impl SampleInterior for Circle {
    type Point = Point2;
    type Sample = [UnitInterval; 2];
    /// Uses a square-root radius scale for uniform disk area.
    fn sample_interior(&self, [u, r]: Self::Sample) -> Option<Point2> {
        self.sample(u, f64::from(r.get()).sqrt())
    }
}

/// Bounds the two endpoints expanded by per-axis radii, rounding outward.
fn extent<const N: usize>(a: Wide<N>, b: Wide<N>, r: Wide<N>) -> ([f32; N], [f32; N]) {
    (
        from_fn(|i| -upper(-a.0[i].min(b.0[i]), r.0[i])),
        from_fn(|i| upper(a.0[i].max(b.0[i]), r.0[i])),
    )
}
macro_rules! properties {
    ($ball:ty,$ell:ty,$cap:ty,$p:ident,$d:ty,$b:ident,$n:literal) => {
        impl Centroid for $ball {
            type Point = $p;
            /// Returns the center of symmetry of the filled ball.
            fn centroid(&self) -> $p {
                self.center
            }
        }
        impl Centroid for $ell {
            type Point = $p;
            /// Returns the center of symmetry regardless of the ellipse's axis lengths.
            fn centroid(&self) -> $p {
                self.center
            }
        }
        impl Centroid for $cap {
            type Point = $p;
            /// Returns the midpoint between the capsule's two cap centers.
            fn centroid(&self) -> $p {
                self.axis.centroid()
            }
        }
        impl SignedDistance for $ball {
            type Point = $p;
            /// Returns radial distance from the center minus the radius.
            fn signed_distance(&self, p: $p) -> f32 {
                radial_gap(p.wide() - self.center.wide(), f64::from(self.radius)) as f32
            }
        }
        impl SignedDistance for $cap {
            type Point = $p;
            /// Returns distance to the finite center segment minus the cap radius.
            fn signed_distance(&self, p: $p) -> f32 {
                ((p.wide() - self.center_at(p)).length() - f64::from(self.radius)) as f32
            }
        }
        impl SupportMap for $ball {
            type Point = $p;
            type Direction = $d;
            /// Places the witness one radius along the supplied unit direction.
            fn support_point(&self, d: $d) -> Option<$p> {
                let v = d.into_inner().wide();
                translated(
                    self.center.wide(),
                    v * (f64::from(self.radius) / v.length()),
                )
                .map($p::from_array)
            }
        }
        impl SupportMap for $cap {
            type Point = $p;
            type Direction = $d;
            /// Adds a radial offset to a supporting endpoint of the capsule axis.
            fn support_point(&self, d: $d) -> Option<$p> {
                <$ball>::try_new(self.axis.support_point(d)?, self.radius)?.support_point(d)
            }
        }
        impl SupportMap for $ell {
            type Point = $p;
            type Direction = $d;
            /// Accounts for unequal radii when maximizing the directional projection.
            fn support_point(&self, d: $d) -> Option<$p> {
                let v = d.into_inner().wide();
                let r = self.radii.wide();
                let scaled: Wide<$n> = Wide(from_fn(|i| r.0[i] * v.0[i]));
                let length = scaled.length();
                translated(
                    self.center.wide(),
                    Wide(from_fn(|i| scaled.0[i] / length * r.0[i])),
                )
                .map($p::from_array)
            }
        }
        impl BoundingVolume for $ball {
            type Bounds = crate::$b;
            /// Encloses the ball with outward-rounded coordinate extrema.
            fn bounding_volume(&self) -> Option<Self::Bounds> {
                let (lo, hi) = extent(
                    self.center.wide(),
                    self.center.wide(),
                    Wide([f64::from(self.radius); $n]),
                );
                crate::$b::try_new($p::from_array(lo), $p::from_array(hi))
            }
        }
        impl BoundingVolume for $ell {
            type Bounds = crate::$b;
            /// Encloses each axis using the radius associated with that coordinate.
            fn bounding_volume(&self) -> Option<Self::Bounds> {
                let (lo, hi) = extent(self.center.wide(), self.center.wide(), self.radii.wide());
                crate::$b::try_new($p::from_array(lo), $p::from_array(hi))
            }
        }
        impl BoundingVolume for $cap {
            type Bounds = crate::$b;
            /// Encloses both end caps of the capsule with outward-rounded limits.
            fn bounding_volume(&self) -> Option<Self::Bounds> {
                let (lo, hi) = extent(
                    self.axis.start().wide(),
                    self.axis.end().wide(),
                    Wide([f64::from(self.radius); $n]),
                );
                crate::$b::try_new($p::from_array(lo), $p::from_array(hi))
            }
        }
    };
}
properties!(
    Circle,
    Ellipse,
    Capsule2,
    Point2,
    vonk_math::UnitVector2,
    Aabb2,
    2
);
adapt!(copy Circle,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Circle),intersects());
adapt!(copy Ellipse,point(Point2),contains(Point2),cast(Ray2));
adapt!(copy Capsule2,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Capsule2));

/// Projects onto the closed ball, leaving an interior point unchanged.
fn radial<const N: usize>(p: Wide<N>, center: Wide<N>, radius: f64) -> Wide<N> {
    let d = p - center;
    let len = d.length();
    if len <= radius {
        p
    } else {
        center + d * (radius / len)
    }
}

fn ball_power<const N: usize>(offset: Wide<N>, radius: f64) -> f64 {
    let mut terms = offset.0.map(|x| x * x);
    for i in 1..N {
        if terms[i] > terms[0] {
            terms.swap(0, i);
        }
    }
    terms.into_iter().fold(-radius * radius, |sum, x| sum + x)
}

fn radial_gap<const N: usize>(offset: Wide<N>, radius: f64) -> f64 {
    let length = offset.length();
    if length == radius && radius > 0. {
        ball_power(offset, radius) / (length + radius)
    } else {
        length - radius
    }
}

/// Returns the first representable forward ray hit on the closed ball.
fn ball_hit<const N: usize>(offset: Wide<N>, direction: Wide<N>, radius: f64) -> Option<f32> {
    hit(ball_entry(offset, direction, radius)?)
}
/// Returns the first nonnegative ball-entry parameter, including zero for an interior origin.
fn ball_entry<const N: usize>(offset: Wide<N>, direction: Wide<N>, radius: f64) -> Option<f64> {
    let separation = ball_power(offset, radius);
    if separation <= 0. {
        return Some(0.);
    }
    let approach = -offset.dot(direction);
    if approach <= 0. {
        return None;
    }
    // Squared perpendicular miss times speed squared. Keeping this scaled
    // avoids a rounded projection moving a tangent off the trajectory.
    let mut miss = 0.;
    for i in 0..N {
        for j in 0..i {
            miss += (offset.0[i] * direction.0[j] - offset.0[j] * direction.0[i]).powi(2);
        }
    }
    let discriminant = radius * radius * direction.dot(direction) - miss;
    if discriminant < 0. {
        return None;
    }
    // Rationalize the near root to avoid subtracting separately rounded times.
    Some(separation / (approach + discriminant.sqrt()))
}

// Clip to the axial span first. Within it, the squared radial distance
// minus the squared local radius is quadratic in the ray distance.
/// Finds the first forward hit on the rectangular portion of a capsule.
fn axial_hit<const N: usize>(
    a: Wide<N>,
    b: Wide<N>,
    radius: f64,
    origin: Wide<N>,
    direction: Wide<N>,
) -> Option<f32> {
    let axis = b - a;
    let length2 = axis.dot(axis);
    if length2 == 0. {
        return ball_hit(origin - a, direction, radius);
    }
    let t = (origin - a).dot(axis) / length2;
    let speed = direction.dot(axis) / length2;
    let (enter, exit) = if speed == 0. {
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        (0., f64::INFINITY)
    } else {
        let lo = -t / speed;
        let hi = (1. - t) / speed;
        (lo.min(hi).max(0.), lo.max(hi))
    };
    if enter > exit {
        return None;
    }
    let v = direction - axis * speed;
    let p = (origin - a) - axis * t + v * enter;
    let constant = p.dot(p) - radius * radius;
    if constant <= 0. {
        return hit(enter);
    }
    let linear = p.dot(v);
    if linear >= 0. {
        return None;
    }
    // The usual discriminant loses the radius when the ray starts far away.
    // Lagrange's identity separates the squared transverse miss from the radius term.
    let mut miss2 = 0.;
    for i in 0..N {
        for j in 0..i {
            miss2 += (p.0[i] * v.0[j] - p.0[j] * v.0[i]).powi(2);
        }
    }
    let radial = v * radius;
    let discriminant = radial.dot(radial) - miss2;
    if discriminant < 0. {
        return None;
    }
    let delta = constant / (discriminant.sqrt() - linear);
    if enter + delta > exit {
        return None;
    }
    hit(enter + delta)
}

/// Expresses an offset in units of the corresponding ellipse radii.
fn scaled<const N: usize>(p: Wide<N>, r: Wide<N>) -> Wide<N> {
    Wide(from_fn(|i| p.0[i] / r.0[i]))
}

/// Projects onto the closed axis-aligned ellipse in working precision.
fn ellipse_closest<const N: usize>(p: Wide<N>, c: Wide<N>, r: Wide<N>) -> Wide<N> {
    let v = p - c;
    if scaled(v, r).length() <= 1. {
        return p;
    }
    // The Lagrange multiplier for an exterior point has a unique positive
    // root. Its upper bound is |r * v| since every denominator exceeds lambda.
    let rv = Wide::<N>(from_fn(|i| r.0[i] * v.0[i]));
    let surface = |lambda: f64| Wide::<N>(from_fn(|i| rv.0[i] / (r.0[i] * r.0[i] + lambda)));
    let mut lo = 0.;
    let mut hi = rv.length();
    while hi - lo > hi * f64::EPSILON {
        let mid = (lo + hi) * 0.5;
        if surface(mid).length() > 1. {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let u = surface(hi);
    c + Wide(from_fn(|i| r.0[i] * u.0[i]))
}

macro_rules! radial_shapes {
    ($ball:ident,$ell:ident,$capsule:ident,$p:ident,$v:ident,$ray:ident,$seg:ident,$pose:ident,$n:literal) => {
        adapt!(copy $ball, sweep($v));
        impl $ball {
            /// Returns first contact in `[0, 1]` for a full displacement, or `None` for misses or invalid motion.
            #[must_use]
            pub fn shape_cast_f64(&self, b: &Self, d: [f64; $n]) -> Option<f64> {
                crate::traits::cast_entry(d, |motion| {
                    let offset = self.center.wide() - b.center.wide();
                    let radius = f64::from(self.radius) + f64::from(b.radius);
                    // Keep the squared products in ball_entry within f64 range.
                    let speed = motion.into_iter().map(f64::abs).fold(0., f64::max);
                    if speed > f64::from(f32::MAX) {
                        let direction = Wide(motion.map(|x| x / speed));
                        Some(ball_entry(offset, direction, radius)? / speed)
                    } else {
                        ball_entry(offset, Wide(motion), radius)
                    }
                })
            }
        }
        impl crate::Contains<Self> for $ball {
            /// Tests full containment using center separation and both radii.
            fn contains_target(&self, b: &Self) -> bool {
                radial_gap(self.center.wide() - b.center.wide(),
                    f64::from(self.radius) - f64::from(b.radius)) <= 0.
            }
        }
        impl crate::Distance<Self> for $ball {
            /// Returns the gap between closed balls, clamping overlap to zero.
            fn distance_to(&self, b: &Self) -> f32 {
                radial_gap(self.center.wide() - b.center.wide(),
                    f64::from(self.radius) + f64::from(b.radius))
                .max(0.) as f32
            }
        }
        /// A closed ball with a nonnegative radius, including the point case.
        ///
        /// Interior points have zero distance and negative [`crate::SignedDistance`].
        /// A zero radius still allows contact queries. Sampling requires a
        /// positive radius. Use [`crate::ShapeCast`] for a moving ball.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $ball {
            center: $p,
            radius: f32,
        }
        impl $ball {
            /// Requires a finite center and finite nonnegative radius.
            pub fn try_new(center: $p, radius: f32) -> Option<Self> {
                (center.to_vector().is_finite() && radius.is_finite() && radius >= 0.)
                    .then_some(Self { center, radius })
            }
            /// Position of the center.
            pub const fn center(self) -> $p {
                self.center
            }
            /// Distance from center to boundary.
            pub const fn radius(self) -> f32 {
                self.radius
            }
            /// Includes the boundary.
            pub fn contains(self, p: $p) -> bool {
                ball_power(p.wide() - self.center.wide(), f64::from(self.radius)) <= 0.
            }
            /// Tests overlap including external tangency.
            pub fn intersects(self, other: Self) -> bool {
                ball_power(self.center.wide() - other.center.wide(),
                    f64::from(self.radius) + f64::from(other.radius)) <= 0.
            }
            /// Projects exterior points radially and leaves points inside the ball unchanged.
            pub fn closest_point(self, p: $p) -> $p {
                $p::from_array(
                    radial(p.wide(), self.center.wide(), f64::from(self.radius)).narrow(),
                )
            }
            /// Distance to the closed ball, zero inside.
            pub fn distance(self, p: $p) -> f32 {
                self.signed_distance(p).max(0.)
            }
            /// Returns the first forward contact distance, including tangencies.
            ///
            /// A ray starting inside the ball or on its surface returns `Some(0.0)`.
            /// A miss or a distance outside the finite `f32` range returns `None`.
            pub fn ray_intersection(self, ray: $ray) -> Option<f32> {
                ball_hit(
                    ray.origin().wide() - self.center.wide(),
                    ray.direction().wide(),
                    f64::from(self.radius),
                )
            }
            /// Moves the center while preserving radius; rejects overflow.
            pub fn transformed(self, pose: $pose) -> Option<Self> {
                Self::try_new(pose * self.center, self.radius)
            }
        }

        /// A closed axis-aligned shape with independent positive semiaxes.
        ///
        /// The closest point minimizes Euclidean distance in world space.
        /// With unequal semiaxes it can lie off the line through the center
        /// and the query point.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $ell {
            center: $p,
            radii: $v,
        }
        impl $ell {
            /// Requires a finite center and strictly positive finite radii.
            pub fn try_new(center: $p, radii: $v) -> Option<Self> {
                (center.to_vector().is_finite()
                    && radii.is_finite()
                    && radii.to_array().iter().all(|&x| x > 0.))
                .then_some(Self { center, radii })
            }
            /// Position of the center.
            pub const fn center(self) -> $p {
                self.center
            }
            /// Semiaxis lengths in coordinate order.
            pub const fn radii(self) -> $v {
                self.radii
            }
            /// Tests the unit ball after scaling each coordinate by its inverse radius.
            pub fn contains(self, p: $p) -> bool {
                scaled(p.wide() - self.center.wide(), self.radii.wide()).length() <= 1.
            }
            /// Returns the nearest point of the filled ellipse, preserving interior positions.
            fn closest(self, p: $p) -> Wide<$n> {
                ellipse_closest(p.wide(), self.center.wide(), self.radii.wide())
            }
            /// Euclidean nearest point, including the interior.
            pub fn closest_point(self, p: $p) -> $p {
                $p::from_array(self.closest(p).narrow())
            }
            /// Shortest distance in world units.
            pub fn distance(self, p: $p) -> f32 {
                (p.wide() - self.closest(p)).length() as f32
            }
            /// First forward hit distance in world units.
            pub fn ray_intersection(self, ray: $ray) -> Option<f32> {
                let r = self.radii.wide();
                ball_hit(
                    scaled(ray.origin().wide() - self.center.wide(), r),
                    scaled(ray.direction().wide(), r),
                    1.,
                )
            }
        }

        /// A closed segment swept by a ball of constant radius.
        ///
        /// A point axis gives a ball. A zero radius leaves just the axis
        /// segment, including both endpoints.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $capsule {
            axis: $seg,
            radius: f32,
        }
        impl $capsule {
            /// Accepts a point axis and any nonnegative finite radius.
            pub fn try_new(axis: $seg, radius: f32) -> Option<Self> {
                (radius.is_finite() && radius >= 0.).then_some(Self { axis, radius })
            }
            /// Segment joining the centers of the round ends.
            pub const fn axis(self) -> $seg {
                self.axis
            }
            /// Radius of the swept ball.
            pub const fn radius(self) -> f32 {
                self.radius
            }
            /// Selects the nearest center on the capsule's finite axis segment.
            fn center_at(self, p: $p) -> Wide<$n> {
                p.wide()
                    .segment(self.axis.start().wide(), self.axis.end().wide())
            }
            /// Includes both round ends and the boundary.
            pub fn contains(self, p: $p) -> bool {
                (p.wide() - self.center_at(p)).length() <= f64::from(self.radius)
            }
            /// Nearest point on or inside the capsule.
            pub fn closest_point(self, p: $p) -> $p {
                $p::from_array(radial(p.wide(), self.center_at(p), f64::from(self.radius)).narrow())
            }
            /// Distance to the swept region, zero inside.
            pub fn distance(self, p: $p) -> f32 {
                ((p.wide() - self.center_at(p)).length() - f64::from(self.radius)).max(0.) as f32
            }
            /// First forward hit on the swept region, including its round ends.
            pub fn ray_intersection(self, ray: $ray) -> Option<f32> {
                let a = self.axis.start().wide();
                let b = self.axis.end().wide();
                let r = f64::from(self.radius);
                let o = ray.origin().wide();
                let d = ray.direction().wide();
                [
                    axial_hit(a, b, r, o, d),
                    ball_hit(o - a, d, r),
                    ball_hit(o - b, d, r),
                ]
                .into_iter()
                .flatten()
                .min_by(f32::total_cmp)
            }
            /// Moves both round ends rigidly, rejecting overflow.
            pub fn transformed(self, pose: $pose) -> Option<Self> {
                Self::try_new(self.axis.transformed(pose)?, self.radius)
            }
        }
    };
}
radial_shapes!(
    Circle,
    Ellipse,
    Capsule2,
    Point2,
    Vector2,
    Ray2,
    LineSegment2,
    Isometry2,
    2
);

impl Circle {
    /// Area of the enclosed disk.
    pub fn area(self) -> f32 {
        (PI * f64::from(self.radius).powi(2)) as f32
    }
}
impl Ellipse {
    /// Area enclosed by the ellipse.
    pub fn area(self) -> f32 {
        (PI * f64::from(self.radii.x) * f64::from(self.radii.y)) as f32
    }
}
