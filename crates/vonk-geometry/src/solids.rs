//! Closed radial shapes, swept segments and finite solids of revolution.
//!
//! Ordinary distance vanishes throughout a filled region. Use the signed
//! distance on shapes that support it when the depth of an interior point
//! matters.

use crate::bounds::{translated, upper};
use crate::paths::Widen;
use crate::paths::{Wide, hit};
use crate::traits::adapt;
use crate::{
    BoundingVolume, Centroid, LineSegment2, LineSegment3, Ray2, Ray3, SampleInterior,
    SampleSurface, SignedDistance, SupportMap, SurfaceArea, Volume,
};
use std::array::from_fn;
use std::f64::consts::PI;
use vonk_math::{Isometry2, Isometry3, Point2, Point3, UnitInterval, Vector2, Vector3};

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
impl Sphere {
    /// Maps a spherical direction sample and radius scale to a point of a nonzero sphere.
    fn sample(self, [u, v]: [UnitInterval; 2], scale: f64) -> Option<Point3> {
        if self.radius == 0. {
            return None;
        }
        let z = 1. - 2. * f64::from(u.get());
        let r = (1. - z * z).sqrt();
        let (x, y) = azimuth(v);
        translated(
            self.center.wide(),
            Wide([x * r, y * r, z]) * (f64::from(self.radius) * scale),
        )
        .map(Point3::from_array)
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
impl SampleSurface for Sphere {
    type Point = Point3;
    type Sample = [UnitInterval; 2];
    /// Samples a direction over the sphere surface at its full radius.
    fn sample_surface(&self, u: Self::Sample) -> Option<Point3> {
        self.sample(u, 1.)
    }
}
impl SampleInterior for Sphere {
    type Point = Point3;
    type Sample = [UnitInterval; 3];
    /// Uses a cube-root radius scale for uniform ball volume.
    fn sample_interior(&self, [u, v, r]: Self::Sample) -> Option<Point3> {
        self.sample([u, v], f64::from(r.get()).cbrt())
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
            /// Returns the center of symmetry regardless of the ellipsoid's axis lengths.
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
properties!(
    Sphere,
    Ellipsoid,
    Capsule3,
    Point3,
    vonk_math::UnitVector3,
    Aabb3,
    3
);

impl SurfaceArea for Sphere {
    /// Returns the area of the spherical boundary using the full radius.
    fn surface_area(&self) -> f32 {
        (4. * PI * f64::from(self.radius).powi(2)) as f32
    }
}
impl SurfaceArea for Capsule3 {
    /// Includes the cylindrical side and both hemispherical ends.
    fn surface_area(&self) -> f32 {
        let r = f64::from(self.radius);
        let h = (self.axis.end().wide() - self.axis.start().wide()).length();
        (2. * PI * r * (h + 2. * r)) as f32
    }
}
impl Volume for Capsule3 {
    /// Combines the cylindrical body volume with the volume of both caps.
    fn volume(&self) -> f32 {
        let r = f64::from(self.radius);
        let h = (self.axis.end().wide() - self.axis.start().wide()).length();
        (PI * r * r * (h + 4. * r / 3.)) as f32
    }
}
adapt!(copy Circle,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Circle),intersects());
adapt!(copy Sphere,point(Point3),contains(Point3),cast(Ray3),pose(Isometry3,Sphere),intersects(),volume());
adapt!(copy Ellipse,point(Point2),contains(Point2),cast(Ray2));
adapt!(copy Ellipsoid,point(Point3),contains(Point3),cast(Ray3),volume());
adapt!(copy Capsule2,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Capsule2));
adapt!(copy Capsule3,point(Point3),contains(Point3),cast(Ray3),pose(Isometry3,Capsule3));
adapt!(copy Cone,point(Point3),contains(Point3),cast(Ray3),pose(Isometry3,Cone),volume());
adapt!(copy Cylinder,point(Point3),contains(Point3),cast(Ray3),pose(Isometry3,Cylinder),volume());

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
/// Finds the first forward hit on a finite cylinder or cone, including the caps.
fn axial_hit<const N: usize>(
    a: Wide<N>,
    b: Wide<N>,
    radius: f64,
    taper: bool,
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
    let r = if taper {
        radius * (1. - (t + speed * enter).clamp(0., 1.))
    } else {
        radius
    };
    let dr = if taper { -radius * speed } else { 0. };
    let constant = p.dot(p) - r * r;
    if constant <= 0. {
        return hit(enter);
    }
    let linear = p.dot(v) - r * dr;
    let quadratic = v.dot(v) - dr * dr;
    if linear >= 0. && quadratic >= 0. {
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
    let radial = v * r - p * dr;
    let discriminant = radial.dot(radial) - miss2;
    if discriminant < 0. {
        return None;
    }
    let root = discriminant.sqrt();
    let delta = if linear < 0. {
        constant / (root - linear)
    } else {
        (-linear - root) / quadratic
    };
    if enter + delta > exit {
        return None;
    }
    hit(enter + delta)
}

/// Expresses an offset in units of the corresponding ellipsoid radii.
fn scaled<const N: usize>(p: Wide<N>, r: Wide<N>) -> Wide<N> {
    Wide(from_fn(|i| p.0[i] / r.0[i]))
}

/// Projects onto the closed axis-aligned ellipsoid in working precision.
fn ellipsoid_closest<const N: usize>(p: Wide<N>, c: Wide<N>, r: Wide<N>) -> Wide<N> {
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
            /// Returns the nearest point of the filled ellipsoid, preserving interior positions.
            fn closest(self, p: $p) -> Wide<$n> {
                ellipsoid_closest(p.wide(), self.center.wide(), self.radii.wide())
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
                    axial_hit(a, b, r, false, o, d),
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
radial_shapes!(
    Sphere,
    Ellipsoid,
    Capsule3,
    Point3,
    Vector3,
    Ray3,
    LineSegment3,
    Isometry3,
    3
);

impl Circle {
    /// Area of the enclosed disk.
    pub fn area(self) -> f32 {
        (PI * f64::from(self.radius).powi(2)) as f32
    }
}
impl Sphere {
    /// Volume of the enclosed ball.
    pub fn volume(self) -> f32 {
        (4. * PI * f64::from(self.radius).powi(3) / 3.) as f32
    }
}
impl Ellipse {
    /// Area enclosed by the ellipse.
    pub fn area(self) -> f32 {
        (PI * f64::from(self.radii.x) * f64::from(self.radii.y)) as f32
    }
}
impl Ellipsoid {
    /// Volume enclosed by the ellipsoid.
    pub fn volume(self) -> f32 {
        (4. * PI * self.radii.wide().0.iter().product::<f64>() / 3.) as f32
    }
}

// In an axial cross-section the side is a segment, even for a cone.
/// Projects onto the closed cylinder or cone in its axial cross-section.
fn axial_closest(axis: LineSegment3, radius: f64, taper: bool, p: Point3) -> Wide<3> {
    let base = axis.start().wide();
    let d = axis.end().wide() - base;
    let v = p.wide() - base;
    let t = d.dot(v) / d.dot(d);
    let radial = v - d * t;
    let rho = radial.length();
    let limit = if taper { radius * (1. - t) } else { radius };
    if (0.0..=1.0).contains(&t) && rho <= limit {
        return p.wide();
    }
    if t <= 0. {
        return base + radial * if rho > radius { radius / rho } else { 1. };
    }
    if !taper {
        return base + d * t.min(1.) + radial * if rho > radius { radius / rho } else { 1. };
    }
    let h = d.length();
    let [r, z] = Wide([rho, t * h])
        .segment(Wide([radius, 0.]), Wide([0., h]))
        .0;
    if rho == 0. || z == h {
        return axis.end().wide();
    }
    base + d * (z / h) + radial * (r / rho)
}

macro_rules! axial {
    ($name:ident,$taper:literal,$description:literal) => {
        impl Centroid for $name {
            type Point = Point3;
            /// Returns the axial solid's center of mass along its base-to-end segment.
            fn centroid(&self) -> Point3 {
                let a = self.axis.start().wide();
                let b = self.axis.end().wide();
                Point3::from_array(
                    if $taper {
                        a * 0.75 + b * 0.25
                    } else {
                        (a + b) * 0.5
                    }
                    .narrow(),
                )
            }
        }
        impl SurfaceArea for $name {
            /// Includes the lateral surface and applicable end caps of the finite solid.
            fn surface_area(&self) -> f32 {
                let h = (self.axis.end().wide() - self.axis.start().wide()).length();
                let r = f64::from(self.radius);
                (PI * r * if $taper { r + r.hypot(h) } else { 2. * (r + h) }) as f32
            }
        }
        impl SupportMap for $name {
            type Point = Point3;
            type Direction = vonk_math::UnitVector3;
            /// Selects an axial extremum and radial offset maximizing projection in the query direction.
            fn support_point(&self, d: Self::Direction) -> Option<Point3> {
                let v = d.into_inner().wide();
                let a = self.axis.start().wide();
                let b = self.axis.end().wide();
                let axis = b - a;
                let radial = axis.cross(v).cross(axis);
                let r = f64::from(self.radius);
                let offset = if radial.length() == 0. {
                    Wide([0.; 3])
                } else {
                    radial * (r / radial.length())
                };
                if $taper && axis.dot(v) > offset.dot(v) {
                    return Some(self.axis.end());
                }
                let base = if !$taper && axis.dot(v) > 0. { b } else { a };
                translated(base, offset).map(Point3::from_array)
            }
        }
        impl BoundingVolume for $name {
            type Bounds = crate::Aabb3;
            /// Encloses radial extrema on each world axis, accounting for taper when present.
            fn bounding_volume(&self) -> Option<Self::Bounds> {
                let a = self.axis.start().wide();
                let b = self.axis.end().wide();
                let axis = b - a;
                let radius = Wide(from_fn(|i| {
                    let mut perp = axis;
                    perp.0[i] = 0.;
                    f64::from(self.radius) * (perp.length() / axis.length())
                }));
                let (mut lo, mut hi) = extent(a, if $taper { a } else { b }, radius);
                if $taper {
                    let tip = self.axis.end().to_array();
                    lo = from_fn(|i| lo[i].min(tip[i]));
                    hi = from_fn(|i| hi[i].max(tip[i]));
                }
                crate::Aabb3::try_new(Point3::from_array(lo), Point3::from_array(hi))
            }
        }
        #[doc=$description]
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $name {
            axis: LineSegment3,
            radius: f32,
        }
        impl $name {
            /// Requires distinct axis endpoints and a finite positive base radius.
            pub fn try_new(axis: LineSegment3, radius: f32) -> Option<Self> {
                (axis.start() != axis.end() && radius > 0. && radius.is_finite())
                    .then_some(Self { axis, radius })
            }
            /// Oriented segment from the base center to the top center or cone apex.
            pub const fn axis(self) -> LineSegment3 {
                self.axis
            }
            /// Radius at the base.
            pub const fn radius(self) -> f32 {
                self.radius
            }
            /// Volume enclosed by the side and caps.
            pub fn volume(self) -> f32 {
                let height = (self.axis.end().wide() - self.axis.start().wide()).length();
                (PI * f64::from(self.radius).powi(2) * height / if $taper { 3. } else { 1. }) as f32
            }
            /// Projects onto the filled axial solid, including its end caps.
            fn closest(self, p: Point3) -> Wide<3> {
                axial_closest(self.axis, f64::from(self.radius), $taper, p)
            }
            /// Tests the closed solid, including the base.
            pub fn contains(self, p: Point3) -> bool {
                p.to_vector().is_finite() && self.closest(p) == p.wide()
            }
            /// Nearest point in the capped solid.
            pub fn closest_point(self, p: Point3) -> Point3 {
                Point3::from_array(self.closest(p).narrow())
            }
            /// Distance to the closed solid, zero inside.
            pub fn distance(self, p: Point3) -> f32 {
                (p.wide() - self.closest(p)).length() as f32
            }
            /// First forward hit distance, including the base and top.
            pub fn ray_intersection(self, ray: Ray3) -> Option<f32> {
                axial_hit(
                    self.axis.start().wide(),
                    self.axis.end().wide(),
                    f64::from(self.radius),
                    $taper,
                    ray.origin().wide(),
                    ray.direction().wide(),
                )
            }
            /// Moves the axis rigidly, rejecting collapse and overflow.
            pub fn transformed(self, pose: Isometry3) -> Option<Self> {
                Self::try_new(self.axis.transformed(pose)?, self.radius)
            }
        }
    };
}
axial!(
    Cylinder,
    false,
    "A finite right circular cylinder with two flat caps."
);
axial!(
    Cone,
    true,
    "A finite right circular cone with its apex at the axis end."
);
