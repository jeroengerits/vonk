use criterion::{Criterion, criterion_group, criterion_main};
use vonk_render::{Canvas, Color};
fn benches(c: &mut Criterion) {
    let mut canvas = Canvas::new(320, 240).unwrap();
    c.bench_function("Canvas/disk", |b| {
        b.iter(|| canvas.disk(8, 32, 24, Color::rgb(10, 20, 30)))
    });
    c.bench_function("Canvas/oval", |b| {
        b.iter(|| canvas.oval(8, 32, 48, 24, Color::rgb(10, 20, 30)))
    });
    c.bench_function("Canvas/rect", |b| {
        b.iter(|| {
            std::hint::black_box(&mut canvas).rect(-4, 8, 64, 32, Color::rgb(10, 20, 30));
        })
    });
}
criterion_group!(group, benches);
criterion_main!(group);
