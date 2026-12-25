//! Traversal cases consume the iterator so the measurement includes visiting
//! cells. The input ray and grid dimensions are fixed for each case.

use criterion::Criterion;
use std::hint::black_box as bb;
use vonk_geometry::{
    Aabb2, Ray2, Ray3, bresenham, dda2, dda3, delaunay2, marching_cubes, marching_squares,
    simplify_polyline2, simplify_polyline3, voronoi2,
};
use vonk_math::{Point2, Point3, Vector2, Vector3};

/// Registers geometry algorithm cases separately from per-shape queries.
pub(super) fn benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("Algorithms");
    let ray2 = Ray2::try_new(Point2::ORIGIN, Vector2::new(1., 0.7)).unwrap();
    let ray3 = Ray3::try_new(Point3::ORIGIN, Vector3::new(0.3, 1., 0.7)).unwrap();
    bench!(
        group,
        "bresenham",
        bresenham(bb([0, 0]), bb([63, 44])).for_each(|p| {
            bb(p);
        })
    );
    bench!(
        group,
        "dda2",
        dda2(bb(ray2), bb([64; 2])).unwrap().for_each(|p| {
            bb(p);
        })
    );
    bench!(
        group,
        "dda3",
        dda3(bb(ray3), bb([64; 3])).unwrap().for_each(|p| {
            bb(p);
        })
    );

    let path: Vec<_> = (0..64)
        .map(|i| {
            let x = i as f32;
            Point2::new(x, x.sin())
        })
        .collect();
    let spatial: Vec<_> = path
        .iter()
        .map(|p| Point3::new(p.x, p.y, p.x.cos()))
        .collect();
    bench!(
        group,
        "simplify_polyline2",
        simplify_polyline2(bb(&path), bb(0.2))
    );
    bench!(
        group,
        "simplify_polyline3",
        simplify_polyline3(bb(&spatial), bb(0.2))
    );
    let sites: Vec<_> = (0..32)
        .map(|i| Point2::new((i * 71 % 43) as f32, (i * 23 % 37) as f32))
        .collect();
    let bounds = Aabb2::from_points(&sites).unwrap();
    bench!(group, "delaunay2", delaunay2(bb(&sites)));
    bench!(group, "voronoi2", voronoi2(bb(&sites), bb(bounds)));
    let samples: Vec<_> = (0..512)
        .map(|i| ((i % 8) + (i / 8 % 8) + (i / 64)) as f32)
        .collect();
    let slice = &samples[..64];
    bench!(
        group,
        "marching_squares",
        marching_squares(bb(slice), bb([8; 2]), bb(6.5))
    );
    bench!(
        group,
        "marching_cubes",
        marching_cubes(bb(&samples), bb([8; 3]), bb(9.5))
    );
}
