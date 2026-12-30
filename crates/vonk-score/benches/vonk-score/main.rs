use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_score::{Order, rank};

fn benches(c: &mut Criterion) {
    #[cfg(feature = "persistence")]
    {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("turns");
        vonk_score::record(&path, *b"TURN", Order::Lowest, 10).unwrap();
        c.bench_function("Score/load", |b| {
            b.iter(|| vonk_score::load(&path, *b"TURN").unwrap())
        });
        c.bench_function("Score/record/unchanged", |b| {
            b.iter(|| vonk_score::record(&path, *b"TURN", Order::Lowest, 12).unwrap())
        });
    }
    let scores: Vec<_> = (0..1024).collect();
    c.bench_function("Score/rank", |b| {
        b.iter(|| rank(black_box(&scores), Order::Highest, 480))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
