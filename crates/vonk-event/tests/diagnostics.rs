use vonk_event::dispatcher::{Expected, Outbox, Producer};
use vonk_event::{PublishReason, ReadError, diagnostics::Inspector, prelude::*};

#[path = "support/lag.rs"]
mod lag;

#[test]
fn lagged_readers_skip_different_counts_at_now_and_oldest() {
    let (bus, mut cursor, mut inspector) = lag::lagged();
    let lag = ReadError::Lagged { missed: 1 };
    assert_eq!(
        bus.read(&mut cursor).err(),
        Some(ReadError::Lagged { missed: 1 })
    );
    assert_eq!(inspector.poll(&bus, .., None), Err(lag));
    assert_eq!(bus.recover(&mut cursor, Start::Now), Ok(3));
    assert_eq!(
        bus.read(&mut cursor).unwrap().next().map(|r| *r.event),
        None
    );
    assert_eq!(
        bus.recover(&mut cursor, Start::Now),
        Err(ReadError::Healthy)
    );
    assert_eq!(inspector.recover(&bus), Ok(1));
    assert_eq!(inspector.recover(&bus), Err(ReadError::Healthy));
    assert_eq!(inspector.stats().missed, 1);
    assert_eq!(inspector.poll(&bus, .., None), Ok(2));
    assert_eq!(
        inspector.entries().map(|e| e.sequence).collect::<Vec<_>>(),
        [Sequence(1), Sequence(2)]
    );
}

#[test]
fn sixty_four_bytes_become_visible_in_order_only_after_commit() {
    use vonk_event::RegisterError;
    let mut bus = EventBus::new();
    assert_eq!(bus.unregistered_attempts(), 0);
    assert_eq!(bus.stats::<u8>().unwrap_err(), ReadError::Unregistered);
    let config = ChannelConfig {
        max_pending: 64,
        history: 128,
    };
    bus.register::<u8>(config).unwrap();
    assert_eq!(bus.register::<u8>(config), Err(RegisterError::Duplicate));
    assert_eq!(bus.stats::<u8>().unwrap().step, None);
    let mut cursor = bus.subscribe::<u8>(Start::Now).unwrap();
    for n in 0..64u8 {
        bus.try_publish(n).unwrap();
    }
    assert_eq!(bus.remaining_pending::<u8>(), Ok(0));
    assert_eq!(bus.read(&mut cursor).unwrap().count(), 0);
    let step = Step::new(1, 0);
    bus.commit(step).unwrap();
    assert_eq!(bus.remaining_pending::<u8>(), Ok(64));
    let stats = bus.stats::<u8>().unwrap();
    assert_eq!(stats.step, Some(step));
    assert_eq!(
        (stats.pending, stats.high_water, stats.retained),
        (0, 64, 64)
    );
    assert_eq!(
        (stats.accepted, stats.committed, stats.evicted),
        (64, 64, 0)
    );
    assert_eq!((stats.base, stats.end), (Sequence(0), Sequence(64)));
    let mut late = bus.subscribe::<u8>(Start::Now).unwrap();
    assert_eq!(bus.read(&mut late).unwrap().count(), 0);
    let first = bus.read(&mut cursor).unwrap().next().unwrap();
    assert_eq!((*first.event, first.sequence), (0, Sequence(0)));
    let rest: Vec<_> = bus
        .read(&mut cursor)
        .unwrap()
        .map(|r| {
            assert_eq!((r.step, r.sequence), (step, Sequence(u64::from(*r.event))));
            *r.event
        })
        .collect();
    assert_eq!(rest, (1..64u8).collect::<Vec<_>>());
    let mut all = bus.subscribe::<u8>(Start::Oldest).unwrap();
    assert_eq!(
        bus.read(&mut all)
            .unwrap()
            .map(|r| u32::from(*r.event))
            .sum::<u32>(),
        2016
    );
    bus.try_publish(1u8).unwrap();
    assert_eq!(bus.remaining_pending::<u8>(), Ok(63));
    assert_eq!(bus.commit(step), Err(vonk_event::CommitError::InvalidStep));
    assert_eq!(bus.stats::<u8>().unwrap().pending, 1);
    bus.commit(Step::new(1, 1)).unwrap();
    assert_eq!(
        bus.read(&mut late).unwrap().next().unwrap().sequence,
        Sequence(64)
    );
}

