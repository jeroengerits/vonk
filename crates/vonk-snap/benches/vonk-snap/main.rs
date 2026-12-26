use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_math::{Point2, Radians, Vector2};
use vonk_snap::{nearest_segment, nearest_vertex, snap_angle, snap_direction, snap_grid};

fn snap(c: &mut Criterion) {
    let query = Point2::new(31.25, -0.5);
    let samples: Vec<_> = (0..64)
        .map(|x| Point2::new(x as f32, (x % 5) as f32))
        .collect();
    let angle = Radians::new(-0.4);
    let step = Radians::from_degrees(15.);
    let direction = Vector2::new(2., -1.);
    c.bench_function("Point2/snap_grid", |b| {
        b.iter(|| snap_grid(black_box(query), black_box(2.)))
    });
    c.bench_function("Radians/snap_angle", |b| {
        b.iter(|| snap_angle(black_box(angle), black_box(step)))
    });
    c.bench_function("Vector2/snap_direction", |b| {
        b.iter(|| snap_direction(black_box(direction), black_box(step)))
    });
    c.bench_function("Point2/nearest_vertex", |b| {
        b.iter(|| nearest_vertex(black_box(query), black_box(&samples), black_box(3.)))
    });
    c.bench_function("Point2/nearest_segment", |b| {
        b.iter(|| nearest_segment(black_box(query), black_box(&samples), black_box(3.)))
    });
}

criterion_group!(benches, snap);
criterion_main!(benches);
