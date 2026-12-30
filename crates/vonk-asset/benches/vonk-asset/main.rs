use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_asset::Assets;
mod catalog;
#[path = "../../tests/support/palette.rs"]
mod palette;

fn benches(c: &mut Criterion) {
    use vonk_asset::{Package, Source, pack};
    let sources = [
        Source {
            name: "map",
            dependencies: &[],
            bytes: &[1; 1024],
        },
        Source {
            name: "scene",
            dependencies: &["map"],
            bytes: b"map",
        },
    ];
    let bytes = pack("scene", &sources).unwrap();
    let package = Package::open(&bytes, bytes.len()).unwrap();
    let compressed = vonk_asset::compress_package(&bytes).unwrap();
    c.bench_function("compress_package", |b| {
        b.iter(|| vonk_asset::compress_package(black_box(&bytes)).unwrap())
    });
    c.bench_function("expand_package", |b| {
        b.iter(|| vonk_asset::expand_package(black_box(&compressed), bytes.len()).unwrap())
    });
    c.bench_function("pack", |b| {
        b.iter(|| pack("scene", black_box(&sources)).unwrap())
    });
    c.bench_function("Package/open", |b| {
        b.iter(|| Package::open(black_box(&bytes), bytes.len()).unwrap())
    });
    c.bench_function("Package/version", |b| {
        b.iter(|| black_box(&package).version())
    });
    c.bench_function("Package/entries", |b| {
        b.iter(|| black_box(&package).entries())
    });
    c.bench_function("Package/get", |b| b.iter(|| package.get(black_box("map"))));
    catalog::benches(c);
    let palette = palette::colors();
    let mut assets = palette::with_indices();
    assets.insert("palette", &palette).unwrap();
    c.bench_function("Assets/new", |b| b.iter(|| Assets::new(black_box(1024))));
    c.bench_function("Assets/get", |b| {
        b.iter(|| assets.get(black_box("palette")))
    });
    c.bench_function("Assets/load", |b| {
        b.iter_batched_ref(
            palette::with_indices,
            |a| a.load("palette", palette.as_slice()),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Assets/insert", |b| {
        b.iter_batched_ref(
            palette::with_indices,
            |a| a.insert("palette", &palette),
            criterion::BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
