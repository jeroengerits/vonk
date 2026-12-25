//! Directed paths, finite segments and oriented planes.
//!
//! A normalized line or ray uses world distance as its parameter. A segment
//! uses a fraction of its length. Use the typed intersection results when
//! coincident paths or overlapping segments need separate handling.

use crate::traits::adapt;
use crate::{Intersection, Intersects};
use std::array::from_fn;
use std::ops::{Add, Mul, Sub};
use vonk_math::{Isometry2, Isometry3, Point2, Point3, UnitVector2, UnitVector3, Vector2, Vector3};

/// Promotes coordinates before subtraction so distant endpoints retain their separation.
pub(crate) trait Widen<const N: usize> {
    /// Promotes coordinates before subtraction or projection can round in single precision.
    fn wide(self) -> Wide<N>;
}

/// Selects original vertex indices for an endpoint-preserving polyline approximation.
///
/// # Errors
///
/// Rejects nonfinite coordinates and negative or nonfinite tolerance.
fn simplify<P: Copy, const N: usize>(
    points: &[P],
    tolerance: f32,
    wide: fn(P) -> Wide<N>,
) -> Result<Vec<usize>, crate::GeometryError> {
    if !tolerance.is_finite()
        || tolerance < 0.
        || points
            .iter()
            .any(|&p| !wide(p).0.into_iter().all(f64::is_finite))
    {
        return Err(crate::GeometryError::InvalidInput);
    }
    if points.len() < 3 {
        return Ok((0..points.len()).collect());
    }
    let threshold = f64::from(tolerance).powi(2);
    let mut stack = vec![(0, points.len() - 1)];
    let mut indices = vec![0];
    while let Some((lo, hi)) = stack.pop() {
        let (a, b) = (wide(points[lo]), wide(points[hi]));
        let mut worst = threshold;
        let mut split = None;
        for (i, &sample) in points[lo + 1..hi].iter().enumerate() {
            let p = wide(sample);
            let error = p.segment_distance_squared(a, b);
            if error > worst {
                worst = error;
                split = Some(lo + 1 + i);
            }
        }
        if let Some(mid) = split {
            stack.push((mid, hi));
            stack.push((lo, mid));
        } else {
            indices.push(hi);
        }
    }
    Ok(indices)
}

macro_rules! simplify_polyline {
    ($name:ident,$point:ident) => {
        /// Returns ordered Ramer–Douglas–Peucker indices for an open polyline.
        ///
        /// Retains both endpoints even when coincident. Splits at the earliest
        /// farthest sample if its distance to the finite segment exceeds the
        /// tolerance in world units. Worst case O(n²) time and O(n) storage.
        ///
        /// # Errors
        /// Returns [`crate::GeometryError::InvalidInput`] for nonfinite
        /// coordinates or tolerance, or a negative tolerance.
        pub fn $name(
            points: &[$point],
            tolerance: vonk_math::Scalar,
        ) -> Result<Vec<usize>, crate::GeometryError> {
            simplify(points, tolerance, $point::wide)
        }
    };
}
simplify_polyline!(simplify_polyline2, Point2);
simplify_polyline!(simplify_polyline3, Point3);

/// Shared geometry of two infinite planar lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineIntersection {
    /// Unique crossing.
    Point(Point2),
    /// Coincident lines, oriented as the receiver.
    Line(Line2),
}
/// Shared geometry of two closed planar segments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SegmentIntersection {
    /// Crossing, endpoint contact or a collapsed segment.
    Point(Point2),
    /// Positive-length overlap, with either endpoint order.
    Segment(LineSegment2),
}
/// Shared geometry of a forward ray and a plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RayPlaneIntersection {
    /// Unique forward hit.
    Point(Point3),
    /// The entire ray lies in the plane.
    Ray(Ray3),
}
/// Shared geometry of two infinite planes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlaneIntersection {
    /// Transverse intersection, oriented by the cross product of normals.
    Line(Line3),
    /// Coincident planes, oriented as the receiver.
    Plane(Plane),
}
crate::traits::vertices!(LineSegment2, Point2, crate::Aabb2, endpoints, UnitVector2);
crate::traits::vertices!(LineSegment3, Point3, crate::Aabb3, endpoints, UnitVector3);

