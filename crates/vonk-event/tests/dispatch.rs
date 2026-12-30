use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use vonk_event::{
    ChannelConfig, CommitError, EventBus, PublishReason, RegisterError, Sequence, Start, Step,
    dispatcher::{Connection, Expected, MergeError, Outbox, Producer, ReentrantEmission, Signal},
};

const STEP: Step = Step::new(4, 2);
const FIRST: Producer = Producer {
    system_order: 1,
    partition_index: 0,
};
const SECOND: Producer = Producer {
    system_order: 1,
    partition_index: 1,
};
const LAST: Producer = Producer {
    system_order: 2,
    partition_index: 0,
};

struct Hit(u8);

#[test]
fn borrowed_byte_batch_survives_wrong_keys_and_stages_only_on_success() {
    let step = Step::new(1, 0);
    let key = Expected::of::<u8>(FIRST);
    assert_ne!(key, Expected::of::<u16>(FIRST));
    assert_ne!(key, Expected::of::<u8>(SECOND));
    let mut bus = EventBus::new();
    bus.register::<u8>(config(16)).unwrap();
    let mut out = Outbox::<u8>::new(step, FIRST, 16).unwrap();
    assert!(out.is_empty());
    out.push(1).unwrap();
    assert_eq!(
        bus.merge(step, &[Expected::of::<u8>(SECOND)], &mut [out.batch()]),
        Err(MergeError::Unexpected(key))
    );
    assert!(!out.is_empty());
    assert_eq!(bus.remaining_pending::<u8>(), Ok(16));
    bus.merge(step, &[key], &mut [out.batch()]).unwrap();
    assert!(out.is_empty());
    assert_eq!(bus.remaining_pending::<u8>(), Ok(15));
    let mut cursor = bus.subscribe::<u8>(Start::Now).unwrap();
    assert_eq!(bus.read(&mut cursor).unwrap().count(), 0);
    assert_eq!(bus.commit(Step::new(2, 0)), Err(CommitError::InvalidStep));
    bus.commit(step).unwrap();
    let event = bus.read(&mut cursor).unwrap().next().unwrap();
    assert_eq!(
        (event.step, event.producer, *event.event),
        (step, Some(FIRST), 1)
    );
    for value in 1..=16 {
        out.push(value).unwrap();
    }
    let refused = out.push(17).unwrap_err();
    assert_eq!((refused.event, refused.reason), (17, PublishReason::Full));
    assert_eq!(
        out.drain().collect::<Vec<_>>(),
        (1..=16).collect::<Vec<_>>()
    );
}

#[test]
fn byte_signal_connections_have_distinct_lifetimes() {
    let signal = Signal::<u8>::new();
    signal.emit(&0).unwrap();
    let log = Rc::new(RefCell::new(Vec::new()));
    let regular = signal.connect({
        let log = log.clone();
        move |value| log.borrow_mut().push(*value)
    });
    signal.emit(&1).unwrap();
    assert_eq!(*log.borrow(), [1]);
    let once = signal.connect_once({
        let log = log.clone();
        move |value| log.borrow_mut().push(*value + 10)
    });
    signal.emit(&2).unwrap();
    assert!(!once.disconnect());
    signal.emit(&3).unwrap();
    assert!(regular.disconnect());
    assert!(!regular.disconnect());
    signal.emit(&4).unwrap();
    assert_eq!(*log.borrow(), [1, 2, 12, 3]);
}

fn config(max_pending: usize) -> ChannelConfig {
    ChannelConfig {
        max_pending,
        history: 16,
    }
}

