mod coordinates;
mod linear_algebra;
mod maps;
mod numbers;
mod rotations;
#[path = "../../tests/support/maps.rs"]
mod samples;
mod vector_ops;
use criterion::{criterion_group, criterion_main};

mod decompositions;
mod matrices;
mod transforms;
mod vectors;

criterion_group!(
    math,
    coordinates::bench,
    linear_algebra::bench,
    rotations::bench,
    maps::bench,
    numbers::bench,
    vector_ops::bench,
    vectors::bench,
    matrices::bench,
    transforms::bench,
    decompositions::bench
);
criterion_main!(math);
