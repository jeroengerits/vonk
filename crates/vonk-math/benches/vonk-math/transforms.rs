use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{Radians, Rotation2, Transform2, Vector2};

pub fn bench(c: &mut Criterion) {
    let point = Vector2::new(2., -3.);
    let t = Transform2::new(Vector2::X, Radians::new(0.5), point);
    let a = t.to_affine();
    let r = Rotation2::try_new(t.rotation).unwrap();
    c.bench_function("Rotation2/mul/vector", |b| {
        b.iter(|| black_box(r) * black_box(point))
    });
    c.bench_function("Transform2/to_affine", |b| {
        b.iter(|| black_box(t).to_affine())
    });
    c.bench_function("Transform2/transform_point2", |b| {
        b.iter(|| black_box(t).transform_point2(black_box(point)))
    });
    c.bench_function("Affine2/mul", |b| b.iter(|| black_box(a) * black_box(a)));
    c.bench_function("Affine2/try_inverse", |b| {
        b.iter(|| black_box(a).try_inverse())
    });
}