#[test]
fn full_publisher_counts_discards_separately_from_unknown_topics() {
    let mut bus = topic::<u8>(16);
    assert_eq!(
        bus.try_publish(1u16).unwrap_err().reason,
        PublishReason::Unregistered
    );
    assert_eq!(bus.unregistered_attempts(), 1);
    assert_eq!(bus.publisher::<u16>().err(), Some(ReadError::Unregistered));
    let error = {
        let mut publisher = bus.publisher::<u8>().unwrap();
        for _ in 0..16 {
            publisher.try_publish(1).unwrap();
        }
        assert_eq!(publisher.remaining_pending(), 0);
        publisher.try_publish(2).unwrap_err()
    };
    assert_eq!((error.reason, error.event), (PublishReason::Full, 2));
    assert_eq!(bus.stats::<u8>().unwrap().discarded, 0);
    bus.discard(error);
    let stats = bus.stats::<u8>().unwrap();
    assert_eq!((stats.rejected, stats.discarded, stats.pending), (1, 1, 16));
    assert_eq!(bus.unregistered_attempts(), 1);
    let mut cursor = bus.subscribe::<u8>(Start::Now).unwrap();
    assert_eq!(bus.read(&mut cursor).unwrap().count(), 0);
    bus.commit(Step::new(1, 0)).unwrap();
    assert_eq!(
        bus.read(&mut cursor)
            .unwrap()
            .map(|r| *r.event)
            .collect::<Vec<_>>(),
        [1; 16]
    );
}

#[test]
fn single_byte_topic_has_independent_read_and_preview_cursors() {
    let mut bus = topic::<u8>(16);
    bus.try_publish(1u8).unwrap();
    let step = Step::new(1, 0);
    bus.commit(step).unwrap();
    let reader = bus.reader::<u8>().unwrap();
    assert_eq!(bus.reader::<u16>().err(), Some(ReadError::Unregistered));
    let mut foreign = topic::<u8>(16).subscribe::<u8>(Start::Oldest).unwrap();
    assert_eq!(reader.read(&mut foreign).err(), Some(ReadError::WrongBus));
    let mut cursor = bus.subscribe::<u8>(Start::Oldest).unwrap();
    let record = reader.read(&mut cursor).unwrap().next().unwrap();
    assert_eq!(
        (record.sequence, record.step, *record.event),
        (Sequence(0), step, 1)
    );
    assert_eq!(reader.read(&mut cursor).unwrap().count(), 0);
    let mut view = Inspector::<u8>::new(&bus, Start::Oldest, 16).unwrap();
    assert_eq!(view.entries().len(), 0);
    assert_eq!(view.poll(&bus, .., None), Ok(1));
    assert_eq!(view.poll(&bus, .., None), Ok(0));
    let stats = view.stats();
    assert_eq!(
        (
            stats.inspected,
            stats.selected,
            stats.overflow,
            stats.missed,
            stats.format_errors
        ),
        (1, 1, 0, 0, 0)
    );
    let e = view.entries().next().unwrap();
    assert_eq!((e.sequence, e.step, e.producer), (Sequence(0), step, None));
    assert!(e.preview.is_none());
    let mut preview = Inspector::<u8>::new(&bus, Start::Oldest, 16).unwrap();
    assert_eq!(
        preview.poll_with_preview(&bus, .., None, 8, |e, w| write!(w, "{e}")),
        Ok(1)
    );
    let text = preview.entries().next().unwrap().preview.as_ref().unwrap();
    assert_eq!(text.text, "1");
    assert!(!text.truncated);
}

fn topic<E: Event>(history: usize) -> EventBus {
    let mut bus = EventBus::new();
    bus.register::<E>(ChannelConfig {
        max_pending: history,
        history,
    })
    .unwrap();
    bus
}

