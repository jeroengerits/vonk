//! Closed bounding boxes and view-frustum culling.
//!
//! A shared face, edge or corner counts as contact. Use `intersects_ray` for a
//! yes-or-no test when the distance to the first hit might exceed the range of
//! `f32`.

use crate::paths::Widen;
use crate::paths::{Wide, hit};
use crate::traits::adapt;
use crate::{
    BoundingVolume, Centroid, Plane, Ray2, Ray3, SampleInterior, SampleSurface, SignedDistance,
    Sphere, SupportMap, SurfaceArea, Volume,
};
use std::array::from_fn;
use vonk_math::{
    Isometry2, Isometry3, Matrix4, Point2, Point3, Rotation2, Rotation3, UnitInterval, Vector2,
    Vector3,
};

/// An axis-aligned rectangle specified by minimum and maximum corners.
///
/// # Examples
///
/// Two rectangles touching along an edge intersect in a zero-width rectangle.
///
/// ```
/// use vonk_geometry::{Intersection, Rectangle};
/// use vonk_math::Point2;
///
/// let a = Rectangle::try_new(Point2::ORIGIN, Point2::new(1.0, 1.0)).ok_or("a")?;
/// let b = Rectangle::try_new(Point2::new(1.0, 0.0), Point2::new(2.0, 1.0)).ok_or("b")?;
/// let edge = a.intersection_with(&b).ok_or("disjoint")?;
/// assert_eq!(edge.min(), Point2::new(1.0, 0.0));
/// assert_eq!(edge.max(), Point2::new(1.0, 1.0));
/// # Ok::<(), &'static str>(())
/// ```
pub type Rectangle = Aabb2;

/// Interpolates one coordinate between two bounds in working precision.
fn mix(a: f64, b: f64, t: f64) -> f64 {
    (1. - t) * a + t * b
}

// Each pair of opposite faces has equal weight. Reuse the fraction within
// the selected face for its first free coordinate.
/// Selects a box face in proportion to its measure and samples within that face.
fn boundary_sample<const N: usize>(
    lo: Wide<N>,
    hi: Wide<N>,
    u: UnitInterval,
    v: f64,
) -> Option<[f32; N]> {
    let sides = (hi - lo).0;
    let weights: [f64; N] = from_fn(|i| (0..N).filter(|&j| j != i).map(|j| sides[j]).product());
    let total = weights.iter().sum::<f64>();
    let t = f64::from(u.get()) * 2.;
    let mut remaining = (t - t.floor().min(1.)) * total;
    let last = weights.iter().rposition(|&w| w > 0.)?;
    for (i, w) in weights.into_iter().enumerate() {
        if remaining < w || i == last {
            let mut p = lo.0;
            if t >= 1. {
                p[i] = hi.0[i]
            }
            let j = (i + 1) % N;
            p[j] = mix(lo.0[j], hi.0[j], (remaining / w).clamp(0., 1.));
            if N == 3 {
                let k = (i + 2) % N;
                p[k] = mix(lo.0[k], hi.0[k], v);
            }
            return Some(Wide(p).narrow());
        }
        remaining -= w;
    }
    None
}
impl SampleSurface for Aabb2 {
    type Sample = UnitInterval;
    type Point = Point2;
    /// Samples the rectangle perimeter with edge weights proportional to length.
    fn sample_surface(&self, u: UnitInterval) -> Option<Point2> {
        boundary_sample(self.min.wide(), self.max.wide(), u, 0.).map(Point2::from_array)
    }
}
impl SampleSurface for Aabb3 {
    type Sample = [UnitInterval; 2];
    type Point = Point3;
    /// Samples box faces with weights proportional to area.
    fn sample_surface(&self, [u, v]: Self::Sample) -> Option<Point3> {
        boundary_sample(self.min.wide(), self.max.wide(), u, f64::from(v.get()))
            .map(Point3::from_array)
    }
}

