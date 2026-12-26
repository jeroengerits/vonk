use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_tilemap::{Tile, TileMap};
fn benches(c: &mut Criterion) {
    let mut map = TileMap::new(8, 8, 2).unwrap();
    let id = map.define(Tile::Auto([1; 16]));
    map.set(0, 1, 1, Some(id));
    c.bench_function("TileMap/new", |b| b.iter(|| TileMap::new(8, 8, 2)));
    c.bench_function("TileMap/define", |b| {
        b.iter_batched_ref(
            || map.clone(),
            |m| m.define(Tile::Static(1)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("TileMap/set", |b| {
        b.iter_batched_ref(
            || map.clone(),
            |m| m.set(1, 3, 3, Some(id)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("TileMap/frame", |b| b.iter(|| map.frame(0, 1, 1, 0)));
    c.bench_function("TileMap/cells", |b| b.iter(|| map.cells().next()));
}
criterion_group!(group, benches);
criterion_main!(group);
