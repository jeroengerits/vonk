#![forbid(unsafe_code)]

#[path = "../../tests/support/game.rs"]
pub mod game;
mod history;
mod live;
mod policies;
mod portable;

use live::{Bus, Transport, Vector, p95};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, Stats, StatsAlloc};
use std::{
    alloc::System,
    hint::black_box,
    time::{Duration, Instant},
};
use vonk_event::{ChannelConfig, EventBus, PublishReason, Step};

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

const WARMUP: u64 = 8;
const COUNTED: u64 = 8;
const SAMPLES: usize = 100;

fn main() {
    println!("live: warmup={WARMUP} counted={COUNTED} samples={SAMPLES} seed=7");
    println!(
        "transport,bytes,events,readers,setup_ns,setup_allocs,setup_reallocs,publish_ns_per_event,commit_ns,fan_out_ns,p95_batch_ns,allocs,reallocs,peak_retained_records,peak_heap_bytes"
    );
    matrix::<8>();
    matrix::<1024>();
    rejection();
    policies::run();
    history::run();
}

fn matrix<const N: usize>() {
    for events in [0, 1, 1_000, 10_000] {
        let input: Vec<_> = (0..events)
            .map(|i: usize| [i.wrapping_add(7).to_le_bytes()[0]; N])
            .collect();
        let capacity = events.max(1);
        let config = ChannelConfig {
            max_pending: capacity,
            history: capacity,
        };
        for readers in [0, 1, 8, 32] {
            measure("Vec", &input, readers, || Vector::new(capacity, readers));
            measure("EventBus", &input, readers, || Bus::new(config, readers));
        }
        measure("EventBus+32idle", &input, 8, || {
            let mut active = Bus::new(config, 8);
            live::register_idle_topics(&mut active.bus);
            active
        });
    }
}

fn heap_bytes(stats: Stats) -> usize {
    stats.bytes_allocated - stats.bytes_deallocated
}

fn mean_ns(total: Duration, operations: usize) -> f64 {
    total.as_secs_f64() * 1e9 / operations as f64
}

fn measure<E, T: Transport<E>>(name: &str, input: &[E], readers: usize, setup: impl FnOnce() -> T) {
    let memory = Region::new(ALLOCATOR);
    let start = Instant::now();
    let mut transport = setup();
    let setup_ns = start.elapsed().as_nanos();
    let reserved = memory.change();
    let mut peak_heap = heap_bytes(reserved);
    let mut peak_retained = 0;
    let expected = input.len() * readers;
    for tick in 0..WARMUP + COUNTED {
        transport.reset();
        let traffic = Region::new(ALLOCATOR);
        transport.publish(black_box(input));
        transport.commit(Step::new(tick, 0));
        let delivered = transport.fan_out();
        let delta = traffic.change();
        assert_eq!(delivered, expected);
        if tick >= WARMUP {
            assert_eq!(delta, Stats::default(), "{name} transport");
        }
        let retained = transport.retained();
        assert_eq!(retained, input.len());
        peak_retained = peak_retained.max(retained);
        peak_heap = peak_heap.max(heap_bytes(memory.change()));
    }
    assert_eq!(peak_heap, heap_bytes(reserved));

    let mut publish = Duration::ZERO;
    let mut commit = Duration::ZERO;
    let mut fan_out = Duration::ZERO;
    let mut batches = [Duration::ZERO; SAMPLES];
    let timed = Region::new(ALLOCATOR);
    for (tick, batch) in (WARMUP + COUNTED..).zip(&mut batches) {
        transport.reset();
        let step = Step::new(tick, 0);
        let start = Instant::now();
        transport.publish(black_box(input));
        black_box(&transport);
        let staged = Instant::now();
        transport.commit(step);
        black_box(&transport);
        let committed = Instant::now();
        let delivered = black_box(transport.fan_out());
        let end = Instant::now();
        assert_eq!(delivered, expected);
        publish += staged - start;
        commit += committed - staged;
        fan_out += end - committed;
        *batch = end - start;
    }
    let costs = timed.change();
    assert_eq!(costs, Stats::default(), "{name} samples");
    let per_event = if input.is_empty() {
        String::from("n/a")
    } else {
        format!("{:.2}", mean_ns(publish, SAMPLES * input.len()))
    };
    println!(
        "{name},{},{},{readers},{setup_ns},{},{},{per_event},{:.2},{:.2},{},{},{},{peak_retained},{peak_heap}",
        size_of::<E>(),
        input.len(),
        reserved.allocations,
        reserved.reallocations,
        mean_ns(commit, SAMPLES),
        mean_ns(fan_out, SAMPLES),
        p95(&mut batches).as_nanos(),
        costs.allocations,
        costs.reallocations,
    );
}

fn rejection() {
    const ATTEMPTS: usize = 10_000;
    let mut bus = EventBus::new();
    bus.register::<u64>(ChannelConfig {
        max_pending: 1,
        history: 1,
    })
    .unwrap();
    bus.try_publish(1_u64).unwrap();
    let input = 7_u64;
    for _ in 0..WARMUP {
        let error = bus.try_publish(input).unwrap_err();
        assert_eq!((error.reason, error.event), (PublishReason::Full, input));
    }
    let mut batches = [Duration::ZERO; SAMPLES];
    let traffic = Region::new(ALLOCATOR);
    for batch in &mut batches {
        let start = Instant::now();
        for _ in 0..ATTEMPTS {
            black_box(bus.try_publish(black_box(input)).unwrap_err());
        }
        *batch = start.elapsed();
    }
    let costs = traffic.change();
    assert_eq!(costs, Stats::default());
    let stats = bus.stats::<u64>().unwrap();
    assert_eq!(stats.pending, 1);
    assert_eq!(stats.rejected, WARMUP + (SAMPLES * ATTEMPTS) as u64);
    println!(
        "EventBus/reject/full bytes=8 attempts_per_batch={ATTEMPTS} ns_per_rejection={:.2} p95_batch_ns={} allocs={} reallocs={}",
        mean_ns(batches.iter().sum(), SAMPLES * ATTEMPTS),
        p95(&mut batches).as_nanos(),
        costs.allocations,
        costs.reallocations
    );
}