// Subtract the larger term first: either addend can be smaller than one
// f64 spacing at the other, even when it pushes the sum past f32::MAX.
/// Rounds a translated upper bound outward so the original extent remains enclosed.
pub(crate) fn upper(center: f64, offset: f64) -> f32 {
    let value = (center + offset) as f32;
    let (large, small) = if center.abs() >= offset.abs() {
        (center, offset)
    } else {
        (offset, center)
    };
    if small > f64::from(value) - large {
        value.next_up()
    } else {
        value
    }
}
/// Adds an offset only if all output coordinates fit the geometry coordinate range.
pub(crate) fn translated<const N: usize>(center: Wide<N>, offset: Wide<N>) -> Option<[f32; N]> {
    (0..N)
        .all(|i| {
            let (c, d) = (center.0[i], offset.0[i]);
            upper(c, d).is_finite() && upper(-c, -d).is_finite()
        })
        .then(|| (center + offset).narrow())
}
/// Returns Euclidean distance outside the box and negative boundary distance inside.
fn signed<const N: usize>(p: Wide<N>, lo: Wide<N>, hi: Wide<N>) -> f32 {
    let gap: Wide<N> = Wide(from_fn(|i| (lo.0[i] - p.0[i]).max(p.0[i] - hi.0[i])));
    let largest = gap.0.into_iter().fold(f64::NEG_INFINITY, f64::max);
    if largest <= 0. {
        largest as f32
    } else {
        Wide(gap.0.map(|x| x.max(0.))).length() as f32
    }
}
macro_rules! properties {
    ($a:ty,$o:ty,$p:ident,$d:ty,$matrix:ident) => {
        impl Centroid for $a {
            type Point = $p;
            /// Returns the midpoint between opposite box corners.
            fn centroid(&self) -> $p {
                self.center()
            }
        }
        impl Centroid for $o {
            type Point = $p;
            /// Returns the world-space box center regardless of orientation.
            fn centroid(&self) -> $p {
                self.center()
            }
        }
        impl BoundingVolume for $a {
            type Bounds = Self;
            /// Returns the exact box as its own world-axis bound.
            fn bounding_volume(&self) -> Option<Self> {
                Some(*self)
            }
        }
        impl BoundingVolume for $o {
            type Bounds = $a;
            /// Encloses the rotated box on world axes or returns `None` for unrepresentable extrema.
            fn bounding_volume(&self) -> Option<$a> {
                let c = self.center.wide().0;
                let h = self.half_extents.wide();
                let r = self
                    .rotation
                    .$matrix()
                    .rows
                    .map(|row| Wide(row.wide().0.map(f64::abs)).dot(h));
                <$a>::try_new(
                    $p::from_array(from_fn(|i| -upper(-c[i], r[i]))),
                    $p::from_array(from_fn(|i| upper(c[i], r[i]))),
                )
            }
        }
        impl SupportMap for $a {
            type Point = $p;
            type Direction = $d;
            /// Chooses a corner maximizing the supplied world-axis projection.
            fn support_point(&self, d: $d) -> Option<$p> {
                let v = d.into_inner().to_array();
                Some($p::from_array(from_fn(|i| {
                    if v[i] > 0. {
                        self.max.to_array()[i]
                    } else {
                        self.min.to_array()[i]
                    }
                })))
            }
        }
        impl SupportMap for $o {
            type Point = $p;
            type Direction = $d;
            /// Selects the supporting local corner and returns its world position when representable.
            fn support_point(&self, d: $d) -> Option<$p> {
                let v = self.local(d.into_inner().wide());
                let h = self.half_extents.wide();
                let corner = Wide(from_fn(|i| if v.0[i] > 0. { h.0[i] } else { -h.0[i] }));
                let offset = Wide(self.rotation.$matrix().rows.map(|r| r.wide().dot(corner)));
                translated(self.center.wide(), offset).map($p::from_array)
            }
        }
        impl SignedDistance for $a {
            type Point = $p;
            /// Returns distance to the boundary, negative in the box interior.
            fn signed_distance(&self, p: $p) -> f32 {
                signed(p.wide(), self.min.wide(), self.max.wide())
            }
        }
        impl SignedDistance for $o {
            type Point = $p;
            /// Measures signed distance after expressing the query in the local box frame.
            fn signed_distance(&self, p: $p) -> f32 {
                let h = self.half_extents.wide();
                signed(self.local(p.wide() - self.center.wide()), h * (-1.), h)
            }
        }
    };
}
properties!(Aabb2, Obb2, Point2, vonk_math::UnitVector2, to_matrix2);
properties!(Aabb3, Obb3, Point3, vonk_math::UnitVector3, to_matrix3);

