use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_board::{compact_rows, fits, neighbors};

#[path = "../../tests/support/boards.rs"]
mod boards;

fn benches(c: &mut Criterion) {
    let board = boards::blocked();
    let cells = boards::footprint(0, 0);
    c.bench_function("Board/fits", |b| {
        b.iter(|| fits(black_box(&board), black_box(cells), &0))
    });
    c.bench_function("Board/compact_rows", |b| {
        b.iter_batched_ref(
            || boards::ROWS,
            |rows| compact_rows(rows, [0; 5], |row| !row.contains(&0)),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Board/neighbors", |b| {
        b.iter(|| {
            for cell in neighbors(black_box((3, 5)), 5, 7) {
                black_box(cell);
            }
        })
    });
}
criterion_group!(group, benches);
criterion_main!(group);