#[test]
fn shuffled_producers_yield_the_same_trace() {
    let expected = [SECOND, LAST, FIRST].map(Expected::of::<Hit>);
    for workers in [1, 2, 3] {
        for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0], [2, 1, 0]] {
            let mut bus = EventBus::new();
            bus.register::<Hit>(config(7)).unwrap();
            let mut reader = bus.subscribe::<Hit>(Start::Now).unwrap();
            bus.try_publish(Hit(0)).unwrap();
            let mut boxes = [FIRST, SECOND, LAST].map(|key| Outbox::new(STEP, key, 2).unwrap());
            std::thread::scope(|scope| {
                for (worker, slice) in boxes.chunks_mut(3_usize.div_ceil(workers)).enumerate() {
                    scope.spawn(move || {
                        for (index, outbox) in slice.iter_mut().enumerate() {
                            let partition = worker * 3_usize.div_ceil(workers) + index;
                            let first = u8::try_from(2 * partition + 1).unwrap();
                            outbox.push(Hit(first)).unwrap();
                            outbox.push(Hit(first + 1)).unwrap();
                        }
                    });
                }
            });
            let [a, b, c] = boxes.get_disjoint_mut(order).unwrap();
            bus.merge(STEP, &expected, &mut [a.batch(), b.batch(), c.batch()])
                .unwrap();
            assert!(boxes.iter().all(Outbox::is_empty));
            assert_eq!(bus.stats::<Hit>().unwrap().high_water, 7);
            assert_eq!(bus.read(&mut reader).unwrap().count(), 0);
            bus.commit(STEP).unwrap();
            let trace: Vec<_> = bus
                .read(&mut reader)
                .unwrap()
                .map(|r| (r.sequence, r.event.0, r.producer, r.step))
                .collect();
            assert_eq!(
                trace,
                [
                    (Sequence(0), 0, None, STEP),
                    (Sequence(1), 1, Some(FIRST), STEP),
                    (Sequence(2), 2, Some(FIRST), STEP),
                    (Sequence(3), 3, Some(SECOND), STEP),
                    (Sequence(4), 4, Some(SECOND), STEP),
                    (Sequence(5), 5, Some(LAST), STEP),
                    (Sequence(6), 6, Some(LAST), STEP),
                ]
            );
        }
    }
}

fn hits(step: Step, producer: Producer, value: u8) -> Outbox<Hit> {
    let mut outbox = Outbox::new(step, producer, 1).unwrap();
    outbox.push(Hit(value)).unwrap();
    outbox
}

#[test]
fn rejected_keys_keep_all_outboxes_for_retry() {
    let mut bus = EventBus::new();
    bus.register::<Hit>(config(2)).unwrap();
    let [a, b] = [FIRST, SECOND].map(Expected::of::<Hit>);
    let mut first = hits(STEP, FIRST, 1);
    let mut second = hits(STEP, SECOND, 2);
    let mut duplicate = hits(STEP, FIRST, 3);
    assert_eq!(
        bus.merge(STEP, &[a, b], &mut [first.batch()]),
        Err(MergeError::Missing(b))
    );
    assert_eq!(
        bus.merge(STEP, &[a, a], &mut [first.batch()]),
        Err(MergeError::Duplicate(a))
    );
    assert_eq!(
        bus.merge(STEP, &[a, b], &mut [first.batch(), duplicate.batch()]),
        Err(MergeError::Duplicate(a))
    );
    assert_eq!(
        bus.merge(STEP, &[a], &mut [first.batch(), second.batch()]),
        Err(MergeError::Unexpected(b))
    );
    assert_eq!(bus.remaining_pending::<Hit>(), Ok(2));
    assert!(!duplicate.is_empty());
    bus.merge(STEP, &[a, b], &mut [second.batch(), first.batch()])
        .unwrap();
    bus.commit(STEP).unwrap();
    let mut reader = bus.subscribe::<Hit>(Start::Oldest).unwrap();
    assert_eq!(
        bus.read(&mut reader)
            .unwrap()
            .map(|r| r.event.0)
            .collect::<Vec<_>>(),
        [1, 2]
    );
}