#[test]
fn inspector_overflow_does_not_change_game_reads() {
    struct Hit(u8);
    let mut bus = topic::<Hit>(4);
    let mut game = bus.subscribe::<Hit>(Start::Now).unwrap();
    let mut inspector = Inspector::<Hit>::new(&bus, Start::Now, 2).unwrap();
    for damage in 1..=4 {
        bus.try_publish(Hit(damage)).unwrap();
    }
    assert_eq!(inspector.poll(&bus, .., None), Ok(0));
    let step = Step::new(1, 10);
    bus.commit(step).unwrap();
    let before = bus.stats::<Hit>().unwrap();
    assert_eq!(bus.read(&mut game).unwrap().next().unwrap().event.0, 1);
    assert_eq!(inspector.poll(&bus, .., None), Ok(4));
    assert_eq!(inspector.poll(&bus, .., None), Ok(0));
    let metadata: Vec<_> = inspector
        .entries()
        .map(|entry| {
            assert!(entry.preview.is_none());
            assert!(entry.producer.is_none());
            (entry.step, entry.sequence)
        })
        .collect();
    assert_eq!(metadata, [(step, Sequence(2)), (step, Sequence(3))]);
    let stats = inspector.stats();
    assert_eq!((stats.inspected, stats.selected, stats.overflow), (4, 4, 2));
    assert_eq!(bus.stats::<Hit>().unwrap(), before);
    let unread: Vec<_> = bus.read(&mut game).unwrap().map(|r| r.event.0).collect();
    assert_eq!(unread, [2, 3, 4]);
}

#[test]
fn inspector_selects_topic_step_and_explicit_producer_without_guessing_unknowns() {
    let mut bus = topic::<u16>(12);
    bus.register::<u32>(ChannelConfig {
        max_pending: 1,
        history: 3,
    })
    .unwrap();
    let selected = Producer {
        system_order: 0,
        partition_index: 0,
    };
    let other = Producer {
        partition_index: 1,
        ..selected
    };
    for phase in [10, 20, 30] {
        let step = Step::new(4, phase);
        bus.try_publish(1_u32).unwrap();
        bus.try_publish(2_u16).unwrap();
        let mut a = Outbox::new(step, selected, 1).unwrap();
        let mut b = Outbox::new(step, other, 1).unwrap();
        a.push(3_u16).unwrap();
        b.push(4_u16).unwrap();
        bus.merge(
            step,
            &[Expected::of::<u16>(selected), Expected::of::<u16>(other)],
            &mut [b.batch(), a.batch()],
        )
        .unwrap();
        bus.commit(step).unwrap();
    }

    let mut filtered = Inspector::<u16>::new(&bus, Start::Oldest, 1).unwrap();
    assert_eq!(
        filtered.poll(&bus, Step::new(4, 20)..Step::new(4, 30), Some(selected)),
        Ok(1)
    );
    let entry = filtered.entries().next().unwrap();
    assert_eq!(
        (entry.sequence, entry.step, entry.producer),
        (Sequence(4), Step::new(4, 20), Some(selected))
    );
    assert_eq!(filtered.poll(&bus, .., None), Ok(0));
    let stats = filtered.stats();
    assert_eq!((stats.inspected, stats.selected, stats.overflow), (9, 1, 0));

    let mut all = Inspector::<u16>::new(&bus, Start::Oldest, 3).unwrap();
    assert_eq!(all.poll(&bus, ..=Step::new(4, 10), None), Ok(3));
    let sources: Vec<_> = all.entries().map(|r| r.producer).collect();
    assert_eq!(sources, [None, Some(selected), Some(other)]);
}

#[test]
fn inspector_lag_requires_recovery_and_never_holds_back_eviction() {
    let mut bus = topic::<u8>(2);
    let mut game = bus.subscribe::<u8>(Start::Now).unwrap();
    let mut inspector = Inspector::<u8>::new(&bus, Start::Now, 2).unwrap();
    for tick in 1..=5 {
        bus.try_publish(1_u8).unwrap();
        bus.commit(Step::new(tick, 0)).unwrap();
        assert_eq!(bus.read(&mut game).unwrap().count(), 1);
    }
    assert_eq!(bus.stats::<u8>().unwrap().evicted, 3);
    for _ in 0..2 {
        assert_eq!(
            inspector.poll(&bus, ..Step::new(1, 0), None),
            Err(ReadError::Lagged { missed: 3 })
        );
    }
    assert_eq!(inspector.entries().len(), 0);
    assert_eq!(inspector.recover(&bus), Ok(3));
    assert_eq!(inspector.recover(&bus), Err(ReadError::Healthy));
    assert_eq!(inspector.poll(&bus, .., None), Ok(2));
    let stats = inspector.stats();
    assert_eq!((stats.inspected, stats.missed, stats.overflow), (2, 3, 0));
    let retained: Vec<_> = inspector.entries().map(|r| r.sequence).collect();
    assert_eq!(retained, [Sequence(3), Sequence(4)]);
}

