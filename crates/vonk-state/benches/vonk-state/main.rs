use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_state::State;

fn bench(c: &mut Criterion) {
    c.bench_function("State/new", |b| b.iter(|| State::new(black_box(1))));
    let state = State::new(1);
    c.bench_function("State/current", |b| b.iter(|| black_box(&state).current()));
    for (case, next) in [("allow", 2), ("deny", 1)] {
        c.bench_function(&format!("State/transition/{case}"), |b| {
            b.iter_batched_ref(
                || State::new(1),
                |state| {
                    let result = state.transition(black_box(next), |from, to| from != to);
                    black_box(state);
                    result
                },
                BatchSize::SmallInput,
            );
        });
    }
}

criterion_group!(operations, bench);
criterion_main!(operations);
