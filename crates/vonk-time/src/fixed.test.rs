use vonk_time::{FixedStep, FixedStepError, FixedStepState};

#[test]
fn restoring_a_budget_limited_batch_preserves_whole_and_partial_ticks() {
    let mut fixed = FixedStep::new(10, 3).unwrap();
    let initial = FixedStepState {
        step_ns: 10,
        budget: 3,
        tick: 0,
        backlog_ns: 0,
    };
    assert_eq!(fixed.state(), initial);
    assert_eq!(fixed.advance(57), Ok(3));
    let saved = FixedStepState {
        tick: 3,
        backlog_ns: 27,
        ..initial
    };
    assert_eq!(fixed.state(), saved);
    let mut restored = FixedStep::from_state(saved).unwrap();
    for step in [&mut fixed, &mut restored] {
        assert_eq!(step.advance(0), Ok(2));
        assert_eq!(
            step.state(),
            FixedStepState {
                tick: 5,
                backlog_ns: 7,
                ..initial
            }
        );
        assert_eq!(step.advance(2), Ok(0));
        assert_eq!(step.advance(1), Ok(1));
        assert_eq!(step.state(), FixedStepState { tick: 6, ..initial });
    }
}

#[test]
fn requires_nonzero_step_and_budget() {
    assert_eq!(FixedStep::new(0, 1), Err(FixedStepError::ZeroStep));
    assert_eq!(FixedStep::new(1, 0), Err(FixedStepError::ZeroBudget));
}

#[test]
fn bounded_batches_retain_whole_ticks_and_fractional_debt() {
    let mut fixed = FixedStep::new(10, 2).unwrap();
    assert_eq!(fixed.advance(57), Ok(2));
    assert_eq!(fixed.state().tick, 2);
    assert_eq!(fixed.state().backlog_ns, 37);
    assert_eq!(fixed.advance(0), Ok(2));
    assert_eq!(fixed.advance(0), Ok(1));
    assert_eq!(fixed.advance(0), Ok(0));
    assert_eq!(fixed.state().backlog_ns, 7);
    assert_eq!(fixed.advance(3), Ok(1));
    assert_eq!(fixed.state().tick, 6);
    assert_eq!(fixed.state().backlog_ns, 0);
}

#[test]
fn wide_total_is_allowed_when_retained_debt_fits() {
    let mut fixed = FixedStep::new(u64::MAX, 1).unwrap();
    assert_eq!(fixed.advance(u64::MAX - 1), Ok(0));
    assert_eq!(fixed.advance(u64::MAX), Ok(1));
    assert_eq!(fixed.state().backlog_ns, u64::MAX - 1);
}

#[test]
fn excess_retained_debt_does_not_consume_a_tick() {
    let mut fixed = FixedStep::new(10, 1).unwrap();
    assert_eq!(fixed.advance(u64::MAX), Ok(1));
    let before = fixed;
    assert_eq!(fixed.advance(21), Err(FixedStepError::Overflow));
    assert_eq!(fixed, before);
    assert_eq!(fixed.advance(0), Ok(1));
}

#[test]
fn rejects_ticks_that_could_never_be_drained() {
    let mut fixed = FixedStep::new(1, u32::MAX).unwrap();
    assert_eq!(fixed.advance(u64::MAX), Ok(u32::MAX));
    let before = fixed;
    assert_eq!(fixed.advance(1), Err(FixedStepError::Overflow));
    assert_eq!(fixed, before);
    assert_eq!(fixed.advance(0), Ok(u32::MAX));
}

#[test]
fn restore_rejects_invalid_settings_and_unreachable_ticks() {
    let state = FixedStep::new(4, 2).unwrap().state();
    assert_eq!(
        FixedStep::from_state(FixedStepState {
            step_ns: 0,
            ..state
        }),
        Err(FixedStepError::ZeroStep)
    );
    assert_eq!(
        FixedStep::from_state(FixedStepState { budget: 0, ..state }),
        Err(FixedStepError::ZeroBudget)
    );
    assert_eq!(
        FixedStep::from_state(FixedStepState {
            tick: u64::MAX - 1,
            backlog_ns: 8,
            ..state
        }),
        Err(FixedStepError::Overflow)
    );
}

#[test]
fn last_tick_can_be_issued_once_and_failures_preserve_the_remainder() {
    let mut fixed = FixedStep::from_state(FixedStepState {
        step_ns: 4,
        budget: 2,
        tick: u64::MAX - 1,
        backlog_ns: 7,
    })
    .unwrap();
    let before = fixed;
    assert_eq!(fixed.advance(1), Err(FixedStepError::Overflow));
    assert_eq!(fixed, before);
    assert_eq!(fixed.advance(0), Ok(1));
    assert_eq!(fixed.state().tick, u64::MAX);
    assert_eq!(fixed.state().backlog_ns, 3);
    assert_eq!(fixed.advance(1), Err(FixedStepError::Overflow));
}

#[test]
fn drained_batches_match_partitioned_input_after_restoration() {
    for step in 1..=12 {
        for budget in 1..=4 {
            let mut whole = FixedStep::new(step, budget).unwrap();
            let mut split = whole;
            whole.advance(45).unwrap();
            for delta in [3, 0, 20, 1, 21] {
                split = FixedStep::from_state(split.state()).unwrap();
                split.advance(delta).unwrap();
            }
            for fixed in [&mut whole, &mut split] {
                for _ in 0..45 {
                    if fixed.advance(0).unwrap() == 0 {
                        break;
                    }
                }
                assert_eq!(fixed.state().tick, 45 / step);
                assert_eq!(fixed.state().backlog_ns, 45 % step);
            }
            assert_eq!(split, whole);
        }
    }
}
