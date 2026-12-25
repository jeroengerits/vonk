use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_animation::{Easing, Mode, frame, tween};
fn measure(c: &mut Criterion) {
    c.bench_function("Animation/frame", |b| {
        b.iter(|| frame(black_box(127), 3, 7, Mode::Repeat))
    });
    c.bench_function("Animation/tween", |b| {
        b.iter(|| tween(0., 10., black_box(0.7), Easing::Smooth))
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
