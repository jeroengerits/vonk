use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_math::{Point2, Radians, Vector2};
use vonk_snap::{nearest_segment, nearest_vertex, snap_angle, snap_direction, snap_grid};

#[path = "../../tests/support/path.rs"]
mod path;

fn snap(c: &mut Criterion) {
    let query = Point2::new(0., 0.);
    let samples = path::open_arch();
    let midpoint = Point2::new(-3., 1.);
    let angle = Radians::new(-std::f32::consts::FRAC_PI_4);
    let step = Radians::new(std::f32::consts::FRAC_PI_2);
    let direction = Vector2::new(1., 4.);
    c.bench_function("Point2/snap_grid", |b| {
        b.iter(|| snap_grid(black_box(midpoint), black_box(2.)))
    });
    c.bench_function("Radians/snap_angle", |b| {
        b.iter(|| snap_angle(black_box(angle), black_box(step)))
    });
    c.bench_function("Vector2/snap_direction", |b| {
        b.iter(|| snap_direction(black_box(direction), black_box(step)))
    });
    c.bench_function("Point2/nearest_vertex", |b| {
        b.iter(|| nearest_vertex(black_box(query), black_box(&samples), black_box(5.)))
    });
    c.bench_function("Point2/nearest_segment", |b| {
        b.iter(|| nearest_segment(black_box(query), black_box(&samples), black_box(3.)))
    });
}

criterion_group!(benches, snap);
criterion_main!(benches);
