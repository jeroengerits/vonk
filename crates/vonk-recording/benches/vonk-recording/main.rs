mod operations;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_recording::{
    store::{StoreConfig, open_store},
    stream::{Limits, StreamHeader, StreamId},
};

fn benches(c: &mut Criterion) {
    let limits = Limits::default();
    let memory = || open_store(StoreConfig::Memory, limits).unwrap();
    let header = || StreamHeader {
        game: 1,
        rules: 1,
        tick_rate: 60,
        state_version: 1,
        seed: 7,
        config: vec![],
        initial: vec![30],
    };
    let mut store = memory();
    store.create_stream(StreamId(7), header()).unwrap();
    c.bench_function("RecordingStore/open_store/memory", |b| {
        b.iter(|| open_store(StoreConfig::Memory, black_box(limits)))
    });
    c.bench_function("StreamAppender/create_stream", |b| {
        b.iter_batched(
            || (memory(), header()),
            |(mut s, h)| {
                s.create_stream(StreamId(7), h).unwrap();
                s
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("StreamReader/head", |b| {
        b.iter(|| store.head(black_box(StreamId(7))))
    });
}
criterion_group!(group, operations::bench, benches);
criterion_main!(group);
