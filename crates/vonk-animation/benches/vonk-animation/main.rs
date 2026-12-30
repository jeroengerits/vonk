use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_animation::{Easing, Mode, frame, tween};

fn benches(c: &mut Criterion) {
    c.bench_function("Animation/frame", |b| {
        b.iter(|| frame(black_box(123), 3, 8, Mode::Repeat))
    });
    c.bench_function("Animation/tween", |b| {
        b.iter(|| tween(0., 100., black_box(0.25), Easing::Smooth))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
