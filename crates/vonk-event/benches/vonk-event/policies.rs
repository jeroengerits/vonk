use super::{ALLOCATOR, SAMPLES, WARMUP, mean_ns, p95};
use stats_alloc::{Region, Stats};
use std::{
    cell::Cell,
    hint::black_box,
    rc::Rc,
    time::{Duration, Instant},
};
use vonk_event::{
    ChannelConfig, EventBus, Producer, Start, Step,
    dispatcher::{Expected, Outbox, Signal},
    filter,
    middleware::PublishPipeline,
    scheduler::{ScheduleHandle, TickScheduler},
};

const BATCH: usize = 1_024;

pub(super) fn run() {
    let input: Vec<u64> = (0..BATCH as u64).collect();
    println!("policies: u64 inputs=0..{BATCH} warmup={WARMUP} samples={SAMPLES}");
    println!(
        "operation,ns_per_input,p95_batch_ns,total_allocs,total_reallocs,total_frees,total_bytes_allocated,total_bytes_freed"
    );
    for producers in [1, 8] {
        merge(&input, producers);
    }
    for listeners in [0, 1, 8, 32] {
        signal(&input, listeners);
    }
    filters(&input);
    pipelines(&input);
    scheduler(&input);
    for enabled in [false, true] {
        let mut bus = bus();
        let mut inspector = enabled.then(|| {
            vonk_event::diagnostics::Inspector::<u64>::new(&bus, Start::Now, BATCH).unwrap()
        });
        measure(&format!("EventBus/inspection/{enabled}"), |tick| {
            timed(|| {
                for value in &input {
                    bus.try_publish(*value).unwrap();
                }
                bus.commit(Step::new(tick, 0)).unwrap();
                if let Some(observer) = &mut inspector {
                    observer.poll(&bus, .., None).unwrap();
                    black_box(observer.entries().len());
                }
            })
        });
    }
}

fn timed(operation: impl FnOnce()) -> (Duration, Stats) {
    let region = Region::new(ALLOCATOR);
    let start = Instant::now();
    operation();
    (start.elapsed(), region.change())
}

fn measure(name: &str, mut batch: impl FnMut(u64) -> (Duration, Stats)) {
    for tick in 0..WARMUP {
        batch(tick);
    }
    let mut batches = [Duration::ZERO; SAMPLES];
    let mut totals = Stats::default();
    for (tick, elapsed) in (WARMUP..).zip(&mut batches) {
        let (duration, stats) = batch(tick);
        *elapsed = duration;
        totals.allocations += stats.allocations;
        totals.reallocations += stats.reallocations;
        totals.deallocations += stats.deallocations;
        totals.bytes_allocated += stats.bytes_allocated;
        totals.bytes_deallocated += stats.bytes_deallocated;
    }
    println!(
        "{name},{:.2},{},{},{},{},{},{}",
        mean_ns(batches.iter().sum(), SAMPLES * BATCH),
        p95(&mut batches).as_nanos(),
        totals.allocations,
        totals.reallocations,
        totals.deallocations,
        totals.bytes_allocated,
        totals.bytes_deallocated
    );
}

fn bus() -> EventBus {
    let mut bus = EventBus::new();
    bus.register::<u64>(ChannelConfig {
        max_pending: BATCH,
        history: BATCH,
    })
    .unwrap();
    bus
}

fn merge(input: &[u64], producers: usize) {
    let mut bus = bus();
    let mut reader = bus.subscribe::<u64>(Start::Now).unwrap();
    let width = BATCH / producers;
    let keys: Vec<_> = (0..producers as u32)
        .map(|partition_index| Producer {
            system_order: 0,
            partition_index,
        })
        .collect();
    let expected: Vec<_> = keys.iter().copied().map(Expected::of::<u64>).collect();
    let mut outboxes: Vec<_> = keys
        .iter()
        .map(|&key| Outbox::new(Step::new(0, 0), key, width).unwrap())
        .collect();
    measure(&format!("EventBus/merge/{producers}"), |tick| {
        let step = Step::new(tick, 0);
        for (outbox, chunk) in outboxes.iter_mut().zip(input.chunks_exact(width)) {
            outbox.begin_step(step).unwrap();
            for &event in chunk {
                outbox.push(event).unwrap();
            }
        }
        let mut batches: Vec<_> = outboxes.iter_mut().rev().map(Outbox::batch).collect();
        let sample = timed(|| bus.merge(step, &expected, &mut batches).unwrap());
        bus.commit(step).unwrap();
        let records = bus.read(&mut reader).unwrap();
        assert_eq!(records.len(), BATCH);
        for (i, record) in records.enumerate() {
            assert_eq!(
                (*record.event, record.producer),
                (input[i], Some(keys[i / width]))
            );
        }
        sample
    });
}

