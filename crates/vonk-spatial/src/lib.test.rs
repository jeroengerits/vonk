//! Consumer imports exercise the prelude separately from explicit crate-root
//! imports so that re-export changes are visible at the public boundary.
//!
//! The nearest-hit check includes a box whose triangle misses the ray. A
//! candidate list alone cannot determine the visible face.

use vonk_math::prelude::*;

/// Uses a mesh ray query to distinguish candidate boxes from intersected triangles.
#[test]
fn nearest_mesh_hit_filters_box_only_candidates() {
    use vonk_geometry::{BoundingVolume, Ray3, TriangleMesh};
    use vonk_spatial::Bvh;

    let mesh = TriangleMesh::try_new(
        vec![
            Point3::ORIGIN,
            Point3::new(2., 0., 0.),
            Point3::new(0., 2., 0.),
            Point3::new(0., 0., -3.),
            Point3::new(4., 0., -3.),
            Point3::new(0., 4., -3.),
            Point3::new(0., 0., -1.),
            Point3::new(4., 0., -1.),
            Point3::new(0., 4., -1.),
        ],
        vec![[0, 1, 2], [3, 4, 5], [6, 7, 8]],
    )
    .unwrap();
    let ray = Ray3::try_new(Point3::new(1.5, 1.5, 1.), -Vector3::Z).unwrap();
    let triangle = |id| mesh.triangle(usize::try_from(id).unwrap()).unwrap();
    let entries = [0_u64, 1, 2].map(|id| (id, triangle(id).bounding_volume().unwrap()));
    let index = Bvh::<3>::try_new(&entries).unwrap();
    let mut candidates = index.ray_candidates(ray);
    candidates.sort_unstable();
    assert_eq!(candidates, [0, 1, 2]);
    assert_eq!(triangle(0).ray_intersection(ray), None);
    let nearest = candidates
        .into_iter()
        .filter_map(|id| triangle(id).ray_intersection(ray))
        .min_by(f32::total_cmp);
    let direct = (0..mesh.indices().len())
        .filter_map(|i| mesh.triangle(i).unwrap().ray_intersection(ray))
        .min_by(f32::total_cmp);
    assert_eq!(direct, Some(2.));
    assert_eq!(nearest, direct);
}

/// Combines spatial root exports with the public point and vector prelude.
#[test]
fn spatial_exports_accept_prelude_points() -> Result<(), vonk_spatial::SpatialError> {
    use vonk_geometry::{Aabb2, Aabb3};
    use vonk_spatial::{
        BspNode, BspTree, Bvh, DynamicAabbTree, Grid2, Grid3, KdTree, Octree, QuadTree, RTree,
        SparseGrid, SparseVoxelOctree, SpatialHash, VoxelGrid,
    };
    let a = Point2::ORIGIN;
    let b = Point3::ORIGIN;
    let root2 = Aabb2::try_new(a, a + Vector2::ONE).unwrap();
    let root3 = Aabb3::try_new(b, b + Vector3::ONE).unwrap();
    assert_eq!(Grid2::try_new([1; 2], a, 1., vec![1])?.get([0; 2])?, &1);
    assert_eq!(Grid3::try_new([1; 3], b, 1., vec![2])?.get([0; 3])?, &2);
    assert_eq!(SparseGrid::<u8, 2>::try_new(a, 1.)?.get([0; 2]), None);
    assert!(SpatialHash::<3>::try_new(b, 1.)?.is_empty());
    assert!(QuadTree::try_new(root2, 1, 2)?.is_empty());
    assert!(Octree::try_new(root3, 1, 2)?.is_empty());
    assert_eq!(KdTree::<2>::try_new(&[(5, a)])?.nearest(a)?, Some(5));
    assert!(Bvh::<3>::try_new(&[])?.is_empty());
    assert_eq!(BspTree::try_new(&[], &[BspNode::Leaf(3)])?.locate(b)?, 3);
    assert!(DynamicAabbTree::<2>::try_new(0.)?.is_empty());
    assert!(RTree::<3>::new().is_empty());
    assert_eq!(VoxelGrid::<u8>::try_new([1; 3])?.get([0; 3])?, None);
    assert_eq!(SparseVoxelOctree::<u8>::try_new(0)?.get([0; 3])?, None);
    Ok(())
}