impl Aabb3 {
    /// Returns full axis lengths in double precision for area and volume calculations.
    fn lengths(self) -> [f64; 3] {
        (self.max.wide() - self.min.wide()).0
    }
}
impl Obb3 {
    /// Returns full local side lengths, independent of the box orientation.
    fn lengths(self) -> [f64; 3] {
        (self.half_extents.wide() * 2.).0
    }
}
macro_rules! measures {
    ($s:ty) => {
        impl Volume for $s {
            /// Multiplies full side lengths in working precision before narrowing volume.
            fn volume(&self) -> f32 {
                self.lengths().into_iter().product::<f64>() as f32
            }
        }
        impl SurfaceArea for $s {
            /// Counts both opposite faces for each pair of side lengths.
            fn surface_area(&self) -> f32 {
                let [x, y, z] = self.lengths();
                (2. * (x * y + y * z + z * x)) as f32
            }
        }
    };
}
measures!(Aabb3);
measures!(Obb3);
adapt!(copy Aabb2,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Obb2),intersects());
adapt!(copy Aabb3,point(Point3),contains(Point3),cast(Ray3),pose(Isometry3,Obb3),intersects());
adapt!(copy Obb2,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Obb2));
adapt!(copy Obb3,point(Point3),contains(Point3),cast(Ray3),pose(Isometry3,Obb3));
adapt!(borrow Frustum,contains(Point3));

/// Returns the first representable ray distance within the closed axis-aligned slabs.
fn slab_hit<const N: usize>(
    origin: Wide<N>,
    direction: Wide<N>,
    min: Wide<N>,
    max: Wide<N>,
) -> Option<f32> {
    hit(slab_entry(origin, direction, min, max)?)
}

/// Returns the first nonnegative parameter shared by all closed axis intervals.
///
/// A unit direction gives a ray distance. A full displacement gives a sweep
/// fraction whose upper limit must be checked by the caller.
fn slab_entry<const N: usize>(
    origin: Wide<N>,
    direction: Wide<N>,
    min: Wide<N>,
    max: Wide<N>,
) -> Option<f64> {
    slab_interval(origin, direction, min, max).map(|(entry, _)| entry)
}

/// Forward interval in ray or displacement units, including single-point contacts.
pub(crate) fn slab_interval<const N: usize>(
    origin: Wide<N>,
    direction: Wide<N>,
    min: Wide<N>,
    max: Wide<N>,
) -> Option<(f64, f64)> {
    let mut enter = 0_f64;
    let mut exit = f64::INFINITY;
    for i in 0..N {
        let (p, d, lo, hi) = (origin.0[i], direction.0[i], min.0[i], max.0[i]);
        if d == 0. {
            // A stationary axis on the boundary is valid for the whole motion.
            if p < lo || p > hi {
                return None;
            }
            continue;
        }
        let a = (lo - p) / d;
        let b = (hi - p) / d;
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
        if enter > exit {
            return None;
        }
    }
    Some((enter, exit))
}

