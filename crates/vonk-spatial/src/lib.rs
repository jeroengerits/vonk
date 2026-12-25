//! Grid storage and spatial indexes in two dimensions.
//!
//! # Choosing an index
//!
//! Use [`AabbQuery`] for code that searches multiple index types. Require
//! [`MutableSpatialIndex`] when the same code also manages object bounds.
//!
//! - For fixed points, [`KdTree`] finds nearest neighbors and points in a radius.
//! - For fixed boxes, [`Bvh`] finds overlap and ray candidates.
//! - For moving boxes, [`DynamicAabbTree`] tracks overlapping pairs.
//!   [`SpatialHash`] groups nearby boxes in uniform cells, while [`RTree`]
//!   accepts boxes of varying sizes without a fixed root region.
//! - For values addressed by cell, use [`Grid2`] or [`SparseGrid`].
//!
//! # Querying by ID
//!
//! Object indexes copy points or boxes. IDs refer back to data held
//! by the caller. A ray candidate still needs a shape intersection test.
//!
//! ```
//! use vonk_math::prelude::*;
//! use vonk_geometry::{Aabb2, Ray2};
//! use vonk_spatial::{Bvh, KdTree};
//! let p = Point2::ORIGIN;
//! let bounds = Aabb2::try_new(p, p + Vector2::ONE).ok_or("bounds")?;
//! let index = Bvh::<2>::try_new(&[(17, bounds)])?;
//! let ray = Ray2::try_new(p, Vector2::X).ok_or("ray")?;
//! assert_eq!(index.ray_candidates(ray), [17]);
//! assert_eq!(KdTree::<2>::try_new(&[(17, p)])?.nearest(p)?, Some(17));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Index types require `D = 2`.
//!
//! ```compile_fail,E0277
//! let _: Option<vonk_spatial::Bvh<3>> = None;
//! ```

mod bvh;
mod dynamic_aabb_tree;
mod grids;
mod kd_tree;
mod r_tree;
mod region_trees;
mod spatial;
mod spatial_hash;
mod sweep_and_prune;

pub use bvh::Bvh;
pub use dynamic_aabb_tree::DynamicAabbTree;
pub use grids::{Grid2, SparseGrid};
pub use kd_tree::KdTree;
pub use r_tree::RTree;
pub use region_trees::QuadTree;
pub use spatial::{AabbQuery, MutableSpatialIndex, SpatialError};
pub use spatial_hash::SpatialHash;
pub use sweep_and_prune::SweepAndPrune;