#[test]
fn inspection_rejects_missing_topics_and_world_replacements() {
    let other = EventBus::new();
    assert_eq!(
        Inspector::<u8>::new(&other, Start::Now, 1).err(),
        Some(ReadError::Unregistered)
    );
    let mut bus = topic::<u8>(1);
    let mut inspector = Inspector::<u8>::new(&bus, Start::Now, 1).unwrap();
    bus.try_publish(1_u8).unwrap();
    bus.commit(Step::new(1, 1)).unwrap();
    let before = inspector.stats();
    assert_eq!(inspector.poll(&other, .., None), Err(ReadError::WrongBus));
    assert_eq!(inspector.recover(&other), Err(ReadError::WrongBus));
    assert_eq!(inspector.stats(), before);
    assert_eq!(inspector.poll(&bus, .., None), Ok(1));
}

#[test]
fn previews_run_only_for_selected_records_on_explicit_polls() {
    struct Private(&'static str);
    impl std::fmt::Debug for Private {
        fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            panic!("default observation must not format payloads");
        }
    }

    let mut bus = topic::<Private>(4);
    let mut inspector = Inspector::<Private>::new(&bus, Start::Now, 4).unwrap();
    bus.try_publish(Private("hidden")).unwrap();
    bus.commit(Step::new(1, 0)).unwrap();
    assert_eq!(inspector.entries().len(), 0);
    assert_eq!(inspector.poll(&bus, .., None), Ok(1));
    for (phase, value) in [(1, "skip"), (2, "visible")] {
        bus.try_publish(Private(value)).unwrap();
        bus.commit(Step::new(1, phase)).unwrap();
    }
    let mut calls = Vec::new();
    assert_eq!(
        inspector.poll_with_preview(&bus, Step::new(1, 2).., None, 7, |event, out| {
            calls.push(event.0);
            write!(out, "{}", event.0)
        }),
        Ok(1)
    );
    bus.try_publish(Private("hidden again")).unwrap();
    bus.commit(Step::new(2, 0)).unwrap();
    assert_eq!(inspector.poll(&bus, .., None), Ok(1));
    assert_eq!(calls, ["visible"]);
    let previews: Vec<_> = inspector
        .entries()
        .map(|r| r.preview.as_ref().map(|p| (p.text.as_str(), p.truncated)))
        .collect();
    assert_eq!(previews, [None, Some(("visible", false)), None]);
}

#[test]
fn preview_cap_preserves_a_utf8_prefix_across_writes() {
    let mut bus = topic::<u8>(1);
    bus.try_publish(1_u8).unwrap();
    bus.commit(Step::new(1, 0)).unwrap();
    for (bytes, expected, truncated) in [
        (0, "", true),
        (1, "a", true),
        (2, "a", true),
        (3, "aé", true),
        (6, "aé", true),
        (7, "aé🦀", true),
        (8, "aé🦀!", false),
        (usize::MAX, "aé🦀!", false),
    ] {
        let mut inspector = Inspector::<u8>::new(&bus, Start::Oldest, 1).unwrap();
        inspector
            .poll_with_preview(&bus, .., None, bytes, |_, out| {
                out.write_str("a")?;
                let _ = out.write_str("é🦀");
                out.write_str("!")
            })
            .unwrap();
        let entry = inspector.entries().next().unwrap();
        let preview = entry.preview.as_ref().unwrap();
        assert_eq!(
            (preview.text.as_str(), preview.truncated),
            (expected, truncated),
            "cap {bytes}"
        );
        assert_eq!(inspector.stats().format_errors, 0);
    }
}

