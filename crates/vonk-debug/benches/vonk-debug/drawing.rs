use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_debug::{DrawList, Shape, overlay};
use vonk_render::{Camera, Canvas, Color, Rect};
use vonk_text::{FONT, Font};

fn markers(count: i32) -> DrawList {
    let mut list = DrawList::new(32);
    for x in 0..count {
        let point = [f64::from((x % 32) * 8), f64::from(x / 32 * 12)];
        list.push(Shape::Marker(point), Color::rgb(255, 0, 0));
    }
    list
}

pub fn bench(c: &mut Criterion) {
    let list = markers(34);
    let camera = Camera::new(Rect::new(8, 10, 250, 160), [125., 0.], 1., 0.).unwrap();
    let frame = || Canvas::new(320, 180).unwrap();
    c.bench_function("DrawList/new", |b| b.iter(|| DrawList::new(black_box(32))));
    c.bench_function("DrawList/clear", |b| {
        b.iter_batched_ref(|| markers(34), DrawList::clear, BatchSize::SmallInput)
    });
    c.bench_function("DrawList/dropped", |b| {
        b.iter(|| black_box(&list).dropped())
    });
    let marker = Shape::Marker([0., 4.]);
    c.bench_function("DrawList/push", |b| {
        let color = Color::rgb(255, 0, 0);
        b.iter_batched_ref(
            || markers(16),
            |d| d.push(marker, color),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("DrawList/draw", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| list.draw(canvas, camera),
            BatchSize::LargeInput,
        )
    });
    let font = Font::decode(FONT).unwrap();
    let history = super::history();
    c.bench_function("Debug/overlay", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| overlay(canvas, &font, &history, false),
            BatchSize::LargeInput,
        )
    });
}
