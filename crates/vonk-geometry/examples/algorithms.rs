//! Build enclosing geometry, subdivide a box and query a contour.

use vonk_geometry::{Aabb2, ConvexPolygon, Ray2, delaunay2, marching_squares, voronoi2};
use vonk_math::{Point2, Vector2};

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

    let samples = [0., 1., 0., 1.];
    let segments = marching_squares(&samples, [2; 2], 0.5)?;
    let ray = Ray2::try_new(Point2::new(-1., 0.25), Vector2::X).ok_or("ray")?;
    assert_eq!(segments[0].ray_intersection(ray), Some(1.5));
    Ok(())
}
