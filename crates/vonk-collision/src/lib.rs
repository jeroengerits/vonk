//! Convex collision queries in world space.
//!
//! ```
//! use vonk_collision::Query;
//! use vonk_geometry::Circle;
//! use vonk_math::{Point2, Vector2};
//!
//! let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
//! let b = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
//! let q = Query::default();
//! let (left, right) = q.distance(&a, &b)?.try_points()?;
//! assert_eq!(right - left, Vector2::new(2., 0.));
//! let hit = q.shape_cast_vector(&a, Vector2::new(4., 0.), &b)?;
//! assert_eq!(hit.map(|h| h.fraction), Some(0.5));
//! # Ok::<(), vonk_collision::CollisionError>(())
//! ```

mod advancement;
mod clipping;
mod epa;
mod gjk;
mod manifold;
mod math64;
mod minkowski;
mod query;
mod sat;
mod shapes;
mod toi;

pub use query::{
    ClosestPoints, CollisionError, CollisionPair, ContactManifold, ContactPoint,
    IntersectionResult, Penetration, Query, RayHit, ShapeHit, TimeOfImpact,
};
pub use shapes::{CollisionRay, Shape};
