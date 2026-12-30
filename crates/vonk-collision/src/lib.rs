//! Convex collision queries in world space.
//!
//! Use `Query::distance` for the current gap and `Query::shape_cast_vector` to
//! test a proposed displacement. A cast fraction scales that displacement;
//! multiply by the step duration to get elapsed time.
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
    IntersectionResult, Penetration, Query as SpatialQuery, RayHit, ShapeHit, TimeOfImpact,
};
pub use shapes::{CollisionRay, Shape};

/// Planar query settings. Use [`SpatialQuery`] for three-dimensional shapes.
#[derive(Debug, Clone, Copy)]
pub struct Query {
    /// Minimum distance tolerance in world units.
    pub absolute: f64,
    /// Additional tolerance per unit of shape extent.
    pub relative: f64,
    /// Fractional tolerance for simultaneous impacts.
    pub time_tolerance: f64,
    /// Maximum steps per iterative algorithm.
    pub max_iterations: usize,
}

impl Default for Query {
    fn default() -> Self {
        let q = SpatialQuery::default();
        Self {
            absolute: q.absolute,
            relative: q.relative,
            time_tolerance: q.time_tolerance,
            max_iterations: q.max_iterations,
        }
    }
}

impl From<Query> for SpatialQuery {
    fn from(q: Query) -> Self {
        Self {
            absolute: q.absolute,
            relative: q.relative,
            time_tolerance: q.time_tolerance,
            max_iterations: q.max_iterations,
            ..Self::default()
        }
    }
}

use query::Result;

impl Query {
    /// Tests closed overlap, including contact.
    pub fn intersects(&self, a: &dyn Shape<2>, b: &dyn Shape<2>) -> Result<bool> {
        SpatialQuery::from(*self).intersects(a, b)
    }
    /// Reports overlap and its penetration witnesses.
    pub fn intersection(
        &self,
        a: &dyn Shape<2>,
        b: &dyn Shape<2>,
    ) -> Result<IntersectionResult<2>> {
        SpatialQuery::from(*self).intersection(a, b)
    }
    /// Finds the first forward hit on a shape.
    pub fn ray_cast<R: CollisionRay<2>>(
        &self,
        shape: &impl vonk_geometry::RayCast<Ray = R>,
        ray: R,
    ) -> Result<Option<RayHit<2>>> {
        SpatialQuery::from(*self).ray_cast(shape, ray)
    }
    /// Returns the minimum translation for the second shape when touching or overlapping.
    pub fn penetration(
        &self,
        a: &dyn Shape<2>,
        b: &dyn Shape<2>,
    ) -> Result<Option<Penetration<2>>> {
        SpatialQuery::from(*self).penetration(a, b)
    }
    /// Finds closest witnesses and their nonnegative separation.
    pub fn distance(&self, a: &dyn Shape<2>, b: &dyn Shape<2>) -> Result<ClosestPoints<2>> {
        SpatialQuery::from(*self).distance(a, b)
    }
    /// Returns contact points for a touching or overlapping pair.
    pub fn manifold(
        &self,
        a: &dyn Shape<2>,
        b: &dyn Shape<2>,
    ) -> Result<Option<ContactManifold<2>>> {
        SpatialQuery::from(*self).manifold(a, b)
    }
    /// Encloses a shape over its full linear displacement.
    pub fn swept_bounds2(&self, a: &dyn Shape<2>, d: [f64; 2]) -> Result<vonk_geometry::Aabb2> {
        SpatialQuery::from(*self).swept_bounds2(a, d)
    }
    /// Casts the first shape against a stationary second shape.
    pub fn shape_cast(
        &self,
        a: &dyn Shape<2>,
        d: [f64; 2],
        b: &dyn Shape<2>,
    ) -> Result<Option<ShapeHit<2>>> {
        SpatialQuery::from(*self).shape_cast(a, d, b)
    }
    /// Accepts a planar displacement in single precision.
    pub fn shape_cast_vector(
        &self,
        a: &dyn Shape<2>,
        displacement: impl Into<[f32; 2]>,
        b: &dyn Shape<2>,
    ) -> Result<Option<ShapeHit<2>>> {
        SpatialQuery::from(*self).shape_cast_vector(a, displacement, b)
    }
    /// Finds the first contact during two linear displacements.
    pub fn time_of_impact(
        &self,
        a: &dyn Shape<2>,
        da: [f64; 2],
        b: &dyn Shape<2>,
        db: [f64; 2],
    ) -> Result<Option<TimeOfImpact<2>>> {
        SpatialQuery::from(*self).time_of_impact(a, da, b, db)
    }
    /// Selects the earliest hit using pair IDs to break simultaneous ties.
    pub fn earliest_hit(
        &self,
        hits: impl IntoIterator<Item = (CollisionPair, TimeOfImpact<2>)>,
    ) -> Result<Option<(CollisionPair, TimeOfImpact<2>)>> {
        SpatialQuery::from(*self).earliest_hit(hits)
    }
    /// Selects the earliest successful impact, propagating candidate errors.
    pub fn first_impact(
        &self,
        candidates: impl IntoIterator<Item = (CollisionPair, Result<Option<TimeOfImpact<2>>>)>,
    ) -> Result<Option<(CollisionPair, TimeOfImpact<2>)>> {
        SpatialQuery::from(*self).first_impact(candidates)
    }
}
