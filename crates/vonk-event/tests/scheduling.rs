use std::cell::Cell;
use vonk_event::scheduler::{
    RestoreError, ScheduleError, ScheduleHandle, ScheduleReason, Scheduled, SchedulerCheckpoint,
    TickScheduler, TimeReversed,
};

#[test]
fn cancelled_handle_cannot_cancel_reused_slot() {
    let mut scheduler = TickScheduler::new(1);
    let old = scheduler.schedule_at(10, "old").unwrap();
    assert_eq!(scheduler.cancel(&old), Some("old"));
    let replacement = scheduler.schedule_at(10, "new").unwrap();
    assert_eq!(scheduler.cancel(&old), None);
    assert_eq!(scheduler.cancel(&replacement), Some("new"));
    assert_eq!(scheduler.cancel(&replacement), None);
}

#[test]
fn foreign_handle_cannot_cancel_matching_slot_and_generation() {
    let mut first = TickScheduler::new(1);
    let mut other = TickScheduler::new(1);
    let a = first.schedule_at(1, 'a').unwrap();
    let b = other.schedule_at(1, 'b').unwrap();
    assert_eq!(other.cancel(&a), None);
    assert_eq!(first.cancel(&b), None);
    assert_eq!(first.cancel(&a), Some('a'));
    assert_eq!(other.cancel(&b), Some('b'));
}

#[test]
fn full_returns_command_for_retry() {
    let mut disabled = TickScheduler::new(0);
    assert_eq!(
        disabled.schedule_at(0, ()).unwrap_err().reason,
        ScheduleReason::Full
    );
    let mut scheduler = TickScheduler::new(1);
    let a = scheduler.schedule_at(1, String::from("a")).unwrap();
    let error = scheduler.schedule_at(2, String::from("b")).unwrap_err();
    assert_eq!(error.reason, ScheduleReason::Full);
    assert_eq!(scheduler.cancel(&a).as_deref(), Some("a"));
    let b = scheduler.schedule_at(2, error.command).unwrap();
    assert_eq!(scheduler.cancel(&b).as_deref(), Some("b"));
}

#[test]
fn jumps_drain_in_deadline_then_insertion_order_and_pause_delivers_nothing() {
    let mut scheduler = TickScheduler::new(5);
    let fired = scheduler.schedule_at(0, 'z').unwrap();
    scheduler.schedule_at(7, 'b').unwrap();
    scheduler.schedule_at(9, 'd').unwrap();
    scheduler.schedule_at(2, 'a').unwrap();
    assert_eq!(scheduler.advance_to(0).unwrap(), ['z']);
    scheduler.schedule_at(7, 'c').unwrap();
    assert_eq!(scheduler.cancel(&fired), None);
    assert_eq!(scheduler.advance_to(7).unwrap(), ['a', 'b', 'c']);
    assert!(scheduler.advance_to(7).unwrap().is_empty());
    assert_eq!(scheduler.advance_to(u64::MAX).unwrap(), ['d']);
}

#[test]
fn past_and_processed_ticks_cannot_move_the_clock_or_take_commands() {
    let mut scheduler = TickScheduler::new(2);
    scheduler.advance_to(8).unwrap();
    scheduler.schedule_at(9, 'a').unwrap();
    assert_eq!(scheduler.advance_to(7), Err(TimeReversed));
    for due in [7, 8] {
        let error = scheduler.schedule_at(due, 'b').unwrap_err();
        assert_eq!(error.reason, ScheduleReason::AlreadyProcessed);
        assert_eq!(error.command, 'b');
        assert_eq!(error.to_string(), "deadline already processed");
    }
    assert_eq!(scheduler.advance_to(9).unwrap(), ['a']);
}

