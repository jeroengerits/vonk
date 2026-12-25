use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_render::{Canvas, Color};
use vonk_text::{FONT, Font};

fn measure(c: &mut Criterion) {
    c.bench_function("Font/decode", |b| b.iter(|| Font::decode(black_box(FONT))));
    let font = Font::decode(FONT).unwrap();
    let text = "SCORE 123456\nLEVEL 42";
    let color = Color::rgb(255, 220, 100);
    c.bench_function("Font/measure", |b| {
        b.iter(|| font.measure(black_box(text), black_box(2)))
    });
    c.bench_function("Font/draw", |b| {
        b.iter_batched_ref(
            || Canvas::new(160, 40).unwrap(),
            |canvas| {
                font.draw(canvas, black_box(text), 4, 4, 2, color);
                black_box(canvas);
            },
            BatchSize::LargeInput,
        )
    });
}

criterion_group!(benches, measure);
criterion_main!(benches);
