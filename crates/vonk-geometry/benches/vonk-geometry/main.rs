mod bounds;
mod faces;
mod meshes;
mod paths;
mod queries;
mod solids;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_geometry::{Circle, Ray2, delaunay2, marching_cubes, marching_squares, voronoi2};
use vonk_math::{Isometry2, Isometry3, Point2, Rotation2, Rotation3, Vector2, Vector3};

const SHIFT2: Isometry2 = Isometry2::new(Vector2::X, Rotation2::IDENTITY);
const SHIFT3: Isometry3 = Isometry3::new(Vector3::X, Rotation3::IDENTITY);

fn benches(c: &mut Criterion) {
    let circle = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let ray = Ray2::try_new(Point2::new(-2., 0.), Vector2::X).unwrap();
    let bounds = vonk_geometry::Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    let sites = [
        Point2::new(0.1, 0.2),
        Point2::new(0.8, 0.1),
        Point2::new(0.9, 0.8),
        Point2::new(0.3, 0.9),
        Point2::new(0.5, 0.4),
    ];
    c.bench_function("Subdivision/delaunay2", |b| {
        b.iter(|| delaunay2(black_box(&sites)).unwrap())
    });
    c.bench_function("Subdivision/voronoi2", |b| {
        b.iter(|| voronoi2(black_box(&sites), bounds).unwrap())
    });
    let samples: Vec<_> = (0..512).map(|i| (i % 8) as f32).collect();
    c.bench_function("Contours/marching_squares", |b| {
        b.iter(|| marching_squares(black_box(&samples[..64]), [8, 8], 3.5).unwrap())
    });
    c.bench_function("Contours/marching_cubes", |b| {
        b.iter(|| marching_cubes(black_box(&samples), [8, 8, 8], 3.5).unwrap())
    });
    c.bench_function("Circle/try_new", |b| {
        b.iter(|| Circle::try_new(Point2::ORIGIN, black_box(1.)))
    });
    c.bench_function("Ray2/try_new", |b| {
        b.iter(|| Ray2::try_new(Point2::ORIGIN, black_box(Vector2::X)))
    });
    c.bench_function("Circle/ray_intersection", |b| {
        b.iter(|| circle.ray_intersection(black_box(ray)))
    });
    c.bench_function("Aabb2/intersects_ray", |b| {
        b.iter(|| bounds.intersects_ray(black_box(ray)))
    });
}
criterion_group!(
    group,
    bounds::bench,
    paths::bench,
    faces::bench,
    solids::bench,
    meshes::bench,
    queries::bench,
    benches
);
criterion_main!(group);
