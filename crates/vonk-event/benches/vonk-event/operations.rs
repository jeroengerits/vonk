use criterion::Criterion;
use std::hint::black_box;
use std::time::{Duration, Instant};
use vonk_event::{
    ChannelConfig, EventBus, Producer, Start, Step,
    diagnostics::Inspector,
    dispatcher::{Batch, Expected, Outbox, Signal},
    filter,
    middleware::PublishPipeline,
    scheduler::TickScheduler,
};
fn time_merges(count: u64, mut merge: impl FnMut(&mut EventBus, &mut [Batch<'_>])) -> Duration {
    let mut elapsed = Duration::ZERO;
    for _ in 0..count {
        let mut bus = registered();
        let mut out = outbox();
        let mut batches = [out.batch()];
        let start = Instant::now();
        merge(&mut bus, &mut batches);
        elapsed += start.elapsed();
    }
    elapsed
}

fn time_publications(
    mut count: u64,
    mut publish: impl FnMut(&mut vonk_event::Publisher<'_, u8>),
) -> Duration {
    let mut elapsed = Duration::ZERO;
    while count > 0 {
        let mut bus = registered();
        let mut publisher = bus.publisher::<u8>().unwrap();
        let batch = count.min(publisher.remaining_pending() as u64);
        let start = Instant::now();
        for _ in 0..batch {
            publish(&mut publisher);
        }
        elapsed += start.elapsed();
        count -= batch;
    }
    elapsed
}

fn registered() -> EventBus {
    let mut bus = EventBus::new();
    bus.register::<u8>(ChannelConfig {
        max_pending: 16,
        history: 16,
    })
    .unwrap();
    bus
}
fn loaded() -> EventBus {
    let mut bus = registered();
    bus.try_publish(1u8).unwrap();
    bus.commit(Step::new(1, 0)).unwrap();
    bus
}
fn outbox() -> Outbox<u8> {
    let mut out = Outbox::new(
        Step::new(1, 0),
        Producer {
            system_order: 1,
            partition_index: 0,
        },
        16,
    )
    .unwrap();
    out.push(1).unwrap();
    out
}
fn positive(value: &u8) -> Result<(), &'static str> {
    if *value > 0 { Ok(()) } else { Err("zero") }
}

pub fn bench(c: &mut Criterion) {
    bus(c);
    queue(c);
    rules(c);
    scheduler(c);
}

#[path = "../../tests/support/lag.rs"]
mod lag;

fn bus(c: &mut Criterion) {
    let bus = loaded();
    let step = Step::new(1, 0);
    let inspector = || Inspector::<u8>::new(&bus, Start::Oldest, 16).unwrap();
    let mut view = inspector();
    view.poll(&bus, .., None).unwrap();
    let cursor = || bus.subscribe::<u8>(Start::Oldest).unwrap();
    let reader = bus.reader::<u8>().unwrap();
    let producer = Producer {
        system_order: 1,
        partition_index: 0,
    };
    let mut sending = registered();
    let mut publisher = sending.publisher::<u8>().unwrap();
    c.bench_function("Step/new", |b| b.iter(|| Step::new(black_box(1), 0)));
    c.bench_function("EventBus/discard", |b| {
        b.iter_batched(
            || {
                let mut bus = registered();
                for _ in 0..16 {
                    bus.try_publish(1u8).unwrap();
                }
                let error = bus.try_publish(2u8).unwrap_err();
                (bus, error)
            },
            |(mut bus, error)| {
                bus.discard(error);
                bus
            },
            criterion::BatchSize::SmallInput,
        )
    });
    let mut missing = registered();
    missing.try_publish(1u16).unwrap_err();
    c.bench_function("EventBus/unregistered_attempts", |b| {
        b.iter(|| black_box(&missing).unregistered_attempts())
    });
    c.bench_function("EventBus/recover", |b| {
        b.iter_batched_ref(
            lag::lagged,
            |(bus, cursor, _)| bus.recover(cursor, Start::Now),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EventBus/publisher", |b| {
        b.iter_batched_ref(
            registered,
            |bus| bus.publisher::<u8>().is_ok(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("EventBus/reader", |b| {
        b.iter(|| black_box(&bus).reader::<u8>())
    });
    let expected = [Expected::of::<u8>(producer)];
    c.bench_function("EventBus/merge", |b| {
        b.iter_custom(|count| {
            time_merges(count, |bus, batches| {
                bus.merge(step, &expected, batches).unwrap()
            })
        })
    });
    c.bench_function("Publisher/try_publish", |b| {
        b.iter_custom(|count| {
            time_publications(count, |publisher| {
                publisher.try_publish(black_box(1)).unwrap()
            })
        })
    });
    publisher.try_publish(0).unwrap();
    publisher.try_publish(1).unwrap();
    c.bench_function("Publisher/remaining_pending", |b| {
        b.iter(|| black_box(&publisher).remaining_pending())
    });
    c.bench_function("TopicReader/read", |b| {
        b.iter_batched_ref(
            cursor,
            |s| {
                reader
                    .read(s)
                    .unwrap()
                    .map(|r| u32::from(*r.event))
                    .sum::<u32>()
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Inspector/new", |b| {
        b.iter(|| Inspector::<u8>::new(black_box(&bus), Start::Oldest, 16))
    });
    c.bench_function("Inspector/entries", |b| {
        b.iter(|| {
            for entry in black_box(&view).entries() {
                black_box(entry);
            }
        })
    });
    c.bench_function("Inspector/stats", |b| b.iter(|| black_box(&view).stats()));
    c.bench_function("Inspector/recover", |b| {
        b.iter_batched_ref(
            lag::lagged,
            |(bus, _, inspector)| inspector.recover(bus),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Inspector/poll", |b| {
        b.iter_batched_ref(
            inspector,
            |i| i.poll(&bus, .., None),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Inspector/poll_with_preview", |b| {
        b.iter_batched_ref(
            inspector,
            |i| i.poll_with_preview(&bus, .., None, 8, |e, w| write!(w, "{e}")),
            criterion::BatchSize::SmallInput,
        )
    });
}

fn queue(c: &mut Criterion) {
    let producer = Producer {
        system_order: 1,
        partition_index: 0,
    };
    let step = Step::new(1, 0);
    let pending = outbox();
    let bus = loaded();
    let mut cursor = bus.subscribe::<u8>(Start::Oldest).unwrap();
    let entry = bus.read(&mut cursor).unwrap().next().unwrap();
    let mut payload = filter::payload(|e: &u8| *e > 0);
    let mut target = filter::target(1, |e: &u8| *e);
    let steps = filter::steps(step..);
    c.bench_function("Expected/of", |b| {
        b.iter(|| Expected::of::<u8>(black_box(producer)))
    });
    c.bench_function("Outbox/new", |b| {
        b.iter(|| Outbox::<u8>::new(black_box(step), producer, 16))
    });
    c.bench_function("Outbox/is_empty", |b| {
        b.iter(|| black_box(&pending).is_empty())
    });
    c.bench_function("Outbox/push", |b| {
        b.iter_batched_ref(
            outbox,
            |out| out.push(2u8),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Outbox/drain", |b| {
        b.iter_batched_ref(
            || {
                let mut out = Outbox::new(step, producer, 16).unwrap();
                out.push(7u8).unwrap();
                out.push(4).unwrap();
                out
            },
            |out| {
                out.drain().for_each(|event| {
                    black_box(event);
                })
            },
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Outbox/batch", |b| {
        b.iter_batched_ref(
            outbox,
            |out| {
                black_box(out.batch());
            },
            criterion::BatchSize::SmallInput,
        )
    });
    let next_step = Step::new(2, 0);
    c.bench_function("Outbox/begin_step", |b| {
        b.iter_batched_ref(
            || Outbox::<u8>::new(step, producer, 16).unwrap(),
            |out| out.begin_step(next_step),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Filter/payload", |b| {
        b.iter(|| filter::payload(black_box(|e: &u8| *e > 0)))
    });
    c.bench_function("Filter/target", |b| {
        b.iter(|| filter::target(black_box(1), |e: &u8| *e))
    });
    c.bench_function("Filter/steps", |b| {
        b.iter(|| filter::steps::<u8>(black_box(step..)))
    });
    c.bench_function("Filter/payload/apply", |b| {
        b.iter(|| payload(black_box(&entry)))
    });
    c.bench_function("Filter/target/apply", |b| {
        b.iter(|| target(black_box(&entry)))
    });
    c.bench_function("Filter/steps/apply", |b| {
        b.iter(|| steps(black_box(&entry)))
    });
    let expected: Vec<_> = (0..32)
        .map(|tick| vonk_event::trace::TraceEntry {
            topic: 1,
            step: Step::new(tick, 0),
            sequence: vonk_event::Sequence(tick),
            payload: vec![1],
        })
        .collect();
    let mut actual = expected.clone();
    actual[31].payload[0] = 2;
    c.bench_function("Trace/first_difference/last", |b| {
        b.iter(|| vonk_event::trace::first_difference(black_box(&expected), &actual))
    });
}

fn rules(c: &mut Criterion) {
    let signal = Signal::<u8>::new();
    let _connection = signal.connect(|e| {
        black_box(*e);
    });
    let pipeline = || {
        let mut p = PublishPipeline::<u8>::new();
        p.add_rule("positive", positive);
        p
    };
    let mut rules = pipeline();
    rules.add_rule("cap", |v| if *v <= 10 { Ok(()) } else { Err("over cap") });
    let mut bus = registered();
    let mut publisher = bus.publisher().unwrap();
    for event in [0, 11, 12] {
        rules.try_publish(&mut publisher, event).unwrap_err();
    }
    c.bench_function("Signal/new", |b| b.iter(Signal::<u8>::new));
    c.bench_function("Signal/connect", |b| {
        b.iter_batched_ref(
            Signal::<u8>::new,
            |s| s.connect(|_| {}),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Signal/connect_once", |b| {
        b.iter_batched_ref(
            Signal::<u8>::new,
            |s| s.connect_once(|_| {}),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("Signal/emit", |b| b.iter(|| signal.emit(black_box(&1))));
    c.bench_function("Connection/disconnect", |b| {
        b.iter_batched_ref(
            || {
                let s = Signal::<u8>::new();
                let handle = s.connect(|_| {});
                (s, handle)
            },
            |(_, h)| h.disconnect(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("PublishPipeline/new", |b| {
        b.iter(PublishPipeline::<u8>::new)
    });
    c.bench_function("PublishPipeline/add_rule", |b| {
        b.iter_batched_ref(
            PublishPipeline::<u8>::new,
            |p| p.add_rule("positive", positive),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("PublishPipeline/rejected", |b| {
        b.iter(|| black_box(&rules).rejected())
    });
    c.bench_function("PublishPipeline/rule_rejections", |b| {
        b.iter(|| {
            black_box(&rules).rule_rejections().for_each(|entry| {
                black_box(entry);
            })
        })
    });
    c.bench_function("PublishPipeline/try_publish", |b| {
        let mut rules = pipeline();
        b.iter_custom(|count| {
            time_publications(count, |publisher| {
                rules.try_publish(publisher, black_box(1)).unwrap()
            })
        })
    });
}

#[path = "../../tests/support/clock.rs"]
mod clock;

fn scheduler(c: &mut Criterion) {
    use clock::pending;
    let (schedule, handle) = pending();
    c.bench_function("TickScheduler/new", |b| {
        b.iter(|| TickScheduler::<u8>::new(black_box(16)))
    });
    c.bench_function("TickScheduler/schedule_at", |b| {
        b.iter_batched_ref(
            clock::at_four,
            |s| s.schedule_at(7, 20).unwrap(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("TickScheduler/schedule_after", |b| {
        b.iter_batched_ref(
            clock::at_four,
            |s| s.schedule_after(3, 10).unwrap(),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("TickScheduler/cancel", |b| {
        b.iter_batched_ref(
            pending,
            |(s, h)| s.cancel(h),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("TickScheduler/advance_to", |b| {
        b.iter_batched_ref(
            pending,
            |(s, _)| s.advance_to(7),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("TickScheduler/handles", |b| {
        b.iter(|| {
            black_box(&schedule).handles().for_each(|handle| {
                black_box(handle);
            })
        })
    });
    c.bench_function("TickScheduler/checkpoint", |b| {
        b.iter(|| black_box(&schedule).checkpoint())
    });
    c.bench_function("TickScheduler/restore", |b| {
        b.iter_batched(
            || schedule.checkpoint(),
            |image| TickScheduler::restore(16, image),
            criterion::BatchSize::SmallInput,
        )
    });
    c.bench_function("ScheduleHandle/sequence", |b| {
        b.iter(|| black_box(&handle).sequence())
    });
}
