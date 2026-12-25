use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{Matrix2, Matrix3};

pub fn bench(c: &mut Criterion) {
    let a = Matrix2::from_array([[2., -3.], [1., 4.]]);
    let m = Matrix3::from_array([[2., -3., 1.], [1., 4., 5.], [-1., 2., 3.]]);
    c.bench_function("Matrix2/try_inverse", |b| {
        b.iter(|| black_box(a).try_inverse())
    });
    c.bench_function("Matrix2/mul", |b| b.iter(|| black_box(a) * black_box(a)));
    c.bench_function("Matrix3/mul", |b| b.iter(|| black_box(m) * black_box(m)));
    c.bench_function("Matrix3/determinant", |b| {
        b.iter(|| black_box(m).determinant())
    });
    c.bench_function("Matrix3/try_inverse", |b| {
        b.iter(|| black_box(m).try_inverse())
    });
}
