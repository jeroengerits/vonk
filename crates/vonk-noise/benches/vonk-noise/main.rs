use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use vonk_noise::{Fractal, Noise2};

fn sampling(c: &mut Criterion) {
    let detail = Fractal {
        octaves: 5,
        frequency: 0.125,
        lacunarity: 2.0,
        persistence: 0.5,
    };
    for (name, source) in [
        ("perlin", Noise2::Perlin(42)),
        ("simplex", Noise2::Simplex(42)),
    ] {
        c.bench_function(&format!("Noise2/sample/{name}"), |b| {
            b.iter(|| black_box(source).sample(black_box(-3.125), black_box(2.375)))
        });
        c.bench_function(&format!("Noise2/fractal/{name}"), |b| {
            b.iter(|| {
                black_box(source).fractal(black_box(-3.125), black_box(2.375), black_box(detail))
            })
        });
    }
}

criterion_group!(benches, sampling);
criterion_main!(benches);
