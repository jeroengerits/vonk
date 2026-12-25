//! Independent geometry operations for generic queries.
//!
//! Select the smallest set of bounds that describes the query. A shape can
//! support a distance to a point without supporting a cast against another
//! shape. Operand types and associated types fix the dimension.

use vonk_math::Scalar;

/// Uniform sampling by boundary length.
///
/// Supply independent, uniformly distributed [`vonk_math::UnitInterval`] values
/// for a uniform distribution. Reusing an input reproduces the same point.
/// A circle takes one turn fraction. A box selects an edge in proportion
/// to its length.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{Circle, SampleSurface};
/// use vonk_math::{Point2, UnitInterval};
///
/// let rim = Circle::try_new(Point2::ORIGIN, 2.0).ok_or("radius")?;
/// let quarter = UnitInterval::try_new(0.25).ok_or("turn fraction")?;
/// assert_eq!(rim.sample_surface(quarter), Some(Point2::new(0.0, 2.0)));
/// # Ok::<(), &'static str>(())
/// ```
pub trait SampleSurface {
    /// One unit coordinate along the boundary.
    type Sample;
    /// Position on the boundary, subject to coordinate rounding.
    type Point;
    /// Maps the sample to the boundary, including seams and corners.
    ///
    /// Returns `None` for zero boundary measure or an unrepresentable point.
    fn sample_surface(&self, sample: Self::Sample) -> Option<Self::Point>;
}

/// Uniform sampling by enclosed area.
///
/// Boxes take independent [`vonk_math::UnitInterval`] values in axis order.
/// For a disk, append an area fraction to the [`SampleSurface`] coordinate.
/// The radius scales with the square root of that fraction.
///
/// # Examples
///
/// A disk of half the radius contains a quarter of the area.
///
/// ```
/// use vonk_geometry::{Circle, SampleInterior};
/// use vonk_math::{Point2, UnitInterval};
///
/// let disk = Circle::try_new(Point2::ORIGIN, 2.0).ok_or("radius")?;
/// let quarter = UnitInterval::try_new(0.25).ok_or("fraction")?;
/// assert_eq!(disk.sample_interior([quarter, quarter]), Some(Point2::new(0.0, 1.0)));
/// # Ok::<(), &'static str>(())
/// ```
pub trait SampleInterior {
    /// One unit coordinate per spatial dimension.
    type Sample;
    /// Position in the closed region, subject to coordinate rounding.
    type Point;
    /// Maps the sample into the closed region, including its boundary.
    ///
    /// Returns `None` for zero enclosed measure or an unrepresentable point.
    fn sample_interior(&self, sample: Self::Sample) -> Option<Self::Point>;
}

/// Sweeps the receiver against a stationary target by pure translation.
///
/// The returned [`vonk_math::UnitInterval`] scales the full displacement. Multiply
/// by the duration of a constant-velocity step to obtain the contact time.
/// A stationary shape hits only if the two shapes already touch or overlap.
/// Use [`RayCast`] for a ray parameter measured in world units.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{Circle, ShapeCast};
/// use vonk_math::{Point2, Vector2};
///
/// let moving = Circle::try_new(Point2::ORIGIN, 1.0).ok_or("radius")?;
/// let fixed = Circle::try_new(Point2::new(4.0, 0.0), 1.0).ok_or("radius")?;
/// let step = Vector2::new(4.0, 0.0);
/// let t = moving.shape_cast(&fixed, step).ok_or("miss")?;
/// assert_eq!(t.get(), 0.5);
/// assert_eq!(moving.center() + step * t.get(), Point2::new(2.0, 0.0));
/// # Ok::<(), &'static str>(())
/// ```
pub trait ShapeCast<Rhs: ?Sized> {
    /// Full displacement over the closed time interval.
    type Vector;
    /// Returns the first contact fraction, including both endpoints.
    ///
    /// Initial overlap gives zero. A miss or nonfinite displacement gives `None`.
    fn shape_cast(&self, rhs: &Rhs, displacement: Self::Vector) -> Option<vonk_math::UnitInterval>;
}

