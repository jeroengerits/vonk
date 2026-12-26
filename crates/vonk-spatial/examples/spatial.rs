//! Use a static BVH to narrow a mesh ray query to candidate faces.
//!
//! Face indices serve as stable IDs for the lifetime of the mesh. Rebuild the
//! hierarchy if the vertices or face ordering change. Compare candidate hits by
//! distance because a box can intersect a ray that misses the enclosed
//! triangle.

use vonk_geometry::{BoundingVolume, Ray3, TriangleMesh};
use vonk_math::{Point3, Scalar, Vector3};
use vonk_spatial::{Bvh, SpatialError};

pub(crate) struct IndexedMesh<'a> {
    mesh: &'a TriangleMesh,
    faces: Bvh<3>,
}

impl<'a> IndexedMesh<'a> {
    /// Indexes triangle bounds using face indices as stable object IDs.
    pub(crate) fn try_new(mesh: &'a TriangleMesh) -> Result<Self, SpatialError> {
        let mut entries = Vec::with_capacity(mesh.indices().len());
        for index in 0..mesh.indices().len() {
            let face = mesh.triangle(index).ok_or(SpatialError::InvalidInput)?;
            let id = u64::try_from(index).map_err(|_| SpatialError::SizeOverflow)?;
            let bounds = face.bounding_volume().ok_or(SpatialError::OutOfDomain)?;
            entries.push((id, bounds));
        }
        Ok(Self {
            mesh,
            faces: Bvh::<3>::try_new(&entries)?,
        })
    }

    /// Returns the nearest triangle hit after refining the ray's box candidates.
    pub(crate) fn ray_intersection(&self, ray: Ray3) -> Result<Option<Scalar>, SpatialError> {
        let mut nearest: Option<Scalar> = None;
        for id in self.faces.ray_candidates(ray) {
            let index = usize::try_from(id).map_err(|_| SpatialError::SizeOverflow)?;
            let face = self.mesh.triangle(index).ok_or(SpatialError::MissingId)?;
            if let Some(distance) = face.ray_intersection(ray) {
                nearest = Some(nearest.map_or(distance, |best| best.min(distance)));
            }
        }
        Ok(nearest)
    }
}

/// Exercises accelerated mesh picking on known hits and misses.
pub(crate) fn main() -> Result<(), SpatialError> {
    let mesh = TriangleMesh::try_new(
        vec![
            Point3::new(0., 0., -2.),
            Point3::new(2., 0., -2.),
            Point3::new(0., 2., -2.),
            Point3::ORIGIN,
            Point3::new(2., 0., 0.),
            Point3::new(0., 2., 0.),
        ],
        vec![[0, 1, 2], [3, 4, 5]],
    )
    .ok_or(SpatialError::InvalidInput)?;
    let indexed = IndexedMesh::try_new(&mesh)?;
    for (x, expected) in [(0.5, Some(1.)), (1., Some(1.)), (1.5, None), (3., None)] {
        let ray =
            Ray3::try_new(Point3::new(x, x, 1.), -Vector3::Z).ok_or(SpatialError::InvalidInput)?;
        assert_eq!(indexed.ray_intersection(ray)?, expected);
        assert_eq!(mesh.ray_intersection(ray), expected);
    }
    Ok(())
}
