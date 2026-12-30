use std::{cell::RefCell, error::Error, rc::Rc};
use vonk_event::middleware::{PipelineError, PublishPipeline};
use vonk_event::{
    ChannelConfig, Event, EventBus, PublishError, PublishReason, ReadError, Sequence, Start, Step,
    filter,
};

#[test]
fn byte_predicates_distinguish_value_equality_and_inclusive_step_bounds() {
    let mut bus = topic::<u8>(16);
    let step = Step::new(1, 0);
    for (at, value) in [
        (Step::new(0, u16::MAX), 2u8),
        (step, 1),
        (Step::new(1, 1), 0),
    ] {
        bus.try_publish(value).unwrap();
        bus.commit(at).unwrap();
    }
    let mut cursor = bus.subscribe::<u8>(Start::Oldest).unwrap();
    let mut positive = filter::payload(|e: &u8| *e > 0);
    let mut target = filter::target(1, |e: &u8| *e);
    let steps = filter::steps(step..);
    let outcomes: Vec<_> = bus
        .read(&mut cursor)
        .unwrap()
        .map(|r| (positive(&r), target(&r), steps(&r)))
        .collect();
    assert_eq!(
        outcomes,
        [
            (true, false, false),
            (true, true, true),
            (false, false, true)
        ]
    );
}

fn topic<E: Event>(capacity: usize) -> EventBus {
    let mut bus = EventBus::new();
    bus.register::<E>(ChannelConfig {
        max_pending: capacity,
        history: capacity,
    })
    .unwrap();
    bus
}

#[test]
fn filtered_read_advances_only_the_scanning_reader() {
    let mut bus = topic::<u16>(4);
    let mut scanning = bus.subscribe::<u16>(Start::Now).unwrap();
    let mut audit = bus.subscribe::<u16>(Start::Now).unwrap();
    for damage in [1_u16, 5, 2, 8] {
        bus.try_publish(damage).unwrap();
    }
    bus.commit(Step::new(1, 0)).unwrap();

    let mut inspected = Vec::new();
    let first = bus
        .read(&mut scanning)
        .unwrap()
        .find(filter::payload(|damage| {
            inspected.push(*damage);
            *damage >= 5
        }))
        .unwrap();
    assert_eq!(inspected, [1, 5]);
    assert_eq!(first.sequence, Sequence(1));
    let suffix: Vec<_> = bus.read(&mut scanning).unwrap().map(|r| *r.event).collect();
    assert_eq!(suffix, [2, 8]);
    let all: Vec<_> = bus.read(&mut audit).unwrap().map(|r| r.event).collect();
    assert_eq!(all, [&1, &5, &2, &8]);
    assert!(std::ptr::eq(first.event, all[1]));
}

#[test]
fn unpolled_filter_preserves_history_and_no_match_consumes_it() {
    let mut bus = topic::<u16>(1);
    bus.try_publish(3_u16).unwrap();
    bus.commit(Step::new(1, 0)).unwrap();
    let mut cursor = bus.subscribe::<u16>(Start::Oldest).unwrap();
    let reader = bus.reader::<u16>().unwrap();
    {
        let _unpolled = reader
            .read(&mut cursor)
            .unwrap()
            .filter(filter::payload(|_| panic!()));
    }
    assert_eq!(reader.read(&mut cursor).unwrap().len(), 1);
    assert_eq!(
        reader
            .read(&mut cursor)
            .unwrap()
            .filter(filter::payload(|n| *n == 4))
            .count(),
        0
    );
    assert_eq!(reader.read(&mut cursor).unwrap().len(), 0);
}

#[test]
fn lag_precedes_predicates_and_requires_explicit_recovery() {
    let mut bus = topic::<u16>(1);
    let mut cursor = bus.subscribe::<u16>(Start::Now).unwrap();
    for tick in 1..=2 {
        bus.try_publish(1_u16).unwrap();
        bus.commit(Step::new(tick, 0)).unwrap();
    }
    for _ in 0..2 {
        let scan = bus
            .read(&mut cursor)
            .map(|read| read.filter(filter::payload(|_| panic!())).count());
        assert_eq!(scan, Err(ReadError::Lagged { missed: 1 }));
    }
    assert_eq!(bus.recover(&mut cursor, Start::Oldest), Ok(1));
    assert_eq!(
        bus.read(&mut cursor)
            .unwrap()
            .filter(filter::payload(|_| true))
            .count(),
        1
    );
}

