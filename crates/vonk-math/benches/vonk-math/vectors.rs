use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_math::Vector2;

pub fn bench(c: &mut Criterion) {
    let v = Vector2::new(3., -4.);
    let n = Vector2::new(1., 2.);
    c.bench_function("Vector2/dot", |b| b.iter(|| black_box(v).dot(black_box(n))));
    c.bench_function("Vector2/try_normalize", |b| {
        b.iter(|| black_box(v).try_normalize())
    });
    c.bench_function("Vector2/rotate", |b| {
        b.iter(|| black_box(v).rotate(black_box(0.7)))
    });
    for (case, ratio) in [("transmitted", 0.75), ("reflected", 2.), ("equal", 1.)] {
        c.bench_function(&format!("Vector2/refract/{case}"), |b| {
            b.iter(|| black_box(v).refract(black_box(n), black_box(ratio)))
        });
    }
    let input: [Vector2; 256] = std::array::from_fn(|i| v * i as f32);
    c.bench_function("Vector2/normalize_or_zero_batch/256", |b| {
        b.iter_batched_ref(
            || input,
            |values| Vector2::normalize_or_zero_batch(black_box(values)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Vector2/add_scaled_batch/256", |b| {
        b.iter_batched_ref(
            || input,
            |values| {
                Vector2::add_scaled_batch(black_box(values), black_box(&input), black_box(0.016))
            },
            BatchSize::SmallInput,
        )
    });
}
