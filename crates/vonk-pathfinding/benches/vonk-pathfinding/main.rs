use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_pathfinding::next_step;
fn measure(c: &mut Criterion) {
    let grid = [[0u8; 16]; 16];
    c.bench_function("Path/next_step", |b| {
        b.iter(|| next_step(black_box(&grid), (0, 0), (15, 15), |v| *v == 0))
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
