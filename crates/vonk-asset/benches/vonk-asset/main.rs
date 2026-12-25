use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_asset::Assets;

fn measure(c: &mut Criterion) {
    let data = &[7; 1024][..];
    let empty = || Assets::new(data.len());
    c.bench_function("Assets/new", |b| b.iter(|| Assets::new(black_box(1024))));
    c.bench_function("Assets/insert", |b| {
        b.iter_batched_ref(
            empty,
            |assets| {
                assets.insert(black_box("font"), black_box(data)).unwrap();
                black_box(assets);
            },
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Assets/load", |b| {
        b.iter_batched_ref(
            empty,
            |assets| {
                assets.load(black_box("font"), black_box(data)).unwrap();
                black_box(assets);
            },
            BatchSize::SmallInput,
        )
    });
    let mut assets = empty();
    assets.insert("font", data).unwrap();
    c.bench_function("Assets/get", |b| b.iter(|| assets.get(black_box("font"))));
}

criterion_group!(benches, measure);
criterion_main!(benches);
