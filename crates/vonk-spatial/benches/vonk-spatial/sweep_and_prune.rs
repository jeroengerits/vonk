use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_geometry::Aabb2;
use vonk_math::Point2;
use vonk_spatial::SweepAndPrune;

/// Registers broad-phase sweep cases for tracking overlapping object bounds.
pub(super) fn benchmarks(c: &mut Criterion) {
    let mut sweep = SweepAndPrune::<2>::default();
    for id in 0..128 {
        let x = id as f32;
        sweep
            .insert(
                id,
                Aabb2::try_new(Point2::new(x, 0.), Point2::new(x + 1., 1.)).unwrap(),
            )
            .unwrap();
    }
    let b = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let mut group = c.benchmark_group("SweepAndPrune");
    bench!(
        group,
        "overlapping_pairs",
        black_box(&sweep).overlapping_pairs()
    );
    group.bench_function("insert", |it| {
        it.iter_batched_ref(
            || sweep.clone(),
            |s| s.insert(128, black_box(b)),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("update", |it| {
        it.iter_batched_ref(
            || sweep.clone(),
            |s| s.update(32, black_box(b)),
            BatchSize::SmallInput,
        )
    });
    group.bench_function("remove", |it| {
        it.iter_batched_ref(
            || sweep.clone(),
            |s| s.remove(black_box(32)),
            BatchSize::SmallInput,
        )
    });
}