macro_rules! boxes {
    ($aabb:ident,$obb:ident,$p:ident,$v:ident,$r:ident,$ray:ident,$pose:ident,$matrix:ident,$n:literal) => {
        impl SampleInterior for $aabb {
            type Sample = [UnitInterval; $n];
            type Point = $p;
            /// Maps independent unit samples along each axis, rejecting boxes without interior extent.
            fn sample_interior(&self, s: Self::Sample) -> Option<$p> {
                let (lo, hi) = (self.min.wide().0, self.max.wide().0);
                (0..$n).all(|i| lo[i] < hi[i]).then(|| {
                    $p::from_array(from_fn(|i| mix(lo[i], hi[i], f64::from(s[i].get())) as f32))
                })
            }
        }
        impl crate::ShapeCast<Self> for $aabb {
            type Vector = $v;
            /// Returns the first closed contact fraction of the full box translation.
            fn shape_cast(&self, b: &Self, d: $v) -> Option<vonk_math::UnitInterval> {
                crate::traits::fraction(self.shape_cast_f64(b, d.to_array().map(f64::from))?)
            }
        }
        impl $aabb {
            /// Returns first contact in `[0, 1]` for a full displacement, or `None` for misses or invalid motion.
            #[must_use]
            pub fn shape_cast_f64(&self, b: &Self, d: [f64; $n]) -> Option<f64> {
                crate::traits::cast_entry(d, |motion| {
                    let min = b.min.wide() - self.max.wide();
                    let max = b.max.wide() - self.min.wide();
                    slab_entry(Wide([0.; $n]), Wide(motion), min, max)
                })
            }
        }
        impl crate::Contains<Self> for $aabb {
            /// Includes the other box only when both of its opposite corners are contained.
            fn contains_target(&self, b: &Self) -> bool {
                self.contains(b.min) && self.contains(b.max)
            }
        }
        impl crate::Intersection<Self> for $aabb {
            type Output = Self;
            /// Returns the closed box common to both inputs, including zero-extent contact.
            fn intersection_with(&self, b: &Self) -> Option<Self> {
                Self::try_new(
                    $p::from_array(from_fn(|i| self.min.to_array()[i].max(b.min.to_array()[i]))),
                    $p::from_array(from_fn(|i| self.max.to_array()[i].min(b.max.to_array()[i]))),
                )
            }
        }
        impl crate::Distance<Self> for $aabb {
            /// Combines positive gaps on separated axes; overlapping boxes have zero distance.
            fn distance_to(&self, b: &Self) -> f32 {
                let a = self.min.wide() - b.max.wide();
                let b = b.min.wide() - self.max.wide();
                Wide::<$n>(from_fn(|i| a.0[i].max(b.0[i]).max(0.))).length() as f32
            }
        }
        /// A closed axis-aligned box, allowing zero extent on any axis.
        ///
        /// Touching counts as overlap. [`crate::Intersection`] retains the
        /// shared boundary. A rigid motion returns an oriented box; use
        /// [`BoundingVolume`] to enclose it in world-aligned bounds.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $aabb {
            min: $p,
            max: $p,
        }
        impl $aabb {
            /// Requires finite, componentwise ordered corners.
            pub fn try_new(min: $p, max: $p) -> Option<Self> {
                (min.to_vector().is_finite()
                    && max.to_vector().is_finite()
                    && min
                        .to_array()
                        .into_iter()
                        .zip(max.to_array())
                        .all(|(a, b)| a <= b))
                .then_some(Self { min, max })
            }
            /// Smallest enclosing box of a nonempty slice of finite points.
            pub fn from_points(points: &[$p]) -> Option<Self> {
                let mut min = points.first()?.to_array();
                let mut max = min;
                for &p in points {
                    if !p.to_vector().is_finite() {
                        return None;
                    }
                    let a = p.to_array();
                    min = from_fn(|i| min[i].min(a[i]));
                    max = from_fn(|i| max[i].max(a[i]));
                }
                Some(Self {
                    min: $p::from_array(min),
                    max: $p::from_array(max),
                })
            }
            /// Componentwise lower corner.
            pub const fn min(self) -> $p {
                self.min
            }
            /// Componentwise upper corner.
            pub const fn max(self) -> $p {
                self.max
            }
            /// Midpoint of the two corners.
            pub fn center(self) -> $p {
                $p::from_array(((self.min.wide() + self.max.wide()) * 0.5).narrow())
            }
            /// Half the side length along each axis.
            pub fn half_extents(self) -> $v {
                $v::from_array(((self.max.wide() - self.min.wide()) * 0.5).narrow())
            }
            /// Includes points on the boundary.
            pub fn contains(self, p: $p) -> bool {
                self.closest_point(p) == p
            }
            /// Tests for overlap, including touching boundaries.
            pub fn intersects(self, other: Self) -> bool {
                (0..$n).all(|i| {
                    self.max.to_array()[i] >= other.min.to_array()[i]
                        && self.min.to_array()[i] <= other.max.to_array()[i]
                })
            }
            /// Clamps each coordinate to its interval.
            pub fn closest_point(self, p: $p) -> $p {
                $p::from_array(from_fn(|i| {
                    p.to_array()[i].clamp(self.min.to_array()[i], self.max.to_array()[i])
                }))
            }
            /// Distance to the closed box, zero inside.
            pub fn distance(self, p: $p) -> f32 {
                p.distance(self.closest_point(p))
            }
            /// Expands every face by `padding`, rounding outward to enclose the result.
            ///
            /// Padding is a distance per face. A positive value smaller than
            /// the spacing between adjacent `f32` coordinates can still move
            /// a face by one representable step. Zero preserves the box.
            ///
            /// Returns `None` for negative or nonfinite padding or if any
            /// expanded coordinate would exceed the finite `f32` range.
            pub fn try_expanded(self, padding: f64) -> Option<Self> {
                if !padding.is_finite() || padding < 0. {
                    return None;
                }
                let min = self.min.to_array().map(|x| -upper(-f64::from(x), padding));
                let max = self.max.to_array().map(|x| upper(f64::from(x), padding));
                Self::try_new($p::from_array(min), $p::from_array(max))
            }
            /// Tests the closed forward ray, including tangencies and inside starts.
            ///
            /// A hit beyond `f32::MAX` still counts even when
            /// [`Self::ray_intersection`] cannot return its distance.
            pub fn intersects_ray(self, ray: $ray) -> bool {
                slab_interval(
                    ray.origin().wide(),
                    ray.direction().wide(),
                    self.min.wide(),
                    self.max.wide(),
                )
                .is_some()
            }
            /// First forward hit distance, including zero for an inside start.
            pub fn ray_intersection(self, ray: $ray) -> Option<f32> {
                slab_hit(
                    ray.origin().wide(),
                    ray.direction().wide(),
                    self.min.wide(),
                    self.max.wide(),
                )
            }
            /// A rigid motion produces an oriented box; rejects center overflow.
            pub fn transformed(self, pose: $pose) -> Option<$obb> {
                $obb::try_new(pose * self.center(), self.half_extents(), pose.rotation)
            }
        }
        /// A box with local half-extents and a proper rotation about its center.
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[must_use]
        pub struct $obb {
            center: $p,
            half_extents: $v,
            rotation: $r,
        }
        impl $obb {
            /// Requires a finite center and finite nonnegative half-extents.
            pub fn try_new(center: $p, half_extents: $v, rotation: $r) -> Option<Self> {
                (center.to_vector().is_finite()
                    && half_extents.is_finite()
                    && half_extents.to_array().iter().all(|&x| x >= 0.))
                .then_some(Self {
                    center,
                    half_extents,
                    rotation,
                })
            }
            /// World-space midpoint.
            pub const fn center(self) -> $p {
                self.center
            }
            /// Half-lengths in local axis order.
            pub const fn half_extents(self) -> $v {
                self.half_extents
            }
            /// Local-to-world orientation.
            pub const fn rotation(self) -> $r {
                self.rotation
            }
            /// Expresses a center-relative offset in the box's orthonormal frame.
            fn local(self, v: Wide<$n>) -> Wide<$n> {
                let rows = self.rotation.$matrix().to_array();
                Wide(from_fn(|i| Wide(from_fn(|j| f64::from(rows[j][i]))).dot(v)))
            }
            /// Projects local coordinates onto the closed box without applying its world pose.
            fn clamp_local(self, v: Wide<$n>) -> Wide<$n> {
                let h = self.half_extents.wide();
                Wide(from_fn(|i| v.0[i].clamp(-h.0[i], h.0[i])))
            }
            /// Includes points on the local box boundary.
            pub fn contains(self, p: $p) -> bool {
                let v = self.local(p.wide() - self.center.wide());
                v == self.clamp_local(v)
            }
            /// Projects onto the closed box in local space.
            pub fn closest_point(self, p: $p) -> $p {
                let v = self.local(p.wide() - self.center.wide());
                let clamped = self.clamp_local(v);
                if clamped == v {
                    return p;
                }
                let delta = Wide(self.rotation.$matrix().rows.map(|r| r.wide().dot(clamped)));
                $p::from_array((self.center.wide() + delta).narrow())
            }
            /// Distance to the closed box, zero inside.
            pub fn distance(self, p: $p) -> f32 {
                let v = self.local(p.wide() - self.center.wide());
                (v - self.clamp_local(v)).length() as f32
            }
            /// First forward hit distance in world units.
            pub fn ray_intersection(self, ray: $ray) -> Option<f32> {
                let h = self.half_extents.wide();
                slab_hit(
                    self.local(ray.origin().wide() - self.center.wide()),
                    self.local(ray.direction().wide()),
                    h * (-1.),
                    h,
                )
            }
            /// Moves the center and rotates the local axes, rejecting overflow.
            pub fn transformed(self, pose: $pose) -> Option<Self> {
                Self::try_new(
                    pose * self.center,
                    self.half_extents,
                    pose.rotation * self.rotation,
                )
            }
        }
    };
}
boxes!(
    Aabb2, Obb2, Point2, Vector2, Rotation2, Ray2, Isometry2, to_matrix2, 2
);
boxes!(
    Aabb3, Obb3, Point3, Vector3, Rotation3, Ray3, Isometry3, to_matrix3, 3
);

