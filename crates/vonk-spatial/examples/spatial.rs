//! Find the nearest triangle hit with a 2D BVH.
//!
//! Slice indices serve as stable IDs while the triangles are borrowed.
//! A ray can cross a bounding box without touching the triangle inside.

use vonk_geometry::{BoundingVolume, Ray2, Triangle2};
use vonk_math::{Point2, Scalar, Vector2};
use vonk_spatial::{Bvh, SpatialError};

pub(crate) struct IndexedTriangles<'a> {
    triangles: &'a [Triangle2],
    bounds: Bvh<2>,
}

impl<'a> IndexedTriangles<'a> {
    pub(crate) fn try_new(triangles: &'a [Triangle2]) -> Result<Self, SpatialError> {
        let mut entries = Vec::with_capacity(triangles.len());
        for (index, triangle) in triangles.iter().enumerate() {
            let id = u64::try_from(index).map_err(|_| SpatialError::SizeOverflow)?;
            let bounds = triangle
                .bounding_volume()
                .ok_or(SpatialError::OutOfDomain)?;
            entries.push((id, bounds));
        }
        Ok(Self {
            triangles,
            bounds: Bvh::<2>::try_new(&entries)?,
        })
    }

    pub(crate) fn ray_intersection(&self, ray: Ray2) -> Result<Option<Scalar>, SpatialError> {
        let mut nearest: Option<Scalar> = None;
        for id in self.bounds.ray_candidates(ray) {
            let index = usize::try_from(id).map_err(|_| SpatialError::SizeOverflow)?;
            let triangle = self.triangles.get(index).ok_or(SpatialError::MissingId)?;
            if let Some(distance) = triangle.ray_intersection(ray) {
                nearest = Some(nearest.map_or(distance, |best| best.min(distance)));
            }
        }
        Ok(nearest)
    }
}

pub(crate) fn main() -> Result<(), SpatialError> {
    let triangle = |x| {
        Triangle2::try_new(
            Point2::new(x, 0.),
            Point2::new(x + 2., 0.),
            Point2::new(x, 2.),
        )
        .ok_or(SpatialError::InvalidInput)
    };
    let triangles = [triangle(8.)?, triangle(0.)?, triangle(4.)?];
    let indexed = IndexedTriangles::try_new(&triangles)?;
    for (x, y, expected) in [
        (-1., 1., Some(1.)),
        (1.5, 1.5, Some(2.5)),
        (9.5, 1.5, None),
        (-1., 3., None),
    ] {
        let ray = Ray2::try_new(Point2::new(x, y), Vector2::X).ok_or(SpatialError::InvalidInput)?;
        let direct = triangles
            .iter()
            .filter_map(|t| t.ray_intersection(ray))
            .min_by(f32::total_cmp);
        assert_eq!(direct, expected);
        assert_eq!(indexed.ray_intersection(ray)?, direct);
    }
    Ok(())
}