adapt!(copy Line2,point(Point2),pose(Isometry2,Line2));
adapt!(copy Line3,point(Point3),pose(Isometry3,Line3));
adapt!(copy Ray2,point(Point2),pose(Isometry2,Ray2));
adapt!(copy Ray3,point(Point3),pose(Isometry3,Ray3));
adapt!(copy LineSegment2,point(Point2),pose(Isometry2,LineSegment2),cast(Ray2));
adapt!(copy LineSegment3,point(Point3),pose(Isometry3,LineSegment3));
adapt!(copy Plane,cast(Ray3),pose(Isometry3,Plane));

impl crate::ClosestPoint for Plane {
    type Point = Point3;
    /// Returns the orthogonal projection onto the plane.
    fn closest_point(&self, p: Point3) -> Point3 {
        Self::closest_point(*self, p)
    }
}
impl crate::Distance<Point3> for Plane {
    /// Returns unsigned distance to the plane on either side of its normal.
    fn distance_to(&self, p: &Point3) -> f32 {
        self.signed_distance(*p).abs()
    }
}
impl crate::SignedDistance for Plane {
    type Point = Point3;
    /// Retains the normal's sign to distinguish the two plane half-spaces.
    fn signed_distance(&self, p: Point3) -> f32 {
        Self::signed_distance(*self, p)
    }
}

/// Intermediate coordinates for geometry queries.
///
/// Two finite `f32` positions can differ by more than `f32::MAX`.
/// Widen each position before subtracting and narrow only the public result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wide<const N: usize>(pub [f64; N]);

impl<const N: usize> Add for Wide<N> {
    type Output = Self;
    /// Adds coordinates before conversion back to geometry precision.
    fn add(self, rhs: Self) -> Self {
        Self(from_fn(|i| self.0[i] + rhs.0[i]))
    }
}
impl<const N: usize> Sub for Wide<N> {
    type Output = Self;
    /// Forms coordinate differences in double precision for predicate arithmetic.
    fn sub(self, rhs: Self) -> Self {
        Self(from_fn(|i| self.0[i] - rhs.0[i]))
    }
}
impl<const N: usize> Mul<f64> for Wide<N> {
    type Output = Self;
    /// Scales each coordinate without narrowing the factor.
    fn mul(self, t: f64) -> Self {
        Self(self.0.map(|x| x * t))
    }
}
impl<const N: usize> Wide<N> {
    /// Computes the scalar product without narrowing the operands.
    pub(crate) fn dot(self, b: Self) -> f64 {
        self.0.into_iter().zip(b.0).map(|(x, y)| x * y).sum()
    }
    /// Returns Euclidean length in working precision.
    pub(crate) fn length(self) -> f64 {
        self.dot(self).sqrt()
    }
    /// Rounds each component independently. Callers requiring finite output must check it.
    pub(crate) fn narrow(self) -> [f32; N] {
        self.0.map(|x| x as f32)
    }
    /// Returns the nearer endpoint when the orthogonal projection falls outside the segment interior.
    fn clamped_endpoint(self, a: Self, b: Self) -> Option<Self> {
        let d = b - a;
        if (self - a).dot(d) <= 0. {
            Some(a)
        } else if (self - b).dot(d) >= 0. {
            Some(b)
        } else {
            None
        }
    }
    /// Projects onto the closed segment, returning the shared endpoint for zero length.
    pub(crate) fn segment(self, a: Self, b: Self) -> Self {
        self.clamped_endpoint(a, b).unwrap_or_else(|| {
            let d = b - a;
            a + d * ((self - a).dot(d) / d.dot(d))
        })
    }
    /// Returns squared distance to the finite segment, including its endpoints.
    fn segment_distance_squared(self, a: Self, b: Self) -> f64 {
        if let Some(endpoint) = self.clamped_endpoint(a, b) {
            let delta = self - endpoint;
            return delta.dot(delta);
        }
        // The squared parallelogram area divided by the squared base gives
        // the height squared without rounding a projected point on the chord.
        let mut area_squared = 0.;
        for i in 0..N {
            for j in i + 1..N {
                let [u, v, p] = [a, b, self].map(|q| [q.0[i], q.0[j]]);
                area_squared += crate::algorithms::orient_wide(u, v, p).powi(2);
            }
        }
        let d = b - a;
        area_squared / d.dot(d)
    }
}
impl Wide<2> {
    /// Returns the signed parallelogram area of the two planar vectors.
    pub(crate) fn det(self, b: Self) -> f64 {
        self.0[0] * b.0[1] - self.0[1] * b.0[0]
    }
}
impl Wide<3> {
    /// Returns the right-handed spatial area vector in working precision.
    pub(crate) fn cross(self, b: Self) -> Self {
        let [x, y, z] = self.0;
        let [u, v, w] = b.0;
        Self([y * w - z * v, z * u - x * w, x * v - y * u])
    }
}

