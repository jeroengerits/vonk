use crate::measure_mut;
use criterion::Criterion;
use std::hint::black_box;
use vonk_time::FixedStep;

pub fn measure(c: &mut Criterion) {
    let mut fixed = FixedStep::new(10_000_000, 3).unwrap();
    fixed.advance(85_000_000).unwrap();
    let state = fixed.state();

    c.bench_function("FixedStep/new", |b| {
        b.iter(|| FixedStep::new(black_box(10_000_000), black_box(3)))
    });
    c.bench_function("FixedStep/state", |b| b.iter(|| black_box(&fixed).state()));
    c.bench_function("FixedStep/from_state", |b| {
        b.iter(|| FixedStep::from_state(black_box(state)))
    });
    measure_mut(c, "FixedStep/advance/backlog", fixed, |fixed| {
        fixed.advance(black_box(0))
    });
    let fresh = FixedStep::new(10_000_000, 3).unwrap();
    measure_mut(c, "FixedStep/advance/frame", fresh, |fixed| {
        fixed.advance(black_box(16_666_667))
    });
}