#[test]
fn mixed_topics_preflight_registration_and_combined_capacity_before_staging() {
    let mut bus = EventBus::new();
    bus.register::<bool>(config(2)).unwrap();
    let mut ready = Outbox::new(STEP, FIRST, 1).unwrap();
    ready.push(true).unwrap();
    let mut first = hits(STEP, FIRST, 1);
    let mut second = hits(STEP, SECOND, 2);
    let expected = [
        Expected::of::<bool>(FIRST),
        Expected::of::<Hit>(FIRST),
        Expected::of::<Hit>(SECOND),
    ];
    assert_eq!(
        bus.merge(
            STEP,
            &expected,
            &mut [ready.batch(), first.batch(), second.batch()]
        ),
        Err(MergeError::Unregistered(expected[1]))
    );
    bus.register::<Hit>(config(2)).unwrap();
    bus.try_publish(Hit(0)).unwrap();
    let before = bus.stats::<Hit>().unwrap();
    assert_eq!(
        bus.merge(
            STEP,
            &expected,
            &mut [ready.batch(), first.batch(), second.batch()]
        ),
        Err(MergeError::Full(expected[2]))
    );
    assert_eq!(bus.stats::<Hit>().unwrap(), before);
    assert_eq!(bus.remaining_pending::<bool>(), Ok(2));
    assert!(!ready.is_empty() && !first.is_empty() && !second.is_empty());
    bus.commit(Step::new(4, 1)).unwrap();
    bus.merge(
        STEP,
        &expected,
        &mut [second.batch(), ready.batch(), first.batch()],
    )
    .unwrap();
    assert!(ready.is_empty() && first.is_empty() && second.is_empty());
    bus.commit(STEP).unwrap();
    let mut reader = bus.subscribe::<Hit>(Start::Oldest).unwrap();
    assert_eq!(
        bus.read(&mut reader)
            .unwrap()
            .map(|r| r.event.0)
            .collect::<Vec<_>>(),
        [0, 1, 2]
    );
    let mut reader = bus.subscribe::<bool>(Start::Oldest).unwrap();
    assert!(*bus.read(&mut reader).unwrap().next().unwrap().event);
}

#[test]
fn merge_and_commit_must_agree_on_one_fresh_step() {
    let mut bus = EventBus::new();
    bus.register::<Hit>(config(3)).unwrap();
    let previous = Step::new(4, 1);
    let later = Step::new(5, 0);
    bus.commit(previous).unwrap();
    let mut stale = hits(previous, FIRST, 1);
    let mut current = hits(STEP, FIRST, 2);
    let mut future = hits(later, FIRST, 3);
    let expected = [Expected::of::<Hit>(FIRST)];
    assert_eq!(
        bus.merge(previous, &expected, &mut [stale.batch()]),
        Err(MergeError::InvalidStep)
    );
    assert_eq!(
        bus.merge(STEP, &expected, &mut [future.batch()]),
        Err(MergeError::InvalidStep)
    );
    assert!(!stale.is_empty() && !future.is_empty());
    bus.merge(STEP, &expected, &mut [current.batch()]).unwrap();
    assert_eq!(
        bus.merge(later, &expected, &mut [future.batch()]),
        Err(MergeError::InvalidStep)
    );
    assert_eq!(
        bus.merge(STEP, &expected, &mut [current.batch()]),
        Err(MergeError::InvalidStep)
    );
    assert_eq!(bus.commit(later), Err(CommitError::InvalidStep));
    let stats = bus.stats::<Hit>().unwrap();
    assert_eq!(
        (stats.pending, stats.committed, stats.step),
        (1, 0, Some(previous))
    );
    bus.commit(STEP).unwrap();
    bus.merge(later, &expected, &mut [future.batch()]).unwrap();
    bus.commit(later).unwrap();
    let mut reader = bus.subscribe::<Hit>(Start::Oldest).unwrap();
    assert_eq!(
        bus.read(&mut reader)
            .unwrap()
            .map(|r| (r.event.0, r.step))
            .collect::<Vec<_>>(),
        [(2, STEP), (3, later)]
    );
}

