//! Cost of individual sequence operations with a fresh stream per sample.

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_random::Random;

fn measure(c: &mut Criterion) {
    c.bench_function("Random/new", |b| b.iter(|| Random::new(black_box(0))));
    let random = Random::new(0);
    c.bench_function("Random/state", |b| b.iter(|| black_box(&random).state()));
    c.bench_function("Random/next_u64", |b| {
        b.iter_batched_ref(|| Random::new(0), Random::next_u64, BatchSize::SmallInput);
    });
    c.bench_function("Random/below", |b| {
        b.iter_batched_ref(
            || Random::new(0),
            |random| random.below(black_box(9)),
            BatchSize::SmallInput,
        );
    });
    c.bench_function("Random/shuffle", |b| {
        b.iter_batched_ref(
            || (Random::new(0), [0_u8, 1, 2, 3, 4, 5]),
            |(random, values)| {
                random.shuffle(values);
                black_box(values);
            },
            BatchSize::SmallInput,
        );
    });
}

criterion_group!(benches, measure);
criterion_main!(benches);
