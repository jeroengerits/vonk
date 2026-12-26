use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_field::{ScalarField, VectorField, heatmap};
use vonk_math::{Point2, Vector2};

fn fields(c: &mut Criterion) {
    let mut scalar = ScalarField::new(64, 64, 0.).unwrap();
    assert!(scalar.set(31, 31, 8.));
    let mut vector = VectorField::new(64, 64, Vector2::X).unwrap();
    assert!(vector.set(31, 31, Vector2::Y));
    let point = Point2::new(31.5, 31.25);

    c.bench_function("Field/new", |b| {
        b.iter(|| ScalarField::new(64, 64, black_box(0.)))
    });
    c.bench_function("Field/dimensions", |b| {
        b.iter(|| black_box(&scalar).dimensions())
    });
    c.bench_function("Field/values", |b| b.iter(|| black_box(&scalar).values()));
    c.bench_function("Field/get", |b| {
        b.iter(|| scalar.get(black_box(31), black_box(31)))
    });
    c.bench_function("Field/set", |b| {
        b.iter_batched_ref(
            || scalar.clone(),
            |field| black_box(field).set(31, 31, black_box(1.)),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("ScalarField/sample", |b| {
        b.iter(|| scalar.sample(black_box(point)))
    });
    c.bench_function("VectorField/sample", |b| {
        b.iter(|| vector.sample(black_box(point)))
    });
    c.bench_function("ScalarField/diffuse", |b| {
        b.iter_batched_ref(
            || scalar.clone(),
            |field| field.diffuse(black_box(0.125)),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Field/heatmap", |b| {
        b.iter(|| heatmap(black_box(3.), 0., 8.))
    });
}

criterion_group!(benches, fields);
criterion_main!(benches);
