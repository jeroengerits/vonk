mod operations;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_event::prelude::*;

fn benches(c: &mut Criterion) {
    let channel = || {
        let mut bus = EventBus::new();
        bus.register::<u8>(ChannelConfig {
            max_pending: 64,
            history: 128,
        })
        .unwrap();
        bus
    };
    let pending = || {
        let mut bus = channel();
        for n in 0u8..64 {
            bus.try_publish(n).unwrap();
        }
        bus
    };
    let mut bus = pending();
    let step = Step::new(1, 0);
    bus.commit(step).unwrap();
    c.bench_function("EventBus/new", |b| b.iter(EventBus::new));
    c.bench_function("EventBus/register", |b| {
        b.iter_batched_ref(
            EventBus::new,
            |b| {
                b.register::<u8>(ChannelConfig {
                    max_pending: 64,
                    history: 128,
                })
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EventBus/try_publish", |b| {
        b.iter_batched_ref(
            channel,
            |b| b.try_publish(1u8),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EventBus/commit/64", |b| {
        b.iter_batched_ref(
            pending,
            |b| b.commit(step),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EventBus/subscribe", |b| {
        b.iter(|| black_box(&bus).subscribe::<u8>(Start::Now))
    });
    c.bench_function("EventBus/read/64", |b| {
        b.iter_batched_ref(
            || {
                let mut b = pending();
                let reader = b.subscribe::<u8>(Start::Now).unwrap();
                b.commit(Step::new(1, 0)).unwrap();
                (b, reader)
            },
            |(b, r)| b.read(r).unwrap().map(|e| u32::from(*e.event)).sum::<u32>(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EventBus/stats", |b| {
        b.iter(|| black_box(&bus).stats::<u8>())
    });
    c.bench_function("EventBus/remaining_pending", |b| {
        b.iter(|| black_box(&bus).remaining_pending::<u8>())
    });
}
criterion_group!(group, operations::bench, benches);
criterion_main!(group);
