use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_particle::Particle;
fn measure(c: &mut Criterion) {
    let p = Particle {
        origin: [0, 80],
        velocity: [1, -1],
        lifetime: 60,
    };
    c.bench_function("Particle/position", |b| {
        b.iter(|| p.position(black_box(12)))
    });
    c.bench_function("Particle/repeating", |b| {
        b.iter(|| p.repeating(black_box(120), 7))
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
