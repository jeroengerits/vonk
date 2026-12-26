use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_math::Point2;
use vonk_region::Region;

fn region(c: &mut Criterion) {
    let p = Point2::new;
    let ring = [p(0., 0.), p(6., 0.), p(6., 4.), p(0., 4.)];
    let district = Region::new(&ring).unwrap();
    let neighbor = Region::new(&[p(6., 1.), p(9., 2.), p(6., 3.)]).unwrap();
    let start = p(2., 0.);
    let end = p(3., 4.);
    c.bench_function("Region/new", |b| b.iter(|| Region::new(black_box(&ring))));
    c.bench_function("Region/boundary", |b| {
        b.iter(|| black_box(&district).boundary())
    });
    c.bench_function("Region/area", |b| b.iter(|| black_box(&district).area()));
    c.bench_function("Region/classify", |b| {
        b.iter(|| district.classify(black_box(start)))
    });
    c.bench_function("Region/contains", |b| {
        b.iter(|| district.contains(black_box(start)))
    });
    c.bench_function("Region/split", |b| {
        b.iter(|| district.split(black_box(start), black_box(end)))
    });
    c.bench_function("Region/shared_boundary_length", |b| {
        b.iter(|| district.shared_boundary_length(black_box(&neighbor)))
    });
    c.bench_function("Region/is_adjacent", |b| {
        b.iter(|| district.is_adjacent(black_box(&neighbor)))
    });
}

criterion_group!(benches, region);
criterion_main!(benches);