/// Restricts a cast to finite displacement and contact times within the closed sweep interval.
pub(crate) fn cast_entry<const D: usize>(
    displacement: [f64; D],
    entry: impl FnOnce([f64; D]) -> Option<f64>,
) -> Option<f64> {
    if !displacement.into_iter().all(f64::is_finite) {
        return None;
    }
    entry(displacement).filter(|time| (0.0..=1.).contains(time))
}

/// Extremal points of a bounded convex shape.
///
/// Use [`vonk_math::UnitVector2`] to validate the search
/// direction. Multiple points can maximize the projection along a face.
///
/// # Examples
///
/// ```
/// use vonk_math::{Point2, UnitVector2, Vector2};
/// use vonk_geometry::{Circle, SupportMap};
///
/// let ball = Circle::try_new(Point2::ORIGIN, 3.0).ok_or("radius")?;
/// let up = UnitVector2::try_new(Vector2::Y).ok_or("direction")?;
/// assert_eq!(ball.support_point(up), Some(Point2::new(0.0, 3.0)));
/// # Ok::<(), &'static str>(())
/// ```
pub trait SupportMap {
    /// Validated unit direction.
    type Direction;
    /// Position in the same dimension.
    type Point;
    /// Maximizes the dot product, breaking ties deterministically.
    /// Returns `None` if the chosen point cannot be represented.
    fn support_point(&self, direction: Self::Direction) -> Option<Self::Point>;
}

/// Finite enclosing bounds, rounded outward.
///
/// Overlapping bounds identify possible contacts. Use [`Intersects`] on the
/// original shapes when an exact predicate is available. A shape with finite
/// parameters can still extend beyond the range of [`f32`].
pub trait BoundingVolume {
    /// Axis-aligned box in the shape's coordinate space.
    type Bounds;
    /// Returns `None` when no finite box can enclose the shape.
    fn bounding_volume(&self) -> Option<Self::Bounds>;
}

/// Center of uniform length or area, according to the shape.
///
/// The centroid of a concave polygon can lie outside its perimeter.
pub trait Centroid {
    /// Position in the coordinate space of the shape.
    type Point;
    /// Uses the midpoint for segments and boxes, including collapsed ones.
    fn centroid(&self) -> Self::Point;
}

macro_rules! vertices {
    ($s:ty,$p:ty,$b:ty,$vertices:ident) => {
        impl $crate::BoundingVolume for $s {
            type Bounds = $b;
            /// Encloses the shape's vertex set in a world-axis box when representable.
            fn bounding_volume(&self) -> Option<$b> {
                <$b>::from_points(self.$vertices().as_ref())
            }
        }
    };
    ($s:ty,$p:ty,$b:ty,$vertices:ident,$u:ty) => {
        $crate::traits::vertices!($s, $p, $b, $vertices);
        impl $crate::SupportMap for $s {
            type Point = $p;
            type Direction = $u;
            /// Selects an extreme vertex by projection onto the validated query direction.
            fn support_point(&self, d: $u) -> Option<$p> {
                let dir = d.into_inner().wide();
                self.$vertices().iter().copied().reduce(|a, b| {
                    if (b.wide() - a.wide()).dot(dir) > 0. {
                        b
                    } else {
                        a
                    }
                })
            }
        }
    };
}
pub(crate) use vertices;

/// Tests whether the whole operand belongs to a closed region.
///
/// Specify the operand in generic bounds: `Contains<Point2>` asks about a
/// position, while `Contains<Circle>` asks about the entire ball.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{Contains, Circle};
/// use vonk_math::Point2;
/// fn covers<S: Contains<Point2>>(s: &S) -> bool { s.contains_target(&Point2::ORIGIN) }
/// let ball = Circle::try_new(Point2::ORIGIN, 1.).ok_or("radius")?;
/// assert!(covers(&ball));
/// # Ok::<(), &'static str>(())
/// ```
pub trait Contains<Rhs: ?Sized> {
    /// Boundary contact is allowed.
    fn contains_target(&self, rhs: &Rhs) -> bool;
}

