//! Grid storage and spatial indexes for two and three dimensions.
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
//! - For values addressed by cell, use [`Grid2`], [`Grid3`] or [`SparseGrid`].
//!
//! # Querying by ID
//!
//! Object indexes copy points or boxes. IDs refer back to data held
//! by the caller. A ray candidate still needs a shape intersection test.
//!
//! Use a bounding box query to narrow the search, then test the candidate
//! shapes. Two disjoint shapes can have overlapping bounds.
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
//! Only two and three dimensions have constructors. Points, boxes and rays
//! must all match the dimension selected by the index.
//!
//! ```
//! let p = vonk_math::Point3::ORIGIN;
//! let b = vonk_geometry::Aabb3::try_new(p, p).ok_or("bounds")?;
//! let ray = vonk_geometry::Ray3::try_new(p, vonk_math::Vector3::Z).ok_or("direction")?;
//! assert_eq!(vonk_spatial::Bvh::<3>::try_new(&[(0, b)])?.ray_candidates(ray), [0]);
//! assert_eq!(vonk_spatial::KdTree::<3>::try_new(&[(0, p)])?.nearest(p)?, Some(0));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```compile_fail,E0599
//! let _ = vonk_spatial::Bvh::<4>::try_new(&[]);
//! ```
//! ```compile_fail,E0308
//! let _ = vonk_spatial::KdTree::<2>::try_new(&[(0, vonk_math::Point3::ORIGIN)]);
//! ```
//! ```compile_fail,E0308
//! let b = vonk_geometry::Aabb3::try_new(vonk_math::Point3::ORIGIN, vonk_math::Point3::ORIGIN).unwrap();
//! let _ = vonk_spatial::Bvh::<2>::try_new(&[(0, b)]);
//! ```
//! ```compile_fail,E0308
//! let ray = vonk_geometry::Ray3::try_new(vonk_math::Point3::ORIGIN, vonk_math::Vector3::Z).unwrap();
//! vonk_spatial::Bvh::<2>::try_new(&[]).unwrap().ray_candidates(ray);
//! ```

mod bsp_tree;
mod bvh;
mod dynamic_aabb_tree;
mod grids;
mod kd_tree;
mod r_tree;
mod region_trees;
mod spatial;
mod spatial_hash;
mod sweep_and_prune;
mod voxels;

pub use bsp_tree::{BspNode, BspTree};
pub use bvh::Bvh;
pub use dynamic_aabb_tree::DynamicAabbTree;
pub use grids::{Grid2, Grid3, SparseGrid};
pub use kd_tree::KdTree;
pub use r_tree::RTree;
pub use region_trees::{Octree, QuadTree};
pub use spatial::{AabbQuery, MutableSpatialIndex, SpatialError};
pub use spatial_hash::SpatialHash;
pub use sweep_and_prune::SweepAndPrune;
pub use voxels::{SparseVoxelOctree, VoxelGrid};