#[test]
fn formatter_failure_retains_metadata_and_continues_the_scan() {
    let mut bus = topic::<u8>(2);
    bus.try_publish(1_u8).unwrap();
    bus.try_publish(2_u8).unwrap();
    bus.commit(Step::new(1, 0)).unwrap();
    let mut inspector = Inspector::<u8>::new(&bus, Start::Oldest, 2).unwrap();
    assert_eq!(
        inspector.poll_with_preview(&bus, .., None, 32, |event, out| {
            if *event == 1 {
                out.write_str("partial")?;
                return Err(std::fmt::Error);
            }
            write!(out, "{event}")
        }),
        Ok(2)
    );
    let entries: Vec<_> = inspector.entries().collect();
    assert_eq!(entries[0].sequence, Sequence(0));
    assert!(entries[0].preview.is_none());
    assert_eq!(entries[1].preview.as_ref().unwrap().text, "2");
    let stats = inspector.stats();
    assert_eq!(
        (stats.format_errors, stats.missed, stats.overflow),
        (1, 0, 0)
    );
}

#[test]
fn zero_capacity_counts_overflow_without_formatting() {
    let mut bus = topic::<u8>(1);
    let mut inspector = Inspector::<u8>::new(&bus, Start::Now, 0).unwrap();
    bus.try_publish(1_u8).unwrap();
    bus.commit(Step::new(1, 0)).unwrap();
    assert_eq!(
        inspector.poll_with_preview(&bus, .., None, 10, |_, _| panic!("unretained preview")),
        Ok(1)
    );
    assert_eq!(inspector.entries().len(), 0);
    assert_eq!(inspector.stats().overflow, 1);
}

#[test]
fn retained_previews_do_not_keep_evicted_payloads_alive() {
    use std::sync::Arc;
    let mut bus = topic::<Arc<str>>(1);
    let mut inspector = Inspector::<Arc<str>>::new(&bus, Start::Now, 2).unwrap();
    let payload: Arc<str> = "old".into();
    let weak = Arc::downgrade(&payload);
    bus.try_publish(payload).unwrap();
    bus.commit(Step::new(1, 0)).unwrap();
    inspector
        .poll_with_preview(&bus, .., None, 2, |value, out| out.write_str(value))
        .unwrap();
    bus.try_publish(Arc::<str>::from("new")).unwrap();
    bus.commit(Step::new(2, 0)).unwrap();
    assert!(weak.upgrade().is_none());
    let preview = inspector
        .entries()
        .next()
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    assert_eq!(preview.text, "ol");
    assert!(preview.truncated);
}

#[test]
fn preview_poll_skips_unknown_producers_and_reports_lag_before_formatting() {
    let mut bus = topic::<u8>(2);
    let mut inspector = Inspector::<u8>::new(&bus, Start::Now, 1).unwrap();
    let producer = Producer {
        system_order: 5,
        partition_index: 0,
    };
    let mut calls = Vec::new();
    let mut format = |event: &u8, out: &mut dyn std::fmt::Write| {
        calls.push(*event);
        write!(out, "{event}")
    };
    for tick in 1..=3 {
        bus.try_publish(1_u8).unwrap();
        bus.commit(Step::new(tick, 0)).unwrap();
    }
    assert_eq!(
        inspector.poll_with_preview(&bus, .., Some(producer), 1, &mut format),
        Err(ReadError::Lagged { missed: 1 })
    );
    assert_eq!(inspector.recover(&bus), Ok(1));
    assert_eq!(
        inspector.poll_with_preview(&bus, .., Some(producer), 1, &mut format),
        Ok(0)
    );
    let step = Step::new(4, 0);
    let mut batch = Outbox::new(step, producer, 2).unwrap();
    batch.push(2_u8).unwrap();
    batch.push(34_u8).unwrap();
    bus.merge(step, &[Expected::of::<u8>(producer)], &mut [batch.batch()])
        .unwrap();
    bus.commit(step).unwrap();
    assert_eq!(
        inspector.poll_with_preview(&bus, .., Some(producer), 1, &mut format),
        Ok(2)
    );
    assert_eq!(calls, [2, 34]);
    let stats = inspector.stats();
    assert_eq!(
        (
            stats.missed,
            stats.overflow,
            stats.selected,
            stats.inspected
        ),
        (1, 1, 2, 4)
    );
    let latest = inspector.entries().next().unwrap();
    assert_eq!(latest.producer, Some(producer));
    assert_eq!(latest.preview.as_ref().unwrap().text, "3");
}

