mod clock;
mod fixed;
mod timer;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn measure_mut<T: Copy, R>(
    c: &mut Criterion,
    name: &str,
    initial: T,
    operation: impl Fn(&mut T) -> R,
) {
    c.bench_function(name, |b| {
        b.iter_batched_ref(
            || initial,
            |value| {
                let result = operation(value);
                black_box(value);
                result
            },
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(benches, clock::measure, fixed::measure, timer::measure);
criterion_main!(benches);
