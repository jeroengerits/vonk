use crate::measure_mut;
use criterion::Criterion;
use std::hint::black_box;
use vonk_time::Timer;

pub fn measure(c: &mut Criterion) {
    let period = 10_000_000;
    let once = Timer::once(period).unwrap();
    let mut repeating = Timer::repeating(period).unwrap();
    let _ = repeating.advance(7_500_000);
    let state = repeating.state();

    c.bench_function("Timer/once", |b| b.iter(|| Timer::once(black_box(period))));
    c.bench_function("Timer/repeating", |b| {
        b.iter(|| Timer::repeating(black_box(period)))
    });
    c.bench_function("Timer/state", |b| b.iter(|| black_box(&repeating).state()));
    c.bench_function("Timer/from_state", |b| {
        b.iter(|| Timer::from_state(black_box(state)))
    });
    measure_mut(c, "Timer/set_paused", repeating, |timer| {
        timer.set_paused(black_box(true))
    });
    measure_mut(c, "Timer/reset", repeating, Timer::reset);
    measure_mut(c, "Timer/advance/once", once, |timer| {
        timer.advance(black_box(16_666_667))
    });
    measure_mut(c, "Timer/advance/repeating", repeating, |timer| {
        timer.advance(black_box(16_666_667))
    });
}