/// Six inward-facing half-spaces for zero-to-one clip depth.
///
/// [`Self::contains`] tests a point against every plane. The culling methods
/// can keep a disjoint object near an edge or corner. A `false` result lets
/// the caller discard the object.
///
/// # Examples
///
/// ```
/// use vonk_geometry::Frustum;
/// use vonk_math::{Matrix4, Point3};
///
/// let clip = Frustum::try_new(Matrix4::IDENTITY).ok_or("invalid frustum")?;
/// assert!(clip.contains(Point3::new(0.0, 0.0, 1.0)));
/// assert!(!clip.contains(Point3::new(0.0, 0.0, -0.5)));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Frustum([Plane; 6]);
impl Frustum {
    /// Extracts planes from a world-to-clip matrix, such as projection times view.
    ///
    /// Returns `None` for singular matrices or nonfinite or missing planes,
    /// including projections whose far plane has rounded to infinity.
    pub fn try_new(world_to_clip: Matrix4) -> Option<Self> {
        let _ = world_to_clip.try_inverse()?;
        let [x, y, z, w] = world_to_clip.to_array().map(|r| Wide(r.map(f64::from)));
        let plane = |Wide([a, b, c, d])| Plane::coefficients(Wide([a, b, c]), d);
        Some(Self([
            plane(w + x)?,
            plane(w - x)?,
            plane(w + y)?,
            plane(w - y)?,
            plane(z)?,
            plane(w - z)?,
        ]))
    }
    /// Left, right, bottom, top, near and far planes, in that order.
    pub const fn planes(&self) -> &[Plane; 6] {
        &self.0
    }
    /// Requires a point to be inside or on every plane.
    pub fn contains(&self, p: Point3) -> bool {
        self.0
            .iter()
            .all(|plane| plane.signed_distance_f64(p) >= 0.)
    }
    /// Conservative culling test; a sphere near a corner can be a false positive.
    pub fn intersects_sphere(&self, sphere: Sphere) -> bool {
        self.0
            .iter()
            .all(|plane| plane.signed_distance_f64(sphere.center()) >= -f64::from(sphere.radius()))
    }
    /// Conservative culling test; rejects boxes wholly outside any one plane.
    pub fn intersects_aabb(&self, bounds: Aabb3) -> bool {
        self.0
            .iter()
            .all(|plane| plane.signed_distance_range(bounds)[1] >= 0.)
    }
}