#[test]
fn relative_deadlines_require_a_clock_positive_delay_and_checked_sum() {
    let mut scheduler = TickScheduler::new(1);
    let error = scheduler.schedule_after(1, 'a').unwrap_err();
    assert_eq!(error.reason, ScheduleReason::Uninitialized);
    assert_eq!(error.command, 'a');
    scheduler.advance_to(u64::MAX - 2).unwrap();
    let error = scheduler.schedule_after(0, 'b').unwrap_err();
    assert_eq!(error.reason, ScheduleReason::ZeroDelay);
    assert_eq!(error.command, 'b');
    let error = scheduler.schedule_after(3, 'c').unwrap_err();
    assert_eq!(error.reason, ScheduleReason::TickOverflow);
    assert_eq!(error.command, 'c');
    scheduler.schedule_after(2, 'd').unwrap();
    assert!(scheduler.advance_to(u64::MAX - 1).unwrap().is_empty());
    assert_eq!(scheduler.advance_to(u64::MAX).unwrap(), ['d']);
}

#[test]
fn checkpoint_preserves_clock_deadlines_gaps_and_ties_with_fresh_handles() {
    let mut scheduler = TickScheduler::new(4);
    scheduler.advance_to(120).unwrap();
    let old = scheduler.schedule_after(3, 'a').unwrap();
    scheduler.schedule_at(121, 'b').unwrap();
    scheduler.schedule_at(123, 'c').unwrap();
    let cancelled = scheduler.schedule_at(122, 'd').unwrap();
    assert_eq!(scheduler.cancel(&cancelled), Some('d'));
    let image = scheduler.checkpoint();
    assert_eq!(
        image,
        SchedulerCheckpoint {
            current_tick: Some(120),
            next_sequence: 4,
            pending: vec![
                Scheduled {
                    due_tick: 121,
                    sequence: 1,
                    command: 'b'
                },
                Scheduled {
                    due_tick: 123,
                    sequence: 0,
                    command: 'a'
                },
                Scheduled {
                    due_tick: 123,
                    sequence: 2,
                    command: 'c'
                },
            ],
        }
    );
    let mut restored = TickScheduler::restore(4, image.clone()).unwrap();
    assert_eq!(restored.cancel(&old), None);
    assert_eq!(restored.checkpoint(), image);
    let handles: Vec<_> = restored.handles().collect();
    assert_eq!(
        handles
            .iter()
            .map(ScheduleHandle::sequence)
            .collect::<Vec<_>>(),
        [1, 0, 2]
    );
    assert_eq!(restored.cancel(&handles[0]), Some('b'));
    restored.schedule_after(3, 'e').unwrap();
    assert_eq!(restored.checkpoint().next_sequence, 5);
    assert!(restored.advance_to(122).unwrap().is_empty());
    assert_eq!(restored.advance_to(123).unwrap(), ['a', 'c', 'e']);
    assert_eq!(scheduler.advance_to(123).unwrap(), ['b', 'a', 'c']);
}

#[test]
fn insertion_exhaustion_preserves_slot_generation_and_pending_work() {
    let mut scheduler = TickScheduler::restore(
        2,
        SchedulerCheckpoint {
            current_tick: None,
            next_sequence: u64::MAX - 1,
            pending: Vec::new(),
        },
    )
    .unwrap();
    let last = scheduler.schedule_at(0, 'a').unwrap();
    let before = scheduler.checkpoint();
    assert_eq!(before.next_sequence, u64::MAX);
    let error = scheduler.schedule_at(0, 'b').unwrap_err();
    assert_eq!(error.reason, ScheduleReason::SequenceExhausted);
    assert_eq!(error.command, 'b');
    assert_eq!(scheduler.checkpoint(), before);
    assert_eq!(scheduler.cancel(&last), Some('a'));
    assert_eq!(
        scheduler.schedule_at(0, 'c').unwrap_err().reason,
        ScheduleReason::SequenceExhausted
    );
    assert_eq!(scheduler.cancel(&last), None);
}

#[test]
fn restore_rejects_excess_commands_processed_deadlines_and_invalid_sequences() {
    let mut image = SchedulerCheckpoint {
        current_tick: Some(5),
        next_sequence: 2,
        pending: vec![
            Scheduled {
                due_tick: 6,
                sequence: 0,
                command: 'a',
            },
            Scheduled {
                due_tick: 7,
                sequence: 1,
                command: 'b',
            },
        ],
    };
    assert_eq!(
        TickScheduler::restore(1, image.clone()).err(),
        Some(RestoreError::TooManyCommands)
    );
    image.current_tick = Some(6);
    assert_eq!(
        TickScheduler::restore(2, image.clone()).err(),
        Some(RestoreError::InvalidDeadline)
    );
    image.current_tick = None;
    for sequence in [0, 2, u64::MAX] {
        image.pending[1].sequence = sequence;
        assert_eq!(
            TickScheduler::restore(2, image.clone()).err(),
            Some(RestoreError::InvalidSequence)
        );
    }
}

