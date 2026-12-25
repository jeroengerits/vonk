//! Consumer imports exercise the prelude separately from explicit crate-root
//! imports so that re-export changes are visible at the public boundary.
use vonk_math::prelude::*;

/// Combines spatial root exports with the public point and vector prelude.
#[test]
fn spatial_exports_accept_prelude_points() -> Result<(), vonk_spatial::SpatialError> {
    use vonk_geometry::Aabb2;
    use vonk_spatial::{
        Bvh, DynamicAabbTree, Grid2, KdTree, QuadTree, RTree, SparseGrid, SpatialHash,
    };
    let a = Point2::ORIGIN;
    let root = Aabb2::try_new(a, a + Vector2::ONE).unwrap();
    assert_eq!(Grid2::try_new([1; 2], a, 1., vec![1])?.get([0; 2])?, &1);
    assert_eq!(SparseGrid::<u8, 2>::try_new(a, 1.)?.get([0; 2]), None);
    assert!(SpatialHash::<2>::try_new(a, 1.)?.is_empty());
    assert!(QuadTree::try_new(root, 1, 2)?.is_empty());
    assert_eq!(KdTree::<2>::try_new(&[(5, a)])?.nearest(a)?, Some(5));
    assert!(Bvh::<2>::try_new(&[])?.is_empty());
    assert!(DynamicAabbTree::<2>::try_new(0.)?.is_empty());
    assert!(RTree::<2>::new().is_empty());
    Ok(())
}
