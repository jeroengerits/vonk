use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

#[path = "../../tests/support/road.rs"]
mod road;

fn splines(c: &mut Criterion) {
    for (name, curve) in [("bezier", road::BEZIER), ("catmull_rom", road::CATMULL_ROM)] {
        c.bench_function(&format!("Segment2/position/{name}"), |b| {
            b.iter(|| black_box(&curve).position(black_box(0.37)))
        });
        c.bench_function(&format!("Segment2/tangent/{name}"), |b| {
            b.iter(|| black_box(&curve).tangent(black_box(0.37)))
        });
        c.bench_function(&format!("Segment2/arc_length_table/{name}"), |b| {
            b.iter(|| black_box(&curve).arc_length_table(black_box(64)))
        });
        let arc = curve.arc_length_table(64).unwrap();
        let distance = arc.length() * 0.37;
        c.bench_function(&format!("ArcLengthTable/length/{name}"), |b| {
            b.iter(|| black_box(&arc).length())
        });
        c.bench_function(&format!("ArcLengthTable/sample/{name}"), |b| {
            b.iter(|| black_box(&arc).sample(black_box(distance), black_box(1.5)))
        });
    }
}

criterion_group!(benches, splines);
criterion_main!(benches);