/// Tests for a nonempty intersection, including tangency.
///
/// Use this predicate when a contact position is unnecessary. A crossing
/// outside the representable coordinate range still counts as a hit, even
/// when [`Intersection::intersection_with`] returns `None`.
pub trait Intersects<Rhs: ?Sized> {
    /// Contact counts even if its coordinates exceed the output range.
    fn intersects_with(&self, rhs: &Rhs) -> bool;
}

/// Computes the entire shared geometry of two operands.
///
/// Intervals and axis-aligned boxes return their closed overlap. See
/// [`crate::LineIntersection`], [`crate::SegmentIntersection`],
/// [`crate::RayPlaneIntersection`] and [`crate::PlaneIntersection`] for
/// pairs that can share more than a single point or line.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{Intersection, Intersects, LineSegment2, SegmentIntersection};
/// use vonk_math::Point2;
///
/// let p = |x| Point2::new(x, 0.0);
/// let a = LineSegment2::try_new(p(0.0), p(3.0)).ok_or("first segment")?;
/// let b = LineSegment2::try_new(p(2.0), p(4.0)).ok_or("second segment")?;
/// assert!(a.intersects_with(&b));
/// assert_eq!(a.intersection(b), None); // The shared point is not unique.
/// let Some(SegmentIntersection::Segment(span)) = a.intersection_with(&b) else {
///     return Err("expected overlap");
/// };
/// assert_eq!(span.length(), 1.0);
/// # Ok::<(), &'static str>(())
/// ```
pub trait Intersection<Rhs: ?Sized> {
    /// A pair may admit multiple forms of contact.
    type Output;
    /// Returns `None` for an empty or unrepresentable result.
    fn intersection_with(&self, rhs: &Rhs) -> Option<Self::Output>;
}

/// Projects a point onto a surface or filled region.
pub trait ClosestPoint {
    /// Position in the coordinate space of the shape.
    type Point;
    /// Interior points of a filled region project to themselves.
    fn closest_point(&self, point: Self::Point) -> Self::Point;
}

/// Minimum Euclidean separation between two operands.
///
/// For a point inside a solid this gives zero. Use [`SignedDistance`] to
/// measure how far the point lies below the boundary.
pub trait Distance<Rhs: ?Sized> {
    /// Returns zero for contact or overlap. Large distances can overflow.
    fn distance_to(&self, rhs: &Rhs) -> Scalar;
}

/// Oriented distance to a boundary.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{Distance, SignedDistance, Circle};
/// use vonk_math::Point2;
///
/// let ball = Circle::try_new(Point2::ORIGIN, 2.0).ok_or("radius")?;
/// let p = Point2::new(0.0, 1.0);
/// assert_eq!(ball.distance_to(&p), 0.0);
/// assert_eq!(ball.signed_distance(p), -1.0);
/// # Ok::<(), &'static str>(())
/// ```
pub trait SignedDistance {
    /// Position in the coordinate space of the shape.
    type Point;
    /// Negative inside a filled region, zero on its boundary.
    fn signed_distance(&self, point: Self::Point) -> Scalar;
}

/// First forward ray hit in world units.
///
/// Use [`crate::Ray2::at`] to recover the hit point.
/// For translation over a finite displacement, see [`ShapeCast`].
///
/// # Examples
///
/// ```
/// use vonk_math::{Point2, Vector2};
/// use vonk_geometry::{Ray2, RayCast, Circle};
///
/// let ray = Ray2::try_new(Point2::ORIGIN, 4.0 * Vector2::X).ok_or("direction")?;
/// let ball = Circle::try_new(Point2::new(5.0, 0.0), 1.0).ok_or("radius")?;
/// let distance = ball.ray_cast(ray).ok_or("miss")?;
/// assert_eq!(distance, 4.0);
/// assert_eq!(ray.at(distance), Some(Point2::new(4.0, 0.0)));
/// # Ok::<(), &'static str>(())
/// ```
pub trait RayCast {
    /// Ray with a normalized direction in the shape's dimension.
    type Ray;
    /// Returns zero when the ray starts in a filled region.
    ///
    /// Returns `None` for misses or unrepresentable distances.
    fn ray_cast(&self, ray: Self::Ray) -> Option<Scalar>;
}

