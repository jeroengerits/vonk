use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_score::{Order, load, rank, record};
fn measure(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("best");
    let tag = *b"BEST";
    record(&path, tag, Order::Highest, 10).unwrap();
    c.bench_function("Score/load", |b| b.iter(|| load(&path, tag).unwrap()));
    c.bench_function("Score/rank", |b| {
        b.iter(|| rank(black_box(&[1, 2, 3, 4]), Order::Highest, 3))
    });
    c.bench_function("Score/record", |b| {
        b.iter_batched_ref(
            || tempfile::tempdir().unwrap(),
            |dir| record(&dir.path().join("score"), tag, Order::Highest, 9).unwrap(),
            BatchSize::PerIteration,
        )
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
