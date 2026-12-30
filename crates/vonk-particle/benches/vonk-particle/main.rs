use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_particle::Particle;

fn benches(c: &mut Criterion) {
    let emitter = vonk_particle::Emitter::default();
    let world = vonk_particle::WorldEmitter::default();
    c.bench_function("WorldEmitter/frame", |b| {
        b.iter(|| world.frame(std::hint::black_box(60)))
    });
    c.bench_function("Emitter/frame", |b| {
        b.iter(|| emitter.frame(black_box(121)))
    });
    c.bench_function("Emitter/sample", |b| {
        b.iter(|| emitter.sample(black_box(121), 3))
    });
    let p = Particle {
        origin: [0, 40],
        velocity: [1, -2],
        lifetime: 60,
    };
    c.bench_function("Particle/position", |b| {
        b.iter(|| p.position(black_box(17)))
    });
    c.bench_function("Particle/repeating", |b| {
        b.iter(|| p.repeating(black_box(121), 3))
    });
}
criterion_group!(group, benches);
criterion_main!(group);
