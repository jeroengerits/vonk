use criterion::{Criterion, criterion_group, criterion_main};
use vonk_render::{Canvas, Color};
use vonk_text::{FONT, Font};
fn benches(c: &mut Criterion) {
    let mut canvas = Canvas::new(320, 240).unwrap();
    let font = Font::decode(FONT).unwrap();
    c.bench_function("Font/draw_centered", |b| {
        b.iter(|| {
            font.draw_centered(
                &mut canvas,
                "SCORE 100",
                160,
                10,
                2,
                Color::rgb(255, 255, 255),
            );
        })
    });
}
criterion_group!(group, benches);
criterion_main!(group);
