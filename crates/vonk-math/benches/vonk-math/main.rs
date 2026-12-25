use criterion::{criterion_group, criterion_main};

mod decompositions;
mod matrices;
mod transforms;
mod vectors;

criterion_group!(
    math,
    vectors::bench,
    matrices::bench,
    transforms::bench,
    decompositions::bench
);
criterion_main!(math);