#[test]
fn eviction_does_not_imply_reader_loss() {
    let mut b = EventBus::new();
    assert!(b.try_publish(1u8).is_err());
    assert_eq!(b.unregistered_attempts(), 1);
    b.register::<u8>(ChannelConfig {
        max_pending: 1,
        history: 1,
    })
    .unwrap();
    let mut s = b.subscribe::<u8>(Start::Now).unwrap();
    for tick in 0..3 {
        b.try_publish(1u8).unwrap();
        let e = b.try_publish(2u8).unwrap_err();
        assert_eq!(e.reason, PublishReason::Full);
        b.discard(e);
        b.commit(Step::new(tick, 1)).unwrap();
        assert_eq!(b.read(&mut s).unwrap().count(), 1);
    }
    let stats = b.stats::<u8>().unwrap();
    assert_eq!(
        (
            stats.accepted,
            stats.rejected,
            stats.discarded,
            stats.evicted
        ),
        (3, 3, 3, 2)
    );
    assert_eq!((stats.pending, stats.high_water, stats.retained), (0, 1, 1));
}

#[test]
fn seeded_delivery_matches_append_only_model() {
    for seed in [7u64, 1009, 5521] {
        let mut rng = seed;
        let mut b = EventBus::new();
        let mut log = Vec::new();
        let mut pending = Vec::new();
        let mut readers = Vec::new();
        let mut registered = false;
        let mut rejected = 0;
        let mut peak = 0;
        for i in 0..3000u64 {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let n = (rng >> 32) as usize;
            let slot = n % readers.len().max(1);
            let base = log.len().saturating_sub(5);
            let start = if n & 128 == 0 {
                Start::Oldest
            } else {
                Start::Now
            };
            let target = match start {
                Start::Now => log.len(),
                Start::Oldest => base,
            };
            match n % 32 {
                0 => {
                    b = EventBus::new();
                    log.clear();
                    pending.clear();
                    readers.clear();
                    registered = false;
                    rejected = 0;
                    peak = 0;
                }
                1..=4 => {
                    assert_eq!(
                        b.register::<u64>(ChannelConfig {
                            max_pending: 3,
                            history: 5
                        })
                        .is_ok(),
                        !registered
                    );
                    registered = true;
                }
                5..=15 => {
                    let result = b.try_publish(i);
                    if !registered {
                        assert_eq!(result.unwrap_err().reason, PublishReason::Unregistered)
                    } else if pending.len() == 3 {
                        assert_eq!(result.unwrap_err().event, i);
                        rejected += 1;
                    } else {
                        result.unwrap();
                        pending.push(i);
                        peak = peak.max(pending.len());
                    }
                }
                16..=20 => {
                    b.commit(Step::new(i, 0)).unwrap();
                    log.append(&mut pending);
                }
                21..=23 if registered => readers.push((b.subscribe::<u64>(start).unwrap(), target)),
                24 if !readers.is_empty() => {
                    readers.swap_remove(slot);
                }
                _ if !readers.is_empty() => {
                    let (s, pos) = &mut readers[slot];
                    if n % 32 == 25 {
                        let r = b.recover(s, start);
                        if *pos < base {
                            assert_eq!(r, Ok((target - *pos) as u64));
                            *pos = target
                        } else {
                            assert_eq!(r, Err(ReadError::Healthy))
                        }
                    } else if *pos < base {
                        assert_eq!(
                            b.read(s).err(),
                            Some(ReadError::Lagged {
                                missed: (base - *pos) as u64
                            })
                        )
                    } else {
                        let end = log.len().min(*pos + n % 4);
                        let actual = b
                            .read(s)
                            .unwrap()
                            .take(n % 4)
                            .map(|r| (r.sequence.0 as usize, *r.event))
                            .collect::<Vec<_>>();
                        assert_eq!(
                            actual,
                            (*pos..end).map(|j| (j, log[j])).collect::<Vec<_>>(),
                            "seed {seed} prefix {i}"
                        );
                        *pos = end;
                    }
                }
                _ => {}
            }
            if registered {
                let t = b.stats::<u64>().unwrap();
                assert_eq!(
                    (
                        t.accepted,
                        t.pending,
                        t.committed,
                        t.rejected,
                        t.high_water,
                        t.evicted
                    ),
                    (
                        (log.len() + pending.len()) as u64,
                        pending.len(),
                        log.len() as u64,
                        rejected,
                        peak,
                        log.len().saturating_sub(5) as u64
                    ),
                    "seed {seed} prefix {i}"
                );
            }
        }
    }
}