/// Applies a spatial map while preserving the original operand.
///
/// # Examples
///
/// A rigid motion can rotate an axis-aligned box. The result retains that
/// orientation. Request its [`BoundingVolume`] for axis-aligned bounds.
///
/// ```
/// use vonk_geometry::{Aabb2, BoundingVolume, Obb2, Transformable};
/// use vonk_math::{Isometry2, Point2, Rotation2, Vector2};
///
/// let rect = Aabb2::try_new(Point2::ORIGIN, Point2::new(2.0, 4.0)).ok_or("box")?;
/// let pose = Isometry2::new(Vector2::X, Rotation2::IDENTITY);
/// let moved: Obb2 = rect.try_transform(&pose).ok_or("invalid pose")?;
/// let bounds = moved.bounding_volume().ok_or("overflow")?;
/// assert_eq!(bounds.min(), Point2::new(1.0, 0.0));
/// # Ok::<(), &'static str>(())
/// ```
pub trait Transformable<T> {
    /// The representation can change, for example from an AABB to an OBB.
    type Output;
    /// Rejects overflow and geometry invalidated by rounding.
    fn try_transform(&self, transform: &T) -> Option<Self::Output>;
}

macro_rules! adapt {
    (copy $s:ident) => {*$s};
    (borrow $s:ident) => {$s};
    ($mode:ident $shape:ty, $($op:ident($($arg:ty),*)),+ $(,)?) => {
        $( $crate::traits::adapt!(@ $mode $shape, $op($($arg),*)); )+
    };
    (@ $mode:ident $shape:ty, point($p:ty)) => {
        impl $crate::ClosestPoint for $shape {
            type Point = $p;
            /// Uses the concrete shape's closest-point convention, including finite-domain boundaries.
            fn closest_point(&self, p: $p) -> $p {
                Self::closest_point($crate::traits::adapt!($mode self), p)
            }
        }
        $crate::traits::adapt!(@ $mode $shape, distance($p));
    };
    (@ $mode:ident $shape:ty, distance($p:ty)) => {
        impl $crate::Distance<$p> for $shape {
            /// Uses the shape's point-distance convention through the common query interface.
            fn distance_to(&self, p: &$p) -> f32 {
                Self::distance($crate::traits::adapt!($mode self), *p)
            }
        }
    };
    (@ $mode:ident $shape:ty, contains($p:ty)) => {
        impl $crate::Contains<$p> for $shape {
            /// Uses the concrete shape's boundary inclusion rule.
            fn contains_target(&self, p: &$p) -> bool {
                Self::contains($crate::traits::adapt!($mode self), *p)
            }
        }
    };
    (@ $mode:ident $shape:ty, sweep($v:ty)) => {
        impl $crate::ShapeCast<Self> for $shape {
            type Vector = $v;
            fn shape_cast(&self, rhs: &Self, displacement: $v) -> Option<vonk_math::UnitInterval> {
                let time = self.shape_cast_f64(rhs, displacement.to_array().map(f64::from))?;
                vonk_math::UnitInterval::try_new(time as f32)
            }
        }
    };
    (@ $mode:ident $shape:ty, cast($r:ty)) => {
        impl $crate::RayCast for $shape {
            type Ray = $r;
            /// Returns the concrete shape's first representable forward ray hit.
            fn ray_cast(&self, r: $r) -> Option<f32> {
                Self::ray_intersection($crate::traits::adapt!($mode self), r)
            }
        }
    };
    (@ $mode:ident $shape:ty, pose($t:ty, $o:ty)) => {
        impl $crate::Transformable<$t> for $shape {
            type Output = $o;
            /// Preserves the concrete transformation's failure on unrepresentable output.
            fn try_transform(&self, t: &$t) -> Option<$o> {
                Self::transformed($crate::traits::adapt!($mode self), *t)
            }
        }
    };
    (@ $mode:ident $shape:ty, intersects()) => {
        impl $crate::Intersects<Self> for $shape {
            /// Uses the closed intersection predicate of the concrete shape.
            fn intersects_with(&self, rhs: &Self) -> bool {
                Self::intersects(*self, *rhs)
            }
        }
    };
}
pub(crate) use adapt;