#[test]
fn step_bounds_compare_tick_then_phase_and_scan_through_nonmatches() {
    let mut bus = topic::<u16>(5);
    for (tick, phase) in [(7, 9), (7, 10), (7, 11), (8, 0), (8, 1)] {
        bus.try_publish(phase).unwrap();
        bus.commit(Step::new(tick, phase)).unwrap();
    }
    let mut cursor = bus.subscribe::<u16>(Start::Oldest).unwrap();
    let phases: Vec<_> = bus
        .read(&mut cursor)
        .unwrap()
        .filter(filter::steps(Step::new(7, 10)..Step::new(8, 1)))
        .map(|r| r.step.phase)
        .collect();
    assert_eq!(phases, [10, 11, 0]);
    assert_eq!(bus.read(&mut cursor).unwrap().len(), 0);

    let mut inclusive = bus.subscribe::<u16>(Start::Oldest).unwrap();
    let phases: Vec<_> = bus
        .read(&mut inclusive)
        .unwrap()
        .filter(filter::steps(..=Step::new(7, 10)))
        .map(|r| r.step.phase)
        .collect();
    assert_eq!(phases, [9, 10]);
}

#[test]
fn target_compares_the_entire_handle_after_slot_reuse() {
    #[derive(PartialEq, Eq, Clone, Copy)]
    struct Entity {
        slot: u32,
        generation: u32,
    }
    struct Hit {
        target: Entity,
    }

    let current = Entity {
        slot: 2,
        generation: 1,
    };
    let mut bus = topic::<Hit>(4);
    for target in [
        Entity {
            generation: 0,
            ..current
        },
        current,
        Entity { slot: 3, ..current },
        current,
    ] {
        bus.try_publish(Hit { target }).unwrap();
    }
    bus.commit(Step::new(2, 1)).unwrap();
    let mut cursor = bus.subscribe::<Hit>(Start::Oldest).unwrap();
    let matches: Vec<_> = bus
        .read(&mut cursor)
        .unwrap()
        .filter(filter::target(current, |hit: &Hit| hit.target))
        .map(|r| r.sequence)
        .collect();
    assert_eq!(matches, [Sequence(1), Sequence(3)]);
}

struct Input(Box<str>);

#[test]
fn first_denial_returns_payload_without_staging() {
    let mut bus = topic::<Input>(1);
    let before = bus.stats::<Input>().unwrap();
    let mut pipeline = PublishPipeline::<Input>::new();
    let visits = Rc::new(RefCell::new(Vec::new()));
    let trace = Rc::clone(&visits);
    pipeline.add_rule("present", move |event| {
        trace.borrow_mut().push("present");
        assert_eq!(&*event.0, "private input");
        Ok(())
    });
    let trace = Rc::clone(&visits);
    pipeline.add_rule("turn", move |_| {
        trace.borrow_mut().push("turn");
        Err("out of turn")
    });
    pipeline.add_rule("late", |_| panic!("checked past the first denial"));

    let input = Input("private input".into());
    let address = input.0.as_ptr();
    let failure = pipeline
        .try_publish(&mut bus.publisher().unwrap(), input)
        .unwrap_err();
    assert_eq!(visits.borrow().as_slice(), ["present", "turn"]);
    assert_eq!(bus.stats::<Input>().unwrap(), before);
    assert!(failure.source().is_none());
    assert!(failure.to_string().contains("turn"));
    assert!(failure.to_string().contains("out of turn"));
    assert!(!format!("{failure} {failure:?}").contains("private input"));
    let PipelineError::Denied {
        event,
        rule,
        reason,
    } = failure
    else {
        panic!("denied input reached the publisher");
    };
    assert_eq!((rule, reason), ("turn", "out of turn"));
    assert_eq!(event.0.as_ptr(), address);
    assert_eq!(&*event.0, "private input");
}

#[test]
fn approved_checks_run_once_and_stage_one_record() {
    let mut bus = topic::<u16>(2);
    let mut pipeline = PublishPipeline::<u16>::new();
    let visits = Rc::new(RefCell::new(Vec::new()));
    for rule in ["turn", "alive"] {
        let trace = Rc::clone(&visits);
        pipeline.add_rule(rule, move |event| {
            trace.borrow_mut().push((rule, *event));
            Ok(())
        });
    }
    let mut cursor = bus.subscribe::<u16>(Start::Now).unwrap();
    pipeline
        .try_publish(&mut bus.publisher().unwrap(), 9)
        .unwrap();
    assert_eq!(visits.borrow().as_slice(), [("turn", 9), ("alive", 9)]);
    assert_eq!(bus.remaining_pending::<u16>(), Ok(1));
    assert_eq!(bus.read(&mut cursor).unwrap().len(), 0);
    bus.commit(Step::new(1, 0)).unwrap();
    let observed: Vec<_> = bus.read(&mut cursor).unwrap().map(|r| *r.event).collect();
    assert_eq!(observed, [9]);
}

