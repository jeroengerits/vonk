use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_tilemap::{Tile, TileMap};

#[path = "../../tests/support/layers.rs"]
mod layers;

fn benches(c: &mut Criterion) {
    let (map, road) = layers::road_edge();
    c.bench_function("TileMap/new", |b| b.iter(|| TileMap::new(5, 3, 2)));
    c.bench_function("TileMap/define", |b| {
        b.iter_batched_ref(
            || map.clone(),
            |m| m.define(Tile::Static(87)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("TileMap/set", |b| {
        b.iter_batched_ref(
            || map.clone(),
            |m| m.set(1, 4, 2, Some(road)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("TileMap/frame", |b| b.iter(|| map.frame(1, 4, 1, 5)));
    c.bench_function("TileMap/frame/animated", |b| {
        b.iter(|| map.frame(0, 2, 0, 5))
    });
    c.bench_function("TileMap/cells", |b| {
        b.iter(|| {
            for cell in map.cells() {
                black_box(cell);
            }
        })
    });
}
criterion_group!(group, benches);
criterion_main!(group);
