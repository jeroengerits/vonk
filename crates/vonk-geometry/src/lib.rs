//! Shapes, geometric queries and algorithms on `vonk_math` points and vectors.
//!
//! # Shape queries
//!
//! Import [`prelude`] alongside `vonk_math::prelude` for common query methods.
//! Import concrete shapes and algorithms from the crate root.
//!
//! | Task | Trait |
//! |---|---|
//! | Check containment or overlap | [`Contains`], [`Intersects`] |
//! | Compute intersection geometry | [`Intersection`] |
//! | Find the nearest point or gap | [`ClosestPoint`], [`Distance`] |
//! | Distinguish inside from outside | [`SignedDistance`] |
//! | Trace a ray or sweep a supported pair | [`RayCast`], [`ShapeCast`] |
//! | Enclose or transform a shape | [`BoundingVolume`], [`Transformable`] |
//!
//! [`ShapeCast`] returns a first-contact fraction for supported pairs.
//! Use `vonk_collision::Query` for mixed convex pairs, contact details or two moving bodies.
//!
//! Lines and rays use distances along a normalized direction. Segments use
//! fractions from zero to one. Filled shapes include their boundaries. A ray
//! starting inside a solid hits at distance zero. Shape constructors check
//! coordinates and dimensions. Scalar measures can overflow to infinity.
//!
//! ```
//! use vonk_math::{Point2, Vector2};
//! use vonk_geometry::{Ray2, Circle};
//! let ray = Ray2::try_new(Point2::ORIGIN, -Vector2::Y).ok_or("direction")?;
//! let ball = Circle::try_new(Point2::new(0., -5.), 2.).ok_or("radius")?;
//! let distance = ball.ray_intersection(ray).ok_or("miss")?;
//! assert_eq!(ray.at(distance), Some(Point2::new(0., -3.)));
//! # Ok::<(), &'static str>(())
//! ```
//!
//! ## Choosing a query
//!
//! - [`Contains`] tests the entire operand. [`Intersects`] tests for any
//!   contact. [`Intersection`] also constructs the shared geometry.
//! - [`SignedDistance`] measures depth inside a filled region.
//! - [`RayCast`] returns a distance. [`ShapeCast`] returns a fraction of a
//!   displacement. Both include first contact at the start of the motion.
//! - [`BoundingVolume`] encloses a shape in an axis-aligned box.
//!   [`SupportMap`] finds an extreme point along a unit direction.
//!   [`Transformable`] can change the shape's representation.
//! - [`Centroid`] locates the center of a shape with
//!   uniform density. [`SampleSurface`] and [`SampleInterior`] map supplied
//!   unit coordinates to points on the boundary or in the region.
//!
//! # Geometry algorithms
//!
//! [`delaunay2`] returns an empty list when the sites lie on a line.
//!
//! ```
//! use vonk_geometry::delaunay2;
//! use vonk_math::Point2;
//!
//! let sites = [Point2::ORIGIN, Point2::new(1., 0.), Point2::new(2., 0.)];
//! assert!(delaunay2(&sites)?.is_empty());
//! # Ok::<(), vonk_geometry::GeometryError>(())
//! ```
//!
//! A raster line samples pixel centers. A grid ray visits every cell
//! occupied over a positive distance. Import these operations explicitly:
//!
//! ```
//! use vonk_math::prelude::*;
//! use vonk_geometry::{Ray2, dda2, bresenham};
//! let ray = Ray2::try_new(Point2::new(0.5, 0.5), Vector2::new(2., 1.)).ok_or("ray")?;
//! assert_eq!(dda2(ray, [3, 2])?.count(), 4);
//! assert_eq!(bresenham([0, 0], [2, 1]).count(), 3);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```
//! use vonk_math::Point2;
//! use vonk_geometry::simplify_polyline2;
//! assert_eq!(simplify_polyline2(&[Point2::ORIGIN], 0.)?, [0]);
//! # Ok::<(), vonk_geometry::GeometryError>(())
//! ```
//!
//! # Generic queries
//!
//! A generic query can borrow a small shape or a polygon. Specify the
//! point type on each trait:
//!
//! ```
//! use vonk_geometry::{ClosestPoint, Distance, Circle};
//! use vonk_math::{Point2, Scalar};
//!
//! fn nearest<S>(shape: &S, p: Point2) -> (Point2, Scalar)
//! where
//!     S: ClosestPoint<Point = Point2> + Distance<Point2>,
//! {
//!     (shape.closest_point(p), shape.distance_to(&p))
//! }
//!
//! let ball = Circle::try_new(Point2::ORIGIN, 2.0).ok_or("invalid ball")?;
//! let query = Point2::new(5.0, 0.0);
//! assert_eq!(nearest(&ball, query), (Point2::new(2.0, 0.0), 3.0));
//! # Ok::<(), &'static str>(())
//! ```

mod algorithms;
mod bounds;
mod contours;
mod faces;
mod paths;
mod polygons;
mod solids;
mod subdivisions;
mod traits;
mod traversal;

pub use algorithms::GeometryError;

/// Common query traits, including implementations on math types.
///
/// ```
/// use vonk_geometry::prelude::*;
/// use vonk_math::Interval;
/// let range = Interval::try_new(1., 3.).ok_or("invalid interval")?;
/// assert_eq!(range.distance_to(&5.), 2.);
/// # Ok::<(), &'static str>(())
/// ```
pub mod prelude {
    pub use crate::{
        BoundingVolume, ClosestPoint, Contains, Distance, Intersection, Intersects, RayCast,
        ShapeCast, SignedDistance, Transformable,
    };
}
pub use bounds::{Aabb2, Obb2, Rectangle};
pub use contours::marching_squares;
pub use faces::{Quad2, Triangle2};
pub use paths::simplify_polyline2;
pub use paths::{Line2, LineSegment2, Ray2};
pub use paths::{LineIntersection, SegmentIntersection};
pub use polygons::{ConvexPolygon, Polygon};
pub use solids::{Capsule2, Circle, Ellipse};
pub use subdivisions::{delaunay2, voronoi2};
pub use traits::{
    BoundingVolume, Centroid, ClosestPoint, Contains, Distance, Intersection, Intersects, RayCast,
    SampleInterior, SampleSurface, ShapeCast, SignedDistance, SupportMap, Transformable,
};
pub use traversal::{bresenham, dda2};
