use std::hint::black_box;

use criterion::{BatchSize, Criterion};
use vonk_window::Window;

fn open() -> Window {
    Window::new("Presentation benchmark", 320, 180).expect("desktop video is required")
}

pub fn measure(c: &mut Criterion) {
    c.bench_function("Window/new", |b| {
        b.iter_batched(|| (), |()| open(), BatchSize::PerIteration)
    });

    let mut window = open();
    let _ = window.poll();
    let rgb = vec![128; 320 * 180 * 3];
    let samples = [0.0; 800];
    c.bench_function("Window/poll", |b| b.iter(|| window.poll()));
    c.bench_function("Window/present", |b| {
        b.iter(|| window.present(black_box(&rgb)).unwrap())
    });
    c.bench_function("Window/queue_audio", |b| {
        b.iter_batched(
            || window.clear_audio(),
            |()| window.queue_audio(black_box(&samples)),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Window/clear_audio", |b| {
        b.iter_batched(
            || window.queue_audio(&samples),
            |()| window.clear_audio(),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Window/queued_samples", |b| {
        b.iter(|| window.queued_samples())
    });
}