/// Rejects backward hits and distances outside the finite `f32` range before rounding.
pub(crate) fn hit(t: f64) -> Option<f32> {
    (t >= 0. && t <= f32::MAX as f64).then_some(t as f32)
}

macro_rules! path {
    ($name:ident,$point:ident,$vector:ident,$unit:ident,$pose:ident,$n:literal,$min:expr,$description:literal) => {
        #[doc=$description]
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $name {
            origin: $point,
            direction: $unit,
        }
        impl $name {
            /// Normalizes the direction so that parameters measure distance in world units.
            ///
            /// Returns `None` for a nonfinite origin or direction, or a zero direction.
            pub fn try_new(origin: $point, direction: $vector) -> Option<Self> {
                origin.to_vector().is_finite().then_some(())?;
                Some(Self {
                    origin,
                    direction: $unit::try_new(direction)?,
                })
            }
            /// Position at distance zero.
            pub const fn origin(self) -> $point {
                self.origin
            }
            /// Unit direction of increasing distance.
            pub const fn direction(self) -> $vector {
                self.direction.into_inner()
            }
            /// Evaluates the position at a distance from the origin.
            ///
            /// Returns `None` for nonfinite distances or coordinates. Rays reject
            /// negative distances; lines extend behind their origins.
            pub fn at(self, distance: f32) -> Option<$point> {
                if distance < $min {
                    return None;
                }
                let p = $point::from_array(
                    (self.origin.wide() + self.direction().wide() * f64::from(distance)).narrow(),
                );
                p.to_vector().is_finite().then_some(p)
            }
            /// Finds the nearest path position in working precision before narrowing the witness.
            fn projection(self, p: $point) -> Wide<$n> {
                let d = self.direction().wide();
                let a = self.origin.wide();
                let t = ((p.wide() - a).dot(d) / d.dot(d)).max(f64::from($min));
                a + d * t
            }
            /// Projects onto the path, respecting its parameter domain.
            pub fn closest_point(self, p: $point) -> $point {
                $point::from_array(self.projection(p).narrow())
            }
            /// Shortest Euclidean distance to the path.
            pub fn distance(self, p: $point) -> f32 {
                (p.wide() - self.projection(p)).length() as f32
            }
            /// Applies a rigid motion, returning `None` on overflow.
            pub fn transformed(self, pose: $pose) -> Option<Self> {
                Self::try_new(pose * self.origin, pose * self.direction())
            }
        }
    };
}
macro_rules! paths {
    ($line:ident,$ray:ident,$segment:ident,$p:ident,$v:ident,$unit:ident,$pose:ident,$n:literal) => {
        impl crate::Centroid for $segment {
            type Point = $p;
            /// Returns the midpoint of the two segment endpoints.
            fn centroid(&self) -> $p {
                $p::from_array(((self.start().wide() + self.end().wide()) * 0.5).narrow())
            }
        }
        impl $segment {
            /// Returns segment endpoints in start-to-end order.
            fn endpoints(self) -> [$p; 2] {
                [self.start(), self.end()]
            }
        }
        impl Widen<$n> for $p {
            /// Widens position components without applying a translation.
            fn wide(self) -> Wide<$n> {
                Wide(self.to_array().map(f64::from))
            }
        }
        impl Widen<$n> for $v {
            /// Widens direction components in the same axis order.
            fn wide(self) -> Wide<$n> {
                Wide(self.to_array().map(f64::from))
            }
        }
        path!(
            $line,
            $p,
            $v,
            $unit,
            $pose,
            $n,
            f32::NEG_INFINITY,
            "An infinite oriented line with signed distance parameters."
        );
        path!(
            $ray,
            $p,
            $v,
            $unit,
            $pose,
            $n,
            0_f32,
            "A half-line with nonnegative distance parameters."
        );

        /// A closed segment, possibly reduced to a single point.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $segment {
            start: $p,
            end: $p,
        }
        impl $segment {
            /// Accepts any two finite endpoints.
            pub fn try_new(start: $p, end: $p) -> Option<Self> {
                (start.to_vector().is_finite() && end.to_vector().is_finite())
                    .then_some(Self { start, end })
            }
            /// Endpoint at fraction zero.
            pub const fn start(self) -> $p {
                self.start
            }
            /// Endpoint at fraction one.
            pub const fn end(self) -> $p {
                self.end
            }
            /// Interpolates from [`Self::start`] to [`Self::end`].
            ///
            /// Returns `None` unless `t` is in `[0, 1]`. A collapsed segment
            /// returns its sole point for every valid fraction.
            pub fn at(self, t: f32) -> Option<$p> {
                (0.0..=1.0)
                    .contains(&t)
                    .then(|| self.start.lerp(self.end, t))
            }
            /// Euclidean separation of the two ends.
            pub fn length(self) -> f32 {
                self.start.distance(self.end)
            }
            /// Projects onto the segment, clamping to the nearer end outside its span.
            pub fn closest_point(self, p: $p) -> $p {
                $p::from_array(
                    p.wide()
                        .segment(self.start.wide(), self.end.wide())
                        .narrow(),
                )
            }
            /// Shortest distance including both endpoints.
            pub fn distance(self, p: $p) -> f32 {
                p.wide()
                    .segment_distance_squared(self.start.wide(), self.end.wide())
                    .sqrt() as f32
            }
            /// Applies a rigid motion to both ends, rejecting overflow.
            pub fn transformed(self, pose: $pose) -> Option<Self> {
                Self::try_new(pose * self.start, pose * self.end)
            }
        }
    };
}
paths!(
    Line2,
    Ray2,
    LineSegment2,
    Point2,
    Vector2,
    UnitVector2,
    Isometry2,
    2
);
paths!(
    Line3,
    Ray3,
    LineSegment3,
    Point3,
    Vector3,
    UnitVector3,
    Isometry3,
    3
);