#[test]
fn outbox_preserves_rejections_and_reuses_storage_only_when_empty() {
    assert!(matches!(
        Outbox::<Hit>::new(STEP, FIRST, 0),
        Err(RegisterError::InvalidLimits)
    ));
    assert!(matches!(
        Outbox::<Hit>::new(STEP, FIRST, usize::MAX),
        Err(RegisterError::Reservation)
    ));
    let mut first = hits(STEP, FIRST, 1);
    let rejected = first.push(Hit(2)).unwrap_err();
    assert_eq!(
        (rejected.reason, rejected.event.0),
        (PublishReason::Full, 2)
    );
    let later = Step::new(5, 0);
    assert!(
        first
            .begin_step(later)
            .unwrap_err()
            .to_string()
            .contains("outbox")
    );
    let mut bus = EventBus::new();
    bus.register::<Hit>(config(1)).unwrap();
    let expected = [Expected::of::<Hit>(FIRST)];
    bus.merge(STEP, &expected, &mut [first.batch()]).unwrap();
    bus.commit(STEP).unwrap();
    first.begin_step(later).unwrap();
    first.push(rejected.event).unwrap();
    bus.merge(later, &expected, &mut [first.batch()]).unwrap();
    bus.commit(later).unwrap();
    let mut reader = bus.subscribe::<Hit>(Start::Oldest).unwrap();
    assert_eq!(
        bus.read(&mut reader)
            .unwrap()
            .map(|r| r.event.0)
            .collect::<Vec<_>>(),
        [1, 2]
    );
}

#[test]
fn stale_payloads_can_be_reclaimed_in_production_order_before_reuse() {
    let mut bus = EventBus::new();
    bus.register::<Hit>(config(2)).unwrap();
    bus.commit(STEP).unwrap();
    let mut outbox = Outbox::new(STEP, SECOND, 2).unwrap();
    outbox.push(Hit(7)).unwrap();
    outbox.push(Hit(4)).unwrap();
    let expected = [Expected::of::<Hit>(SECOND)];
    assert_eq!(
        bus.merge(STEP, &expected, &mut [outbox.batch()]),
        Err(MergeError::InvalidStep)
    );
    assert_eq!(outbox.drain().map(|hit| hit.0).collect::<Vec<_>>(), [7, 4]);
    let next = Step::new(4, 3);
    outbox.begin_step(next).unwrap();
    bus.merge(next, &expected, &mut [outbox.batch()]).unwrap();
    let mismatch = bus.commit(Step::new(5, 0)).unwrap_err();
    assert!(mismatch.to_string().contains("merged"));
    bus.commit(next).unwrap();
    assert_eq!(bus.stats::<Hit>().unwrap().accepted, 0);
}

#[test]
fn merge_errors_identify_the_topic_and_logical_producer() {
    let key = Expected::of::<Hit>(SECOND);
    for (error, reason) in [
        (MergeError::Duplicate(key), "duplicate"),
        (MergeError::Missing(key), "missing"),
        (MergeError::Unexpected(key), "unexpected"),
        (MergeError::Unregistered(key), "register"),
        (MergeError::Full(key), "capacity"),
    ] {
        let message = error.to_string();
        assert!(message.contains(reason));
        assert!(message.contains("Hit"));
        assert!(message.contains("system 1, partition 1"));
    }
    assert!(MergeError::InvalidStep.to_string().contains("step"));
    assert!(ReentrantEmission.to_string().contains("signal"));
}

#[test]
fn disconnect_before_turn_skips_listener() {
    let signal = Signal::new();
    let later = Rc::new(RefCell::new(None::<Connection<u8>>));
    let trace = Rc::new(RefCell::new(Vec::new()));
    let first = signal.connect({
        let later = later.clone();
        let trace = trace.clone();
        move |event| {
            trace.borrow_mut().push((1, *event));
            assert!(later.borrow().as_ref().unwrap().disconnect());
        }
    });
    *later.borrow_mut() = Some(signal.connect(|_| panic!("disconnected listener ran")));
    let _last = signal.connect({
        let trace = trace.clone();
        move |event| trace.borrow_mut().push((3, *event))
    });
    signal.emit(&4).unwrap();
    assert!(!later.borrow().as_ref().unwrap().disconnect());
    drop(first);
    signal.emit(&5).unwrap();
    assert_eq!(*trace.borrow(), [(1, 4), (3, 4), (3, 5)]);
}

