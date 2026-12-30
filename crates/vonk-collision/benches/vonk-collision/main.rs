mod operations;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_collision::Query;
use vonk_geometry::{Circle, Ray2};
use vonk_math::{Point2, Vector2};

fn benches(c: &mut Criterion) {
    let q = Query::default();
    let a = Circle::try_new(Point2::ORIGIN, 1.).unwrap();
    let far = Circle::try_new(Point2::new(4., 0.), 1.).unwrap();
    let near = Circle::try_new(Point2::new(1., 0.), 1.).unwrap();
    let ray = Ray2::try_new(Point2::ORIGIN, Vector2::X).unwrap();
    c.bench_function("Query/distance", |b| {
        b.iter(|| q.distance(&a, black_box(&far)))
    });
    c.bench_function("Query/intersects", |b| {
        b.iter(|| q.intersects(&a, black_box(&near)))
    });
    c.bench_function("Query/penetration", |b| {
        b.iter(|| q.penetration(&a, black_box(&near)))
    });
    c.bench_function("Query/manifold", |b| {
        b.iter(|| q.manifold(&a, black_box(&near)))
    });
    c.bench_function("Query/ray_cast", |b| {
        b.iter(|| q.ray_cast(&far, black_box(ray)))
    });
    let displacement = Vector2::new(4., 0.);
    c.bench_function("Query/shape_cast_vector", |b| {
        b.iter(|| q.shape_cast_vector(&a, black_box(displacement), &far))
    });
}
criterion_group!(group, operations::bench, benches);
criterion_main!(group);
