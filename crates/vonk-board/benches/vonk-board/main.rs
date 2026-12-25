use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_board::{compact_rows, fits, neighbors};
fn measure(c: &mut Criterion) {
    let mut grid = [[0u8; 9]; 16];
    grid[12] = [1; 9];
    c.bench_function("Board/fits", |b| {
        b.iter(|| fits(black_box(&grid), [(1, 2), (2, 2)], &0))
    });
    c.bench_function("Board/neighbors", |b| {
        b.iter(|| neighbors(black_box((3, 4)), 9, 16).count())
    });
    c.bench_function("Board/compact_rows", |b| {
        b.iter_batched_ref(
            || grid,
            |g| compact_rows(g, [0; 9], |r| !r.contains(&0)),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
