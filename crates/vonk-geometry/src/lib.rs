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
//! A visibility test on an axis-aligned bounding box can
//! use `intersects_ray` even when the hit distance would exceed the
//! representable range of `ray_intersection`.
//!
//! ```
//! use vonk_math::{Point3, Vector3};
//! use vonk_geometry::{Ray3, Sphere};
//! let ray = Ray3::try_new(Point3::ORIGIN, -Vector3::Z).ok_or("direction")?;
//! let ball = Sphere::try_new(Point3::new(0., 0., -5.), 2.).ok_or("radius")?;
//! let distance = ball.ray_intersection(ray).ok_or("miss")?;
//! assert_eq!(ray.at(distance), Some(Point3::new(0., 0., -3.)));
//! # Ok::<(), &'static str>(())
//! ```
//!
//! ## Choosing a query
//!
//! - [`Contains`] tests the entire operand. [`Intersects`] tests for any
//!   contact. [`Intersection`] also constructs the shared geometry.
//! - [`ClosestPoint`] and [`Distance`] treat a [`TriangleMesh`] as a surface
//!   and a [`ConvexPolyhedron`] as a filled solid. [`SignedDistance`] measures
//!   depth inside a solid or position relative to an oriented plane.
//! - [`RayCast`] returns a distance. [`ShapeCast`] returns a fraction of a
//!   displacement. Both include first contact at the start of the motion.
//! - [`BoundingVolume`] encloses a shape in an axis-aligned box.
//!   [`SupportMap`] finds an extreme point along a unit direction.
//!   [`Transformable`] can change the shape's representation.
//! - [`Centroid`], [`SurfaceArea`] and [`Volume`] describe geometry with
//!   uniform density. [`SampleSurface`] and [`SampleInterior`] map supplied
//!   unit coordinates to points on the boundary or in the region.
//!
//! # Geometry algorithms
//!
//! Choose the output dimension you need. [`delaunay2`] returns an empty
//! list when the sites lie on a line. Constructing a closed 3D hull with
//! [`ConvexPolyhedron::try_from_points`] requires points spanning a volume.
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
//! For a three-dimensional ray, use `dda3` even if one axis is stationary:
//!
//! ```
//! use vonk_geometry::{dda3, Ray3};
//! use vonk_math::{Point3, Vector3};
//! let ray = Ray3::try_new(Point3::ORIGIN, Vector3::X).ok_or("direction")?;
//! assert_eq!(dda3(ray, [3, 2, 1])?.count(), 3);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```compile_fail,E0308
//! use vonk_geometry::{dda2, Ray3};
//! use vonk_math::{Point3, Vector3};
//! let ray = Ray3::try_new(Point3::ORIGIN, Vector3::X).unwrap();
//! let _ = dda2(ray, [3, 2]);
//! ```
//!
//! ```
//! use vonk_math::prelude::*;
//! use vonk_geometry::simplify_polyline3;
//! let samples = [Point3::ORIGIN, Point3::new(1., 0., 0.)];
//! assert_eq!(simplify_polyline3(&samples, 0.)?, [0, 1]);
//! # Ok::<(), vonk_geometry::GeometryError>(())
//! ```
//!
//! ```
//! use vonk_math::Point2;
//! use vonk_geometry::simplify_polyline2;
//! assert_eq!(simplify_polyline2(&[Point2::ORIGIN], 0.)?, [0]);
//! # Ok::<(), vonk_geometry::GeometryError>(())
//! ```
//!
//! ```compile_fail,E0308
//! use vonk_math::Point2;
//! use vonk_geometry::simplify_polyline3;
//! let _ = simplify_polyline3(&[Point2::ORIGIN], 0.);
//! ```
//!
//! # Generic queries
//!
//! A generic query can borrow either a small shape or a mesh. Specify the
//! point type on each trait so that all operations use the same dimension:
//!
//! ```
//! use vonk_geometry::{ClosestPoint, Distance, Sphere};
//! use vonk_math::{Point3, Scalar};
//!
//! fn nearest<S>(shape: &S, p: Point3) -> (Point3, Scalar)
//! where
//!     S: ClosestPoint<Point = Point3> + Distance<Point3>,
//! {
//!     (shape.closest_point(p), shape.distance_to(&p))
//! }
//!
//! let ball = Sphere::try_new(Point3::ORIGIN, 2.0).ok_or("invalid ball")?;
//! let query = Point3::new(5.0, 0.0, 0.0);
//! assert_eq!(nearest(&ball, query), (Point3::new(2.0, 0.0, 0.0), 3.0));
//! # Ok::<(), &'static str>(())
//! ```

mod algorithms;
mod bounds;
mod contours;
mod faces;
mod hulls;
mod meshes;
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
pub use bounds::{Aabb2, Aabb3, Frustum, Obb2, Obb3, Rectangle};
pub use contours::{marching_cubes, marching_squares};
pub use faces::{Quad2, Quad3, Triangle2, Triangle3};
pub use meshes::{ConvexPolyhedron, HeightField, TriangleMesh};
pub use paths::{Line2, Line3, LineSegment2, LineSegment3, Plane, Ray2, Ray3};
pub use paths::{LineIntersection, PlaneIntersection, RayPlaneIntersection, SegmentIntersection};
pub use paths::{simplify_polyline2, simplify_polyline3};
pub use polygons::{ConvexPolygon, Polygon};
pub use solids::{Capsule2, Capsule3, Circle, Cone, Cylinder, Ellipse, Ellipsoid, Sphere};
pub use subdivisions::{delaunay2, voronoi2};
pub use traits::{
    BoundingVolume, Centroid, ClosestPoint, Contains, Distance, Intersection, Intersects, RayCast,
    SampleInterior, SampleSurface, ShapeCast, SignedDistance, SupportMap, SurfaceArea,
    Transformable, Volume,
};
pub use traversal::{bresenham, dda2, dda3};
