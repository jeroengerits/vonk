use criterion::Criterion;
use std::hint::black_box;
use vonk_math::{
    EigenDecomposition, LUDecomposition, Matrix, QRDecomposition, SingularValueDecomposition,
    VectorN,
};

pub fn bench(c: &mut Criterion) {
    let a = Matrix::from_array([[4., 1., -2.], [1., 5., 3.], [-2., 3., 7.]]);
    let rhs = VectorN::from_array([1., 2., 3.]);
    let lu = LUDecomposition::try_new(a).unwrap();
    let qr = QRDecomposition::try_new(a).unwrap();
    c.bench_function("LUDecomposition/try_new/3x3", |b| {
        b.iter(|| LUDecomposition::try_new(black_box(a)))
    });
    c.bench_function("LUDecomposition/solve/3x3", |b| {
        b.iter(|| black_box(&lu).solve(black_box(rhs)))
    });
    c.bench_function("QRDecomposition/try_new/3x3", |b| {
        b.iter(|| QRDecomposition::try_new(black_box(a)))
    });
    c.bench_function("QRDecomposition/solve_least_squares/3x3", |b| {
        b.iter(|| black_box(&qr).solve_least_squares(black_box(rhs)))
    });
    c.bench_function("EigenDecomposition/try_new/3x3", |b| {
        b.iter(|| EigenDecomposition::try_new(black_box(a)))
    });
    c.bench_function("SingularValueDecomposition/try_new/3x3", |b| {
        b.iter(|| SingularValueDecomposition::try_new(black_box(a)))
    });
}
