use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_render::{Canvas, Color, Rect};

fn frame() -> Canvas {
    Canvas::new(320, 240).unwrap()
}

fn measure(c: &mut Criterion) {
    let ink = Color::rgb(4, 5, 6);
    c.bench_function("Canvas/diamond", |b| {
        b.iter_batched_ref(frame, |f| f.diamond(12, 10, 8, ink), BatchSize::LargeInput)
    });
    c.bench_function("Canvas/cut_rect", |b| {
        b.iter_batched_ref(
            frame,
            |f| f.cut_rect(Rect::new(2, 2, 100, 50), 4, ink),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Color/rgb", |b| {
        b.iter(|| Color::rgb(black_box(255), black_box(128), black_box(64)))
    });
    c.bench_function("Rect/new", |b| {
        b.iter(|| Rect::new(black_box(3), black_box(-4), black_box(16), black_box(16)))
    });
    c.bench_function("Canvas/new", |b| {
        b.iter(|| Canvas::new(black_box(320), black_box(240)))
    });
    let canvas = frame();
    c.bench_function("Canvas/pixels", |b| b.iter(|| black_box(&canvas).pixels()));
    let color = Color::rgb(255, 128, 64);
    let tile = Rect::new(20, 32, 16, 16);
    c.bench_function("Canvas/clear", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| {
                canvas.clear(black_box(color));
                black_box(canvas);
            },
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Canvas/fill", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| {
                canvas.fill(black_box(tile), black_box(color));
                black_box(canvas);
            },
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Canvas/fill_translated/clipped", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| {
                canvas.fill_translated(black_box(tile), -24, -36, black_box(color));
                black_box(canvas);
            },
            BatchSize::LargeInput,
        )
    });
}

criterion_group!(benches, measure);
criterion_main!(benches);