/// Returns the winding determinant for three planar points.
pub(crate) fn orient(a: Point2, b: Point2, c: Point2) -> f64 {
    crate::algorithms::orient_wide(a.wide().0, b.wide().0, c.wide().0)
}

/// Tests membership on the closed segment, including either endpoint.
pub(crate) fn on_segment(a: Point2, b: Point2, p: Point2) -> bool {
    orient(a, b, p) == 0. && (p.wide() - a.wide()).dot(p.wide() - b.wide()) <= 0.
}

/// Finds the nearest ray hit among the supplied boundary segments.
pub(crate) fn perimeter_hit(
    edges: impl Iterator<Item = (Point2, Point2)>,
    ray: Ray2,
) -> Option<f32> {
    edges
        .filter_map(|(start, end)| LineSegment2 { start, end }.ray_intersection(ray))
        .min_by(f32::total_cmp)
}

impl Intersects<Self> for Line2 {
    /// Tests whether two infinite planar lines have any common point.
    fn intersects_with(&self, b: &Self) -> bool {
        let u = self.direction().wide();
        u.det(b.direction().wide()) != 0. || (b.origin.wide() - self.origin.wide()).det(u) == 0.
    }
}
impl Intersection<Self> for Line2 {
    type Output = LineIntersection;
    /// Distinguishes a unique line crossing from coincidence or no intersection.
    fn intersection_with(&self, b: &Self) -> Option<Self::Output> {
        if self.direction().wide().det(b.direction().wide()) == 0. {
            return self
                .intersects_with(b)
                .then_some(LineIntersection::Line(*self));
        }
        self.intersection(*b).map(LineIntersection::Point)
    }
}
impl Line2 {
    /// Returns the unique intersection, excluding parallel and coincident lines.
    ///
    /// Use [`Intersection::intersection_with`] to retain a coincident line or
    /// [`Intersects::intersects_with`] to detect an unrepresentable crossing.
    pub fn intersection(self, other: Self) -> Option<Point2> {
        let u = self.direction().wide();
        let v = other.direction().wide();
        let denom = u.det(v);
        if denom == 0. {
            return None;
        }
        let t = (other.origin.wide() - self.origin.wide()).det(v) / denom;
        let p = Point2::from_array((self.origin.wide() + u * t).narrow());
        p.to_vector().is_finite().then_some(p)
    }
}