#[test]
fn one_shot_disconnects_before_call_and_added_listener_waits_for_next_emit() {
    let signal = Rc::new(Signal::new());
    let token = Rc::new(RefCell::new(None::<Connection<u8>>));
    let added = Rc::new(RefCell::new(None));
    let trace = Rc::new(RefCell::new(Vec::new()));
    *token.borrow_mut() = Some(signal.connect_once({
        let token = token.clone();
        let weak = Rc::downgrade(&signal);
        let added = added.clone();
        let trace = trace.clone();
        move |event| {
            assert!(!token.borrow().as_ref().unwrap().disconnect());
            trace.borrow_mut().push((1, *event));
            *added.borrow_mut() = Some(weak.upgrade().unwrap().connect(move |event| {
                trace.borrow_mut().push((3, *event));
            }));
        }
    }));
    let _regular = signal.connect({
        let trace = trace.clone();
        move |event| trace.borrow_mut().push((2, *event))
    });
    signal.emit(&4).unwrap();
    signal.emit(&5).unwrap();
    assert_eq!(*trace.borrow(), [(1, 4), (2, 4), (2, 5), (3, 5)]);
}

#[test]
fn reentrant_emission_is_rejected_only_on_the_active_signal() {
    let outer = Rc::new(Signal::new());
    let inner = Signal::new();
    let calls = Rc::new(Cell::new(0));
    let _inner = inner.connect({
        let calls = calls.clone();
        move |n| calls.set(calls.get() + n)
    });
    let _outer = outer.connect({
        let weak = Rc::downgrade(&outer);
        move |n| {
            if *n > 0 {
                assert_eq!(weak.upgrade().unwrap().emit(&0), Err(ReentrantEmission));
            }
            inner.emit(n).unwrap();
        }
    });
    outer.emit(&1).unwrap();
    outer.emit(&2).unwrap();
    assert_eq!(calls.get(), 3);
}

#[test]
fn unwinding_clears_the_guard_without_restoring_a_one_shot() {
    let signal = Signal::new();
    let _once = signal.connect_once(|_| panic!("one shot"));
    let calls = Rc::new(Cell::new(0));
    let _regular = signal.connect({
        let calls = calls.clone();
        move |()| {
            if calls.replace(calls.get() + 1) == 0 {
                panic!("regular listener");
            }
        }
    });
    for count in [0, 1] {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| signal.emit(&()))).is_err()
        );
        assert_eq!(calls.get(), count);
    }
    signal.emit(&()).unwrap();
    assert_eq!(calls.get(), 2);
}

#[test]
fn teardown_releases_captures_before_token_drop() {
    let captured = Rc::new(());
    let signal = Signal::default();
    let token = signal.connect({
        let captured = captured.clone();
        move |()| {
            let _ = &captured;
        }
    });
    assert_eq!(Rc::strong_count(&captured), 2);
    drop(signal);
    assert_eq!(Rc::strong_count(&captured), 1);
    assert!(!token.disconnect());
    drop(token);
}

#[test]
fn queued_bytes_must_be_drained_before_retagging_the_producer() {
    let step = Step::new(1, 0);
    let next = Step::new(2, 0);
    let mut out = Outbox::<u8>::new(step, FIRST, 16).unwrap();
    assert!(out.is_empty());
    out.push(7).unwrap();
    out.push(4).unwrap();
    assert!(!out.is_empty());
    assert!(out.begin_step(next).is_err());
    assert_eq!(out.drain().collect::<Vec<_>>(), [7, 4]);
    assert!(out.is_empty());
    out.begin_step(next).unwrap();
    out.push(9).unwrap();
    let mut bus = EventBus::new();
    bus.register::<u8>(config(16)).unwrap();
    bus.merge(next, &[Expected::of::<u8>(FIRST)], &mut [out.batch()])
        .unwrap();
    assert!(out.is_empty());
    bus.commit(next).unwrap();
    let mut cursor = bus.subscribe::<u8>(Start::Oldest).unwrap();
    let records: Vec<_> = bus
        .read(&mut cursor)
        .unwrap()
        .map(|r| (r.step, *r.event))
        .collect();
    assert_eq!(records, [(next, 9)]);
}
