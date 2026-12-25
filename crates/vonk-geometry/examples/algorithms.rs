//! Build enclosing geometry, subdivide a box and query a sampled surface.
//!
//! The planar sites define a convex hull and a subdivision of the box.
//! A separate 3D grid supplies the scalar samples for the surface. The ray
//! query operates on triangles extracted from that grid.

use vonk_geometry::{Aabb2, ConvexPolygon, Ray3, delaunay2, marching_cubes, voronoi2};
use vonk_math::{Point2, Point3, Vector3};

/// Subdivides planar sites and queries a mesh extracted from a spatial scalar field.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sites = [
        Point2::ORIGIN,
        Point2::new(2., 0.),
        Point2::new(2., 2.),
        Point2::new(0., 2.),
        Point2::new(1., 1.),
    ];
    let hull = ConvexPolygon::try_from_points(&sites)?;
    assert_eq!(hull.vertices().len(), 4);
    let enclosing = hull.minimum_area_rectangle()?;
    assert!(sites.iter().all(|&p| enclosing.contains(p)));

    let bounds = Aabb2::from_points(&sites).ok_or("site bounds")?;
    let triangles = delaunay2(&sites)?;
    assert_eq!(triangles.len(), 4);
    assert!(triangles.iter().all(|face| face.contains(&4)));
    let cells = voronoi2(&sites, bounds)?;
    assert_eq!(
        cells.iter().flatten().map(ConvexPolygon::area).sum::<f32>(),
        4.
    );
    for (cell, site) in cells.iter().zip(sites) {
        assert!(cell.as_ref().is_some_and(|p| p.contains(site)));
    }

    let samples = [0., 1., 0., 1., 0., 1., 0., 1.];
    let mesh = marching_cubes(&samples, [2; 3], 0.5)?.ok_or("missing plane")?;
    let ray = Ray3::try_new(Point3::new(-1., 0.25, 0.5), Vector3::X).ok_or("ray")?;
    assert_eq!(mesh.ray_intersection(ray), Some(1.5));
    Ok(())
}