impl Intersects<Self> for LineSegment2 {
    /// Tests whether two closed segments share a point, including endpoints.
    fn intersects_with(&self, b: &Self) -> bool {
        let straddles = |s: Self, t: Self| {
            let a = orient(s.start, s.end, t.start);
            let b = orient(s.start, s.end, t.end);
            (a < 0. && b > 0.) || (a > 0. && b < 0.)
        };
        (straddles(*self, *b) && straddles(*b, *self)) || self.shared_endpoints(*b).next().is_some()
    }
}
impl Intersection<Self> for LineSegment2 {
    type Output = SegmentIntersection;
    /// Returns the intersection geometry, preserving a collinear interval when present.
    fn intersection_with(&self, b: &Self) -> Option<Self::Output> {
        if (self.end.wide() - self.start.wide()).det(b.end.wide() - b.start.wide()) != 0. {
            return self.intersection(*b).map(SegmentIntersection::Point);
        }
        let mut points = self.shared_endpoints(*b);
        let p = points.next()?;
        Some(match points.find(|&q| q != p) {
            Some(q) => SegmentIntersection::Segment(Self { start: p, end: q }),
            None => SegmentIntersection::Point(p),
        })
    }
}
impl LineSegment2 {
    /// Yields endpoints that lie on both closed segments.
    fn shared_endpoints(self, b: Self) -> impl Iterator<Item = Point2> {
        [
            (self.start, b),
            (self.end, b),
            (b.start, self),
            (b.end, self),
        ]
        .into_iter()
        .filter_map(|(p, s)| on_segment(s.start, s.end, p).then_some(p))
    }
    /// Returns a unique shared point, including endpoint contact.
    /// Disjoint segments and positive-length overlaps return `None`.
    /// Use [`Intersection::intersection_with`] to keep an overlapping
    /// [`SegmentIntersection::Segment`].
    pub fn intersection(self, other: Self) -> Option<Point2> {
        let a = self.start.wide();
        let b = other.start.wide();
        let u = self.end.wide() - a;
        let v = other.end.wide() - b;
        let denom = u.det(v);
        if denom == 0. {
            let mut points = self.shared_endpoints(other);
            let p = points.next()?;
            return points.all(|q| q == p).then_some(p);
        }
        let t = (b - a).det(v) / denom;
        let s = (b - a).det(u) / denom;
        ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s))
            .then(|| Point2::from_array((a + u * t).narrow()))
    }

    /// First forward hit distance, including the start of a collinear overlap.
    pub fn ray_intersection(self, ray: Ray2) -> Option<f32> {
        let a = self.start.wide() - ray.origin().wide();
        let b = self.end.wide() - ray.origin().wide();
        let u = ray.direction().wide();
        let v = self.end.wide() - self.start.wide();
        let denom = u.det(v);
        if denom == 0. {
            if a.det(u) != 0. {
                return None;
            }
            let (s, t) = (a.dot(u), b.dot(u));
            if s.max(t) < 0. {
                return None;
            }
            return hit(s.min(t).max(0.) / u.dot(u));
        }
        if !(0.0..=1.0).contains(&(a.det(u) / denom)) {
            return None;
        }
        hit(a.det(v) / denom)
    }
}

