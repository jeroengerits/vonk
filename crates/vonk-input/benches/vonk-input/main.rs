use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_input::{Button, Input, Key};

const LEFT: Button = Button::Key(Key::Left);
const ACTION: u8 = 1;

fn measure_mut<R>(
    c: &mut Criterion,
    name: &str,
    initial: &Input<u8>,
    operation: impl Fn(&mut Input<u8>) -> R,
) {
    c.bench_function(name, |b| {
        b.iter_batched_ref(
            || initial.clone(),
            |input| {
                let result = operation(input);
                black_box(input);
                result
            },
            BatchSize::SmallInput,
        );
    });
}

fn measure(c: &mut Criterion) {
    c.bench_function("Input/new", |b| b.iter(|| Input::<u8>::new(black_box(32))));
    let mut input = Input::new(32);
    measure_mut(c, "Input/bind", &input, |input| {
        input.bind(black_box(LEFT), black_box(ACTION));
    });
    input.bind(LEFT, ACTION);
    measure_mut(c, "Input/set_repeat", &input, |input| {
        input.set_repeat(black_box(ACTION), black_box(8), black_box(2))
    });
    input.set_repeat(ACTION, 1, 2);
    measure_mut(c, "Input/press", &input, |input| {
        input.press(black_box(LEFT))
    });
    input.press(LEFT);
    c.bench_function("Input/held", |b| {
        b.iter(|| black_box(&input).held(black_box(ACTION)));
    });
    measure_mut(c, "Input/release", &input, |input| {
        input.release(black_box(LEFT));
    });
    measure_mut(c, "Input/clear", &input, Input::clear);
    measure_mut(c, "Input/tick/press", &input, Input::tick);
    let _ = input.tick();
    measure_mut(c, "Input/tick/repeat", &input, Input::tick);
}

criterion_group!(benches, measure);
criterion_main!(benches);
