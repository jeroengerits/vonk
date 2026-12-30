use criterion::{Criterion, criterion_group, criterion_main};
use label::{INK, LABEL, background};
use vonk_text::{FONT, Font};

#[path = "../../tests/support/label.rs"]
mod label;

fn benches(c: &mut Criterion) {
    #[cfg(feature = "scalable")]
    {
        use vonk_text::{ABEL, OutlineFont};
        let font = OutlineFont::decode(ABEL).unwrap();
        let label = font.layout(LABEL, 16).unwrap();
        let mut canvas = background();
        c.bench_function("OutlineFont/decode", |b| {
            b.iter(|| OutlineFont::decode(std::hint::black_box(ABEL)).unwrap())
        });
        c.bench_function("OutlineFont/layout", |b| {
            b.iter(|| font.layout(std::hint::black_box(LABEL), 16).unwrap())
        });
        c.bench_function("Label/size", |b| {
            b.iter(|| std::hint::black_box(&label).size())
        });
        c.bench_function("Label/draw", |b| {
            b.iter(|| label.draw(std::hint::black_box(&mut canvas), 0, 0, INK))
        });
    }
    let font = Font::decode(FONT).unwrap();
    c.bench_function("Font/decode", |b| {
        b.iter(|| Font::decode(std::hint::black_box(FONT)))
    });
    c.bench_function("Font/measure", |b| {
        b.iter(|| font.measure(std::hint::black_box(LABEL), 2))
    });
    c.bench_function("Font/draw", |b| {
        b.iter_batched_ref(
            background,
            |canvas| font.draw(canvas, LABEL, 3, 5, 2, INK),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Font/draw_centered", |b| {
        b.iter_batched_ref(
            background,
            |canvas| {
                font.draw_centered(canvas, LABEL, 26, 5, 2, INK);
            },
            criterion::BatchSize::PerIteration,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
