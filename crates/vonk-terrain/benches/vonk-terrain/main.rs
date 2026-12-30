use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_terrain::HeightMap;

#[path = "../../tests/support/surface.rs"]
mod surface;

fn terrain(c: &mut Criterion) {
    let samples = surface::ramp_with_peak();
    c.bench_function("HeightMap/new", |b| {
        b.iter_batched(
            || samples.clone(),
            |values| HeightMap::new(64, 48, values).unwrap(),
            BatchSize::LargeInput,
        )
    });
    let map = HeightMap::new(64, 48, samples).unwrap();
    c.bench_function("HeightMap/dimensions", |b| {
        b.iter(|| black_box(&map).dimensions())
    });
    c.bench_function("HeightMap/samples", |b| {
        b.iter(|| black_box(&map).samples())
    });
    c.bench_function("HeightMap/elevation", |b| {
        b.iter(|| map.elevation(black_box(22.5), black_box(30.25)))
    });
    c.bench_function("HeightMap/slope", |b| {
        b.iter(|| map.slope(black_box(22.5), black_box(30.25)))
    });
    c.bench_function("HeightMap/deform", |b| {
        b.iter_batched_ref(
            || map.clone(),
            |surface| surface.deform(23., 30., 5., -10.).unwrap(),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("HeightMap/erode", |b| {
        b.iter_batched_ref(
            || map.clone(),
            |surface| surface.erode(0.5, 0.75).unwrap(),
            BatchSize::LargeInput,
        )
    });
}

criterion_group!(benches, terrain);
criterion_main!(benches);