#[test]
fn logical_sequence_survives_restore_but_cancellation_authority_does_not() {
    let mut scheduler = TickScheduler::new(1);
    let original = scheduler.schedule_at(0, 'a').unwrap();
    let mut restored = TickScheduler::restore(1, scheduler.checkpoint()).unwrap();
    let replacement = restored.handles().next().unwrap();
    assert_eq!(original.sequence(), replacement.sequence());
    assert_eq!(restored.cancel(&original), None);
    assert_eq!(restored.cancel(&replacement), Some('a'));
}

#[test]
fn rejection_cancellation_delivery_and_teardown_each_release_ownership_once() {
    struct Command<'a>(&'a Cell<usize>);
    impl Drop for Command<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let drops = Cell::new(0);
    let mut scheduler = TickScheduler::new(3);
    let cancel = scheduler.schedule_at(2, Command(&drops)).unwrap();
    scheduler.schedule_at(1, Command(&drops)).unwrap();
    scheduler.schedule_at(3, Command(&drops)).unwrap();
    let rejected = scheduler.schedule_at(1, Command(&drops)).unwrap_err();
    let cancelled = scheduler.cancel(&cancel).unwrap();
    let delivered = scheduler.advance_to(1).unwrap();
    assert_eq!(drops.get(), 0);
    drop(scheduler);
    assert_eq!(drops.get(), 1);
    drop((rejected, cancelled, delivered));
    assert_eq!(drops.get(), 4);
}

#[test]
fn diagnostics_distinguish_failures_without_exposing_commands() {
    let mut messages = vec![
        TimeReversed.to_string(),
        RestoreError::TooManyCommands.to_string(),
        RestoreError::InvalidDeadline.to_string(),
        RestoreError::InvalidSequence.to_string(),
    ];
    for reason in [
        ScheduleReason::Uninitialized,
        ScheduleReason::ZeroDelay,
        ScheduleReason::TickOverflow,
        ScheduleReason::AlreadyProcessed,
        ScheduleReason::Full,
        ScheduleReason::SequenceExhausted,
    ] {
        let error = ScheduleError {
            reason,
            command: "secret",
        };
        assert_eq!(format!("{error:?}"), error.to_string());
        messages.push(error.to_string());
    }
    for (index, message) in messages.iter().enumerate() {
        assert!(!message.is_empty());
        assert!(!message.contains("secret"));
        assert!(!messages[..index].contains(message));
    }
}

#[test]
fn generated_operations_agree_with_sorted_active_commands() {
    for seed in [11, 1307, 5281] {
        run_model(seed);
    }
}

