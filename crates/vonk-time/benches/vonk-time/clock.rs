use crate::measure_mut;
use criterion::Criterion;
use std::hint::black_box;
use vonk_time::Clock;

pub fn measure(c: &mut Criterion) {
    let mut clock = Clock::default();
    clock.set_scale(375);
    clock.sample(1_000).unwrap();
    clock.sample(1_001).unwrap();
    let state = clock.state();

    c.bench_function("Clock/default", |b| b.iter(Clock::default));
    c.bench_function("Clock/state", |b| b.iter(|| black_box(&clock).state()));
    c.bench_function("Clock/from_state", |b| {
        b.iter(|| Clock::from_state(black_box(state)))
    });
    measure_mut(c, "Clock/set_scale", clock, |clock| {
        clock.set_scale(black_box(750))
    });
    measure_mut(c, "Clock/set_paused", clock, |clock| {
        clock.set_paused(black_box(true))
    });
    measure_mut(c, "Clock/advance", clock, |clock| {
        clock.advance(black_box(16_666_667))
    });
    measure_mut(c, "Clock/sample", clock, |clock| {
        clock.sample(black_box(16_667_668))
    });
}
