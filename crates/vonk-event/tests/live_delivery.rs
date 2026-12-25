use std::sync::Arc;
#[test]
fn failures_are_actionable_and_redacted() {
    let mut b = EventBus::new();
    assert_eq!(
        b.register::<u8>(ChannelConfig {
            max_pending: 0,
            history: 1
        }),
        Err(RegisterError::InvalidLimits)
    );
    let err = b.try_publish("secret").unwrap_err();
    assert!(!format!("{err:?} {err}").contains("secret"));
    b.register::<&str>(CONFIG).unwrap();
    let mut p = b.publisher::<&str>().unwrap();
    assert_eq!(p.remaining_pending(), 2);
    p.try_publish("secret").unwrap();
    p.try_publish("secret").unwrap();
    assert!(
        !p.try_publish("secret")
            .unwrap_err()
            .to_string()
            .contains("secret")
    );
    for reason in [
        RegisterError::Duplicate,
        RegisterError::InvalidLimits,
        RegisterError::Reservation,
    ] {
        assert!(!reason.to_string().is_empty());
    }
    for reason in [CommitError::InvalidStep, CommitError::SequenceExhausted] {
        assert!(!reason.to_string().is_empty());
    }
    for reason in [
        ReadError::Healthy,
        ReadError::InvalidCursor,
        ReadError::WrongBus,
        ReadError::Unregistered,
    ] {
        assert!(!reason.to_string().is_empty());
    }
    assert!(ReadError::Lagged { missed: 73 }.to_string().contains("73"));
}
#[test]
fn pending_is_included_and_equal_facts_keep_distinct_sequences() {
    let mut b = EventBus::new();
    assert_eq!(b.remaining_pending::<u16>(), Err(ReadError::Unregistered));
    b.register::<u16>(CONFIG).unwrap();
    b.try_publish(5u16).unwrap();
    let mut pending = b.subscribe::<u16>(Start::Now).unwrap();
    assert_eq!(b.read(&mut pending).unwrap().count(), 0);
    b.try_publish(5u16).unwrap();
    b.commit(Step::new(0, 0)).unwrap();
    let mut now = b.subscribe::<u16>(Start::Now).unwrap();
    let mut oldest = b.subscribe::<u16>(Start::Oldest).unwrap();
    assert_eq!(b.read(&mut now).unwrap().count(), 0);
    for cursor in [&mut pending, &mut oldest] {
        assert_eq!(
            b.read(cursor)
                .unwrap()
                .map(|r| (r.sequence.0, *r.event))
                .collect::<Vec<_>>(),
            [(0, 5), (1, 5)]
        );
        assert_eq!(b.read(cursor).unwrap().count(), 0);
    }
}
use vonk_event::{CommitError, PublishReason, ReadError, RegisterError, prelude::*};
const CONFIG: ChannelConfig = ChannelConfig {
    max_pending: 2,
    history: 3,
};

#[test]
fn invalid_step_keeps_both_topics_pending() {
    let mut b = EventBus::new();
    b.register::<u8>(CONFIG).unwrap();
    b.register::<bool>(CONFIG).unwrap();
    assert_eq!(b.register::<bool>(CONFIG), Err(RegisterError::Duplicate));
    b.commit(Step::new(1, 2)).unwrap();
    b.publisher::<u8>().unwrap().try_publish(4).unwrap();
    b.try_publish(true).unwrap();
    let mut x = b.subscribe::<u8>(Start::Now).unwrap();
    let mut y = b.subscribe::<bool>(Start::Now).unwrap();
    for phase in [2, 1] {
        assert_eq!(b.commit(Step::new(1, phase)), Err(CommitError::InvalidStep));
        assert_eq!(
            b.read(&mut x).unwrap().count() + b.read(&mut y).unwrap().count(),
            0
        );
    }
    b.commit(Step::new(1, 3)).unwrap();
    assert_eq!(
        b.reader::<u8>()
            .unwrap()
            .read(&mut x)
            .unwrap()
            .map(|r| *r.event)
            .collect::<Vec<_>>(),
        [4]
    );
    assert_eq!(b.read(&mut y).unwrap().count(), 1);
    assert_eq!(
        EventBus::new().read(&mut x).err(),
        Some(ReadError::WrongBus)
    );
}

#[test]
fn exact_recovery_is_explicit() {
    let mut b = EventBus::new();
    b.register::<u64>(CONFIG).unwrap();
    let mut a = b.subscribe::<u64>(Start::Now).unwrap();
    let mut z = b.subscribe::<u64>(Start::Oldest).unwrap();
    for n in 0..5 {
        b.try_publish(n).unwrap();
        b.commit(Step::new(n, 0)).unwrap();
    }
    for _ in 0..2 {
        assert_eq!(b.read(&mut a).err(), Some(ReadError::Lagged { missed: 2 }));
    }
    assert_eq!(b.recover(&mut a, Start::Oldest), Ok(2));
    assert_eq!(b.recover(&mut a, Start::Now), Err(ReadError::Healthy));
    assert_eq!(b.recover(&mut z, Start::Now), Ok(5));
    assert_eq!(b.read(&mut z).unwrap().count(), 0);
    assert_eq!(
        b.read(&mut a)
            .unwrap()
            .map(|r| (*r.event, r.sequence.0))
            .collect::<Vec<_>>(),
        [(2, 2), (3, 3), (4, 4)]
    );
}

#[test]
fn payloads_drop_once_even_with_surviving_readers() {
    struct Owned(Arc<()>);
    let id = Arc::new(());
    let mut b = EventBus::new();
    assert_eq!(
        b.try_publish(Owned(id.clone())).unwrap_err().reason,
        PublishReason::Unregistered
    );
    b.register::<Owned>(CONFIG).unwrap();
    for tick in 0..2 {
        for _ in 0..2 {
            b.try_publish(Owned(id.clone())).unwrap();
        }
        let e = b.try_publish(Owned(id.clone())).unwrap_err();
        assert_eq!(e.reason, PublishReason::Full);
        drop(e);
        b.commit(Step::new(tick, 0)).unwrap();
    }
    assert_eq!(Arc::strong_count(&id), 4);
    let mut a = b.subscribe::<Owned>(Start::Oldest).unwrap();
    let mut c = b.subscribe::<Owned>(Start::Oldest).unwrap();
    let first = b.read(&mut a).unwrap().next().unwrap();
    assert!(Arc::ptr_eq(&first.event.0, &id));
    assert!(std::ptr::eq(
        first.event,
        b.read(&mut c).unwrap().next().unwrap().event
    ));
    drop(b);
    assert_eq!(Arc::strong_count(&id), 1);
    drop(a);
}