fn run_model(seed: u64) {
    const LIMIT: usize = 8;
    let mut scheduler = TickScheduler::new(LIMIT);
    let mut foreign = TickScheduler::new(1);
    let invalid = foreign.schedule_at(1, ()).unwrap();
    let mut active: Vec<(u64, u64, usize, ScheduleHandle)> = Vec::new();
    let mut expired = Vec::new();
    let mut random = seed;
    let mut tick = 0;
    let mut next = 0;
    scheduler.advance_to(tick).unwrap();
    for step in 1..=4096 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        let index = usize::from(random.to_le_bytes()[1]);
        let context = format!("seed {seed}, prefix {step}");
        match random % 12 {
            0..=4 => {
                let due = tick + 1 + (random >> 16) % 3;
                let result = scheduler.schedule_at(due, step);
                if active.len() == LIMIT {
                    let error = result.unwrap_err();
                    assert_eq!(
                        (error.reason, error.command),
                        (ScheduleReason::Full, step),
                        "{context}"
                    );
                } else {
                    active.push((due, next, step, result.unwrap()));
                    active.sort_by_key(|&(due, sequence, _, _)| (due, sequence));
                    next += 1;
                }
            }
            5 | 6 if !active.is_empty() => {
                let (_, _, command, handle) = active.remove(index % active.len());
                assert_eq!(scheduler.cancel(&handle), Some(command), "{context}");
                expired.push(handle);
            }
            7 if !expired.is_empty() => {
                assert_eq!(
                    scheduler.cancel(&expired[index % expired.len()]),
                    None,
                    "{context}"
                );
            }
            8 => {
                for _ in 0..64 {
                    assert!(scheduler.advance_to(tick).unwrap().is_empty(), "{context}");
                }
            }
            9 | 10 => {
                tick += 1 + (random >> 32) % 5;
                let mut expected = Vec::new();
                while active.first().is_some_and(|item| item.0 <= tick) {
                    let (_, _, command, handle) = active.remove(0);
                    expired.push(handle);
                    expected.push(command);
                }
                assert_eq!(scheduler.advance_to(tick).unwrap(), expected, "{context}");
            }
            _ => assert_eq!(scheduler.cancel(&invalid), None, "{context}"),
        }
        let expected = SchedulerCheckpoint {
            current_tick: Some(tick),
            next_sequence: next,
            pending: active
                .iter()
                .map(|&(due_tick, sequence, command, _)| Scheduled {
                    due_tick,
                    sequence,
                    command,
                })
                .collect(),
        };
        assert_eq!(scheduler.checkpoint(), expected, "{context}");
    }
}

#[path = "support/clock.rs"]
mod clock;

#[test]
fn relative_and_absolute_deadlines_agree_only_after_initializing_the_clock() {
    let mut fresh = TickScheduler::<u8>::new(16);
    let error = fresh.schedule_after(3, 10).unwrap_err();
    assert_eq!(error.reason, ScheduleReason::Uninitialized);
    assert_eq!(error.command, 10);
    let mut scheduler = clock::at_four();
    let first = scheduler.schedule_after(3, 10).unwrap();
    let second = scheduler.schedule_at(7, 20).unwrap();
    assert_eq!((first.sequence(), second.sequence()), (0, 1));
    assert!(scheduler.advance_to(6).unwrap().is_empty());
    assert_eq!(scheduler.advance_to(7).unwrap(), [10, 20]);
    assert!(scheduler.advance_to(7).unwrap().is_empty());
    for value in 0..16 {
        fresh.schedule_at(7, value).unwrap();
    }
    assert_eq!(
        fresh.schedule_at(7, 16).unwrap_err().reason,
        ScheduleReason::Full
    );
}

#[test]
fn byte_checkpoint_preserves_delivery_order_and_renews_cancellation_authority() {
    let (mut original, old) = clock::pending();
    assert_eq!(old.sequence(), 1);
    let image = original.checkpoint();
    assert_eq!(image.current_tick, Some(4));
    assert_eq!(image.next_sequence, 4);
    assert_eq!(
        image
            .pending
            .iter()
            .map(|e| (e.due_tick, e.sequence, e.command))
            .collect::<Vec<_>>(),
        [(7, 1, 10), (7, 2, 20), (9, 0, 30)]
    );
    let mut restored = TickScheduler::restore(16, image).unwrap();
    assert_eq!(restored.cancel(&old), None);
    let handles: Vec<_> = restored.handles().collect();
    assert_eq!(
        handles
            .iter()
            .map(ScheduleHandle::sequence)
            .collect::<Vec<_>>(),
        [1, 2, 0]
    );
    assert_eq!(restored.cancel(&handles[0]), Some(10));
    assert_eq!(restored.cancel(&handles[0]), None);
    assert_eq!(restored.schedule_after(3, 50).unwrap().sequence(), 4);
    assert_eq!(restored.advance_to(7).unwrap(), [20, 50]);
    assert_eq!(original.advance_to(7).unwrap(), [10, 20]);
    assert_eq!(original.cancel(&old), None);
    assert_eq!(original.advance_to(9).unwrap(), [30]);
    assert_eq!(restored.advance_to(9).unwrap(), [30]);
}
