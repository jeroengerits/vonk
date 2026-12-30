use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_chunk::ChunkMap;

#[path = "../../tests/support/chunks.rs"]
mod chunks;
use chunks::{KEY, dirty, empty, loaded};

fn benchmarks(c: &mut Criterion) {
    let chunks = loaded();
    c.bench_function("ChunkMap/new", |b| {
        b.iter(|| ChunkMap::<u32>::new(black_box(16)))
    });
    c.bench_function("ChunkMap/locate", |b| {
        b.iter(|| black_box(&chunks).locate(black_box((-17, 16))))
    });
    c.bench_function("ChunkMap/get", |b| b.iter(|| chunks.get(black_box(KEY))));
    c.bench_function("ChunkMap/load/insert", |b| {
        b.iter_batched_ref(empty, |map| map.load(KEY, 7), BatchSize::SmallInput)
    });
    c.bench_function("ChunkMap/load/replace", |b| {
        b.iter_batched_ref(loaded, |map| map.load(KEY, 7), BatchSize::SmallInput)
    });
    c.bench_function("ChunkMap/get_mut", |b| {
        b.iter_batched_ref(
            loaded,
            |map| {
                black_box(map.get_mut(KEY));
            },
            BatchSize::SmallInput,
        )
    });
    c.bench_function("ChunkMap/unload", |b| {
        b.iter_batched_ref(loaded, |map| map.unload(KEY), BatchSize::SmallInput)
    });
    c.bench_function("ChunkMap/drain_dirty", |b| {
        b.iter_batched_ref(dirty, ChunkMap::drain_dirty, BatchSize::LargeInput)
    });
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