#[test]
fn empty_pipeline_preserves_direct_success_and_full_error() {
    let mut direct = topic::<Input>(1);
    let mut guarded = topic::<Input>(1);
    let mut empty = PublishPipeline::<Input>::default();
    direct.try_publish(Input("first".into())).unwrap();
    empty
        .try_publish(&mut guarded.publisher().unwrap(), Input("first".into()))
        .unwrap();

    let expected = direct.try_publish(Input("second".into())).unwrap_err();
    let second = Input("second".into());
    let address = second.0.as_ptr();
    let error = empty
        .try_publish(&mut guarded.publisher().unwrap(), second)
        .unwrap_err();
    assert_eq!(error.to_string(), expected.to_string());
    assert!(!format!("{error:?}").contains("second"));
    let source = error
        .source()
        .unwrap()
        .downcast_ref::<PublishError<Input>>()
        .unwrap();
    assert_eq!(source.reason, PublishReason::Full);
    let PipelineError::Publish(returned) = error else {
        panic!("no rules can deny publication");
    };
    assert_eq!(returned.event.0.as_ptr(), address);
    assert_eq!(returned.event.0, expected.event.0);
    assert_eq!(returned.reason, expected.reason);
    assert_eq!(direct.stats::<Input>(), guarded.stats::<Input>());
    guarded.commit(Step::new(1, 0)).unwrap();
    let mut cursor = guarded.subscribe::<Input>(Start::Oldest).unwrap();
    let retained: Vec<_> = guarded
        .read(&mut cursor)
        .unwrap()
        .map(|r| r.event.0.as_ref())
        .collect();
    assert_eq!(retained, ["first"]);
}

#[test]
fn rule_denials_stay_separate_from_full_channel_rejections() {
    let mut bus = topic::<u16>(1);
    let mut pipeline = PublishPipeline::<u16>::new();
    assert_eq!(pipeline.rejected(), 0);
    assert_eq!(pipeline.rule_rejections().count(), 0);
    pipeline.add_rule(
        "positive",
        |damage| if *damage > 0 { Ok(()) } else { Err("zero") },
    );
    pipeline.add_rule("cap", |damage| {
        if *damage <= 10 {
            Ok(())
        } else {
            Err("over cap")
        }
    });
    {
        let mut publisher = bus.publisher().unwrap();
        pipeline.try_publish(&mut publisher, 6).unwrap();
        for (input, expected) in [(0, "positive"), (11, "cap"), (12, "cap")] {
            assert!(matches!(
                pipeline.try_publish(&mut publisher, input),
                Err(PipelineError::Denied { rule, event, .. }) if rule == expected && event == input
            ));
        }
        assert!(matches!(
            pipeline.try_publish(&mut publisher, 8),
            Err(PipelineError::Publish(PublishError {
                event: 8,
                reason: PublishReason::Full
            }))
        ));
    }
    let stats = bus.stats::<u16>().unwrap();
    assert_eq!(
        (
            stats.pending,
            stats.accepted,
            stats.rejected,
            stats.discarded
        ),
        (1, 1, 1, 0)
    );
    assert_eq!(pipeline.rejected(), 3);
    assert_eq!(
        pipeline.rule_rejections().collect::<Vec<_>>(),
        [("positive", 1), ("cap", 2)]
    );
}

#[test]
fn byte_pipeline_counts_denials_without_consuming_pending_slots() {
    let mut bus = topic::<u8>(16);
    let mut cursor = bus.subscribe::<u8>(Start::Now).unwrap();
    let mut rules = PublishPipeline::<u8>::new();
    assert_eq!(rules.rule_rejections().next(), None);
    {
        let mut publisher = bus.publisher::<u8>().unwrap();
        assert_eq!(publisher.remaining_pending(), 16);
        rules.try_publish(&mut publisher, 0).unwrap();
        assert_eq!(publisher.remaining_pending(), 15);
        rules.add_rule("positive", |v| if *v > 0 { Ok(()) } else { Err("zero") });
        rules.try_publish(&mut publisher, 1).unwrap();
        rules.add_rule("cap", |v| if *v <= 10 { Ok(()) } else { Err("over cap") });
        for (event, expected) in [(0, "positive"), (11, "cap"), (12, "cap")] {
            assert!(matches!(
                rules.try_publish(&mut publisher, event),
                Err(PipelineError::Denied { rule, event: returned, .. })
                    if rule == expected && returned == event
            ));
        }
        assert_eq!(publisher.remaining_pending(), 14);
    }
    assert_eq!(rules.rejected(), 3);
    assert_eq!(
        rules.rule_rejections().collect::<Vec<_>>(),
        [("positive", 1), ("cap", 2)]
    );
    assert_eq!(bus.read(&mut cursor).unwrap().len(), 0);
    bus.commit(Step::new(1, 0)).unwrap();
    assert_eq!(bus.publisher::<u8>().unwrap().remaining_pending(), 16);
    assert_eq!(
        bus.read(&mut cursor)
            .unwrap()
            .map(|r| *r.event)
            .collect::<Vec<_>>(),
        [0, 1]
    );
}