/// An oriented infinite plane with positive distances on the normal side.
///
/// A ray lying in the plane has no unique hit distance. Its intersection
/// with the plane is the entire ray.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{Intersection, Plane, Ray3, RayPlaneIntersection};
/// use vonk_math::{Point3, Vector3};
///
/// let floor = Plane::try_new(Point3::ORIGIN, Vector3::Y).ok_or("normal")?;
/// let ray = Ray3::try_new(Point3::ORIGIN, Vector3::X).ok_or("direction")?;
/// assert_eq!(floor.ray_intersection(ray), None);
/// assert_eq!(floor.intersection_with(&ray), Some(RayPlaneIntersection::Ray(ray)));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Plane {
    n: Wide<3>,
    offset: f64,
}
impl Intersects<Ray3> for Plane {
    /// Tests for a point shared by the plane and the forward ray.
    fn intersects_with(&self, r: &Ray3) -> bool {
        let side = self.signed_distance_f64(r.origin());
        let speed = self.n.dot(r.direction().wide());
        side == 0. || (speed != 0. && side.is_sign_positive() != speed.is_sign_positive())
    }
}
impl Intersection<Ray3> for Plane {
    type Output = RayPlaneIntersection;
    /// Distinguishes a single ray-plane hit from a ray lying in the plane.
    fn intersection_with(&self, r: &Ray3) -> Option<Self::Output> {
        let d = r.direction().wide();
        let speed = self.n.dot(d);
        let side = self.signed_distance_f64(r.origin());
        if speed == 0. {
            return (side == 0.).then_some(RayPlaneIntersection::Ray(*r));
        }
        let t = -side / speed;
        if t < 0. {
            return None;
        }
        let p = Point3::from_array((r.origin().wide() + d * t).narrow());
        p.to_vector()
            .is_finite()
            .then_some(RayPlaneIntersection::Point(p))
    }
}
impl Intersects<Plane> for Ray3 {
    /// Uses the same forward-ray domain as a plane queried against the ray.
    fn intersects_with(&self, b: &Plane) -> bool {
        b.intersects_with(self)
    }
}
impl Intersection<Plane> for Ray3 {
    type Output = RayPlaneIntersection;
    /// Returns the plane-ray intersection independent of operand order.
    fn intersection_with(&self, b: &Plane) -> Option<Self::Output> {
        b.intersection_with(self)
    }
}
impl Intersects<Self> for Plane {
    /// Tests for a shared line or coincident planes.
    fn intersects_with(&self, b: &Self) -> bool {
        self.n.cross(b.n).length() != 0. || self.offset == b.offset * self.n.dot(b.n).signum()
    }
}
impl Intersection<Self> for Plane {
    type Output = PlaneIntersection;
    /// Returns the common line or coincident geometry when representable.
    fn intersection_with(&self, b: &Self) -> Option<Self::Output> {
        let d = self.n.cross(b.n);
        if d.length() == 0. {
            return self
                .intersects_with(b)
                .then_some(PlaneIntersection::Plane(*self));
        }
        let anchor = (self.n * b.offset - b.n * self.offset).cross(d) * (1. / d.dot(d));
        Line3::try_new(
            Point3::from_array(anchor.narrow()),
            Vector3::from_array((d * (1. / d.length())).narrow()),
        )
        .map(PlaneIntersection::Line)
    }
}
impl Plane {
    /// Requires a finite anchor and a finite nonzero normal.
    pub fn try_new(anchor: Point3, normal: Vector3) -> Option<Self> {
        let n = normal.wide();
        Self::coefficients(n, -n.dot(anchor.wide()))
    }
    /// Normalizes a finite plane equation, rejecting a zero or invalid normal.
    pub(crate) fn coefficients(n: Wide<3>, offset: f64) -> Option<Self> {
        let length = n.length();
        (length > 0. && length.is_finite() && offset.is_finite()).then(|| Self {
            n: n * (1. / length),
            offset: offset / length,
        })
    }
    /// Unit vector pointing into the positive half-space.
    pub fn normal(self) -> Vector3 {
        Vector3::from_array(self.n.narrow())
    }
    /// Returns the oriented distance without narrowing the result to `f32`.
    ///
    /// Positive values lie on the normal side. Use this for side tests
    /// when a tiny negative [`Self::signed_distance`] could round to zero.
    /// Nonfinite coordinates can produce infinity or NaN.
    pub fn signed_distance_f64(self, p: Point3) -> f64 {
        self.n.dot(p.wide()) + self.offset
    }
    /// Returns the minimum and maximum signed distances over the closed box.
    ///
    /// The box touches or crosses the plane exactly when the range contains zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_geometry::{Aabb3, Plane};
    /// use vonk_math::{Point3, Vector3};
    ///
    /// let plane = Plane::try_new(Point3::ORIGIN, Vector3::Y).ok_or("normal")?;
    /// let bounds = Aabb3::try_new(Point3::new(1., -2., 0.), Point3::new(2., 3., 1.))
    ///     .ok_or("bounds")?;
    /// assert_eq!(plane.signed_distance_range(bounds), [-2., 3.]);
    /// # Ok::<(), &'static str>(())
    /// ```
    pub fn signed_distance_range(self, bounds: crate::Aabb3) -> [f64; 2] {
        let mut lo = bounds.min().to_array();
        let mut hi = bounds.max().to_array();
        for (i, n) in self.n.0.into_iter().enumerate() {
            if n < 0. {
                std::mem::swap(&mut lo[i], &mut hi[i]);
            }
        }
        [lo, hi].map(|p| self.signed_distance_f64(Point3::from_array(p)))
    }
    /// Perpendicular distance, negative behind the plane.
    pub fn signed_distance(self, p: Point3) -> f32 {
        self.signed_distance_f64(p) as f32
    }
    /// Orthogonal projection onto the plane.
    pub fn closest_point(self, p: Point3) -> Point3 {
        Point3::from_array((p.wide() - self.n * self.signed_distance_f64(p)).narrow())
    }
    /// Returns the unique forward hit distance. Parallel rays have no unique hit.
    pub fn ray_intersection(self, ray: Ray3) -> Option<f32> {
        let denominator = self.n.dot(ray.direction().wide());
        if denominator == 0. {
            return None;
        }
        hit(-self.signed_distance_f64(ray.origin()) / denominator)
    }
    /// Rotates the normal and translates the plane, rejecting nonfinite translations.
    pub fn transformed(self, pose: Isometry3) -> Option<Self> {
        let n = (pose * self.normal()).wide();
        Self::coefficients(n, self.offset * n.length() - n.dot(pose.translation.wide()))
    }
}
