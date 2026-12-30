use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_state::State;

fn benches(c: &mut Criterion) {
    let state = State::new(0);
    c.bench_function("State/new", |b| b.iter(|| State::new(black_box(0))));
    c.bench_function("State/current", |b| b.iter(|| black_box(&state).current()));
    c.bench_function("State/transition", |b| {
        b.iter_batched_ref(
            || State::new(0),
            |s| s.transition(black_box(1), |a, b| *b > *a),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("State/transition/denied", |b| {
        b.iter_batched_ref(
            || State::new(1),
            |s| s.transition(black_box(-2), |a, b| *b > *a),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("State/transition/repeated", |b| {
        b.iter_batched_ref(
            || State::new(1),
            |s| s.transition(black_box(1), |a, b| *b > *a),
            criterion::BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