fn signal(input: &[u64], listeners: usize) {
    let signal = Signal::new();
    let calls = Rc::new(Cell::new(0));
    let _connections: Vec<_> = (0..listeners)
        .map(|_| {
            let calls = Rc::clone(&calls);
            signal.connect(move |event| {
                black_box(event);
                calls.set(calls.get() + 1);
            })
        })
        .collect();
    measure(&format!("Signal/emit/{listeners}"), |_| {
        calls.set(0);
        let sample = timed(|| {
            for event in black_box(input) {
                signal.emit(event).unwrap();
            }
        });
        assert_eq!(calls.get(), BATCH * listeners);
        sample
    });
}

fn filters(input: &[u64]) {
    let mut bus = bus();
    for &event in input {
        bus.try_publish(event).unwrap();
    }
    bus.commit(Step::new(0, 0)).unwrap();
    for (case, threshold) in [("sparse", 1), ("dense", 63)] {
        measure(&format!("Read/filter/{case}"), |_| {
            let mut reader = bus.subscribe::<u64>(Start::Oldest).unwrap();
            let mut matches = 0;
            let sample = timed(|| {
                let records = bus.read(&mut reader).unwrap();
                for record in records.filter(filter::payload(|&event| event % 64 < threshold)) {
                    black_box(record.event);
                    matches += 1;
                }
            });
            assert_eq!(matches, BATCH / 64 * threshold as usize);
            assert_eq!(bus.read(&mut reader).unwrap().len(), 0);
            sample
        });
    }
}

fn pipelines(input: &[u64]) {
    let mut checked = PublishPipeline::<u64>::new();
    checked.add_rule("range", |&value| {
        if value < 2_048 {
            Ok(())
        } else {
            Err("out of range")
        }
    });
    checked.add_rule("reserved", |&value| {
        if value == 1_234 {
            Err("reserved value")
        } else {
            Ok(())
        }
    });
    for (case, mut pipeline) in [("empty", PublishPipeline::new()), ("two_rules", checked)] {
        let mut bus = bus();
        measure(&format!("PublishPipeline/try_publish/{case}"), |tick| {
            let mut publisher = bus.publisher().unwrap();
            let sample = timed(|| {
                for &event in black_box(input) {
                    pipeline.try_publish(&mut publisher, event).unwrap();
                }
            });
            assert_eq!(publisher.remaining_pending(), 0);
            bus.commit(Step::new(tick, 0)).unwrap();
            sample
        });
    }
}

fn scheduler(input: &[u64]) {
    let deadlines: Vec<_> = input.iter().map(|&i| (1 + (17 * i + 7) % 64, i)).collect();
    let mut ordered = deadlines.clone();
    ordered.sort_unstable();
    let mut queue = TickScheduler::new(BATCH);
    let mut handles = Vec::with_capacity(BATCH);
    let fill = |queue: &mut TickScheduler<u64>, handles: &mut Vec<ScheduleHandle>, base| {
        for &(offset, command) in black_box(&deadlines) {
            handles.push(queue.schedule_at(base + offset, command).unwrap());
        }
    };
    measure("TickScheduler/schedule_at", |_| {
        handles.clear();
        let sample = timed(|| fill(&mut queue, &mut handles, 0));
        for (i, handle) in handles.iter().enumerate() {
            assert_eq!(queue.cancel(handle), Some(input[i]));
        }
        sample
    });
    measure("TickScheduler/cancel", |_| {
        handles.clear();
        fill(&mut queue, &mut handles, 0);
        let mut cancelled = 0;
        let sample = timed(|| {
            for handle in &handles {
                if black_box(queue.cancel(handle)).is_some() {
                    cancelled += 1;
                }
            }
        });
        assert_eq!(cancelled, BATCH);
        sample
    });
    measure("TickScheduler/advance_to", |tick| {
        let base = tick * 64;
        handles.clear();
        fill(&mut queue, &mut handles, base);
        let mut due = Vec::new();
        let sample = timed(|| due = queue.advance_to(base + 64).unwrap());
        assert!(
            due.iter()
                .copied()
                .eq(ordered.iter().map(|&(_, command)| command))
        );
        sample
    });
}