mod points {
    use crate::{Aabb2, BoundingVolume, Centroid, SupportMap, Transformable};
    use vonk_math::{Isometry2, Point2, UnitVector2};

    macro_rules! point_capabilities {
    ($p:ty,$t:ty,$b:ty,$u:ty) => {
        crate::traits::adapt!(copy $p, distance($p));
        impl Centroid for $p {
            type Point = Self;
            /// A point's entire mass is located at its own position.
            fn centroid(&self) -> Self {
                *self
            }
        }
        impl BoundingVolume for $p {
            type Bounds = $b;
            /// Returns a zero-extent box for a finite point.
            fn bounding_volume(&self) -> Option<$b> {
                <$b>::try_new(*self, *self)
            }
        }
        impl SupportMap for $p {
            type Point = Self;
            type Direction = $u;
            /// Returns the finite point itself in every support direction.
            fn support_point(&self, _: $u) -> Option<Self> {
                self.to_vector().is_finite().then_some(*self)
            }
        }
        impl Transformable<$t> for $p {
            type Output = Self;
            /// Applies the map as a position and rejects nonfinite output coordinates.
            fn try_transform(&self, t: &$t) -> Option<Self> {
                let p = *t * *self;
                p.to_vector().is_finite().then_some(p)
            }
        }
    };
}
    point_capabilities!(Point2, Isometry2, Aabb2, UnitVector2);
}

mod numbers {
    use crate::{Centroid, ClosestPoint, Contains, Distance, Intersection, Intersects};
    use vonk_math::Interval;

    impl Contains<Self> for Interval {
        /// Includes an interval when both closed endpoints are inside.
        fn contains_target(&self, rhs: &Self) -> bool {
            self.bounds()[0] <= rhs.bounds()[0] && rhs.bounds()[1] <= self.bounds()[1]
        }
    }
    impl Intersects<Self> for Interval {
        /// Includes contact at a single common interval endpoint.
        fn intersects_with(&self, rhs: &Self) -> bool {
            self.intersection(*rhs).is_some()
        }
    }
    impl Distance<Self> for Interval {
        /// Returns the gap between disjoint intervals or zero for overlap.
        fn distance_to(&self, rhs: &Self) -> f32 {
            let lo = self.bounds()[0].max(rhs.bounds()[0]);
            let hi = self.bounds()[1].min(rhs.bounds()[1]);
            (lo - hi).max(0.)
        }
    }
    impl Centroid for Interval {
        type Point = f32;
        /// Returns the midpoint without adding the endpoints in single precision.
        fn centroid(&self) -> f32 {
            ((f64::from(self.bounds()[0]) + f64::from(self.bounds()[1])) * 0.5) as f32
        }
    }
    crate::traits::adapt!(copy Interval, contains(f32));
    impl ClosestPoint for Interval {
        type Point = f32;
        /// Clamps the scalar query to the closed interval endpoints.
        fn closest_point(&self, p: f32) -> f32 {
            self.clamp(p)
        }
    }
    impl Distance<f32> for Interval {
        /// Returns zero within the interval and distance to the nearer endpoint outside.
        fn distance_to(&self, p: &f32) -> f32 {
            (*p - self.clamp(*p)).abs()
        }
    }
    impl Intersection<Self> for Interval {
        type Output = Self;
        /// Returns the common closed interval, including a singleton at contact.
        fn intersection_with(&self, rhs: &Self) -> Option<Self> {
            self.intersection(*rhs)
        }
    }
}

mod vectors {
    use vonk_math::Vector2;

    crate::traits::adapt!(copy Vector2,distance(Vector2));
}
