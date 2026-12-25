use criterion::{criterion_group, criterion_main};
mod query;
criterion_group!(benches, query::benchmarks);
criterion_main!(benches);
