use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_input::Input;

#[path = "../../tests/support/actions.rs"]
mod actions;
use actions::{SPACE, layered, tap_and_repeat};

fn benches(c: &mut Criterion) {
    let input = layered();
    c.bench_function("Input/resolve", |b| {
        b.iter(|| input.resolve(black_box(SPACE)))
    });
    c.bench_function("Input/rebind", |b| {
        b.iter_batched_ref(
            || {
                let mut i = Input::new(4);
                i.bind(SPACE, 1);
                i
            },
            |i| {
                i.rebind(SPACE, vonk_input::Button::Mouse(2), false)
                    .unwrap()
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/push_context", |b| {
        b.iter_batched_ref(
            layered,
            |i| i.push_context([(SPACE, None)]),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/pop_context", |b| {
        b.iter_batched_ref(
            layered,
            Input::pop_context,
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/set_axis", |b| {
        b.iter_batched_ref(
            layered,
            |i| i.set_axis(2, 0.8125, 0.25),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/axis", |b| b.iter(|| input.axis(black_box(2))));
    c.bench_function("Input/digital_axis", |b| {
        b.iter(|| black_box(&input).digital_axis(1, 2))
    });
    let bound = || {
        let mut i = Input::new(8);
        i.bind(SPACE, 1u8);
        i
    };
    c.bench_function("Input/new", |b| b.iter(|| Input::<u8>::new(black_box(8))));
    c.bench_function("Input/bind", |b| {
        b.iter_batched_ref(
            || Input::new(8),
            |i| i.bind(SPACE, 1u8),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/set_repeat", |b| {
        b.iter_batched_ref(
            layered,
            |i| i.set_repeat(1, 10, 3),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/press", |b| {
        b.iter_batched_ref(bound, |i| i.press(SPACE), criterion::BatchSize::SmallInput)
    });
    c.bench_function("Input/release", |b| {
        b.iter_batched_ref(
            layered,
            |i| i.release(SPACE),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/held", |b| b.iter(|| input.held(black_box(1))));
    c.bench_function("Input/tick", |b| {
        b.iter_batched_ref(
            tap_and_repeat,
            |i| i.tick(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Input/clear", |b| {
        b.iter_batched_ref(
            tap_and_repeat,
            |i| i.clear(),
            criterion::BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
