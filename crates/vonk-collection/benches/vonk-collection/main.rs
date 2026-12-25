mod aggregation;
mod grouping;
mod indexing;
mod selection;
mod sets;
mod uniqueness;

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

/// Supplies the same integer range to each measured iterator operation.
fn measure<T>(c: &mut Criterion, name: &str, mut operation: impl FnMut(std::ops::Range<u32>) -> T) {
    let input = 0..1024;
    c.bench_function(&format!("CollectionExt/{name}"), |b| {
        b.iter(|| operation(black_box(input.clone())))
    });
}

criterion_group!(
    operations,
    grouping::bench,
    indexing::bench,
    uniqueness::bench,
    selection::bench,
    sets::bench,
    aggregation::bench
);
criterion_main!(operations);
