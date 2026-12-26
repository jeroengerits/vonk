use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_placement::{QuarterTurn, preview};

fn placement(c: &mut Criterion) {
    let offsets = [(0, 0), (1, 0), (2, 0), (2, -1)];
    for (name, blocker) in [("clear", (0, 0)), ("occupied", (5, 5))] {
        c.bench_function(&format!("Placement/preview/{name}"), |b| {
            b.iter(|| {
                preview(
                    black_box(&offsets),
                    black_box((4, 3)),
                    black_box(QuarterTurn::One),
                    |(x, y)| (0..8).contains(&x) && (0..6).contains(&y),
                    |cell| cell == blocker,
                    |cell| cell != (2, 3),
                )
            });
        });
    }
}

criterion_group!(benches, placement);
criterion_main!(benches);
