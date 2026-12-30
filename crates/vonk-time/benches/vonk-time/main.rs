use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_time::{Clock, FixedStep, Timer};

fn benches(c: &mut Criterion) {
    let sampled = || {
        let mut clock = Clock::default();
        clock.set_scale(750);
        clock.sample(100).unwrap();
        clock.sample(103).unwrap();
        clock
    };
    let partial = || {
        let mut timer = Timer::repeating(10).unwrap();
        let _ = timer.advance(8);
        timer
    };
    let mut clock = sampled();
    clock.set_paused(true);
    let mut step = FixedStep::new(10, 3).unwrap();
    step.advance(57).unwrap();
    let mut timer = Timer::once(10).unwrap();
    let _ = timer.advance(25);
    timer.set_paused(true);
    let clock_state = clock.state();
    let step_state = step.state();
    let timer_state = timer.state();
    c.bench_function("Clock/state", |b| b.iter(|| black_box(&clock).state()));
    c.bench_function("Clock/from_state", |b| {
        b.iter(|| Clock::from_state(black_box(clock_state)))
    });
    c.bench_function("Clock/set_scale", |b| {
        b.iter_batched_ref(
            sampled,
            |t| t.set_scale(500),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Clock/set_paused", |b| {
        b.iter_batched_ref(
            sampled,
            |t| t.set_paused(true),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Clock/advance", |b| {
        b.iter_batched_ref(sampled, |t| t.advance(25), criterion::BatchSize::SmallInput)
    });
    c.bench_function("Clock/sample", |b| {
        b.iter_batched_ref(sampled, |t| t.sample(128), criterion::BatchSize::SmallInput)
    });
    c.bench_function("FixedStep/new", |b| {
        b.iter(|| FixedStep::new(black_box(10), 3))
    });
    c.bench_function("FixedStep/state", |b| b.iter(|| black_box(&step).state()));
    c.bench_function("FixedStep/from_state", |b| {
        b.iter(|| FixedStep::from_state(black_box(step_state)))
    });
    c.bench_function("FixedStep/advance", |b| {
        b.iter_batched_ref(
            || FixedStep::new(10, 3).unwrap(),
            |t| t.advance(57),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Timer/once", |b| b.iter(|| Timer::once(black_box(10))));
    c.bench_function("Timer/repeating", |b| {
        b.iter(|| Timer::repeating(black_box(10)))
    });
    c.bench_function("Timer/advance", |b| {
        b.iter_batched_ref(partial, |t| t.advance(25), criterion::BatchSize::SmallInput)
    });
    c.bench_function("Timer/set_paused", |b| {
        b.iter_batched_ref(
            partial,
            |t| t.set_paused(true),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Timer/reset", |b| {
        b.iter_batched_ref(|| timer, |t| t.reset(), criterion::BatchSize::SmallInput)
    });
    c.bench_function("Timer/state", |b| b.iter(|| black_box(&timer).state()));
    c.bench_function("Timer/from_state", |b| {
        b.iter(|| Timer::from_state(black_box(timer_state)))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
