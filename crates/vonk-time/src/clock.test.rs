use vonk_time::{Clock, ClockError, ClockState};

#[test]
fn fractional_clock_distinguishes_sampling_manual_input_and_restoration() {
    let mut clock = Clock::default();
    clock.set_scale(750);
    assert_eq!(clock.sample(100), Ok(0));
    assert_eq!(clock.sample(103), Ok(2));
    let base = ClockState {
        real_ns: 3,
        elapsed_ns: 2,
        scale: 750,
        carry: 250,
        paused: false,
    };
    assert_eq!(clock.state(), base);
    let mut sampled = clock;
    let mut manual = clock;
    assert_eq!(sampled.sample(128), Ok(19));
    assert_eq!(manual.advance(25), Ok(19));
    let after = ClockState {
        real_ns: 28,
        elapsed_ns: 21,
        carry: 0,
        ..base
    };
    assert_eq!(sampled.state(), after);
    assert_eq!(manual.state(), after);
    assert_eq!(sampled.sample(132), Ok(3));
    assert_eq!(manual.sample(132), Ok(0));
    assert_eq!(manual.state(), after);

    let mut slower = clock;
    slower.set_scale(500);
    assert_eq!(slower.state(), ClockState { scale: 500, ..base });
    assert_eq!(slower.sample(104), Ok(0));
    assert_eq!(slower.state().carry, 750);
    assert_eq!(slower.sample(105), Ok(1));
    assert_eq!(slower.state().carry, 250);

    clock.set_paused(true);
    let saved = ClockState {
        paused: true,
        ..base
    };
    assert_eq!(clock.state(), saved);
    assert_eq!(clock.sample(128), Ok(0));
    assert_eq!(
        clock.state(),
        ClockState {
            real_ns: 28,
            ..saved
        }
    );
    let mut restored = Clock::from_state(saved).unwrap();
    assert_eq!(restored.sample(5), Ok(0));
    assert_eq!(restored.state(), saved);
    restored.set_paused(false);
    assert_eq!(restored.sample(6), Ok(1));
    assert_eq!(
        restored.state(),
        ClockState {
            real_ns: 4,
            elapsed_ns: 3,
            carry: 0,
            ..base
        }
    );
}

#[test]
fn default_clock_runs_at_real_speed_and_accepts_zero() {
    let mut clock = Clock::default();
    assert_eq!(clock.advance(0), Ok(0));
    assert_eq!(clock.advance(17), Ok(17));
    assert_eq!(clock.state().elapsed_ns, 17);
    assert_eq!(clock.state().real_ns, 17);
}

#[test]
fn fractions_survive_zero_scale_and_scale_changes() {
    let mut clock = Clock::default();
    clock.set_scale(333);
    assert_eq!(clock.advance(3), Ok(0));
    assert_eq!(clock.state().carry, 999);
    clock.set_scale(0);
    assert_eq!(clock.advance(5), Ok(0));
    clock.set_scale(2_001);
    assert_eq!(clock.advance(1), Ok(3));
    assert_eq!(clock.state().carry, 0);
}

#[test]
fn paused_samples_consume_only_real_time() {
    let mut clock = Clock::default();
    clock.set_scale(500);
    assert_eq!(clock.sample(100), Ok(0));
    assert_eq!(clock.sample(101), Ok(0));
    clock.set_paused(true);
    assert_eq!(clock.sample(201), Ok(0));
    assert_eq!(clock.state().real_ns, 101);
    assert_eq!(clock.state().carry, 500);
    clock.set_paused(false);
    assert_eq!(clock.sample(202), Ok(1));
    assert_eq!(clock.state().elapsed_ns, 1);
}

#[test]
fn rejected_sample_keeps_anchor_and_totals() {
    let mut clock = Clock::default();
    assert_eq!(clock.sample(10), Ok(0));
    assert_eq!(clock.sample(10), Ok(0));
    let before = clock;
    assert_eq!(clock.sample(9), Err(ClockError::BackwardSample));
    assert_eq!(clock, before);
    assert_eq!(clock.sample(12), Ok(2));
}

#[test]
fn manual_time_between_samples_starts_a_new_sampling_interval() {
    let mut clock = Clock::default();
    assert_eq!(clock.sample(10), Ok(0));
    assert_eq!(clock.advance(4), Ok(4));
    assert_eq!(clock.sample(21), Ok(0));
    assert_eq!(clock.sample(25), Ok(4));
    assert_eq!(clock.state().real_ns, 8);
}

#[test]
fn wide_product_is_allowed_but_real_time_must_fit() {
    let mut clock = Clock::default();
    assert_eq!(clock.advance(u64::MAX), Ok(u64::MAX));
    clock.set_paused(true);
    let before = clock;
    assert_eq!(clock.advance(1), Err(ClockError::Overflow));
    assert_eq!(clock, before);
}

#[test]
fn scaled_delta_overflow_preserves_fraction_and_sample_anchor() {
    let mut clock = Clock::default();
    clock.set_scale(500);
    assert_eq!(clock.advance(1), Ok(0));
    clock.set_scale(u32::MAX);
    assert_eq!(clock.sample(1), Ok(0));
    let before = clock;
    assert_eq!(clock.sample(u64::MAX), Err(ClockError::Overflow));
    assert_eq!(clock, before);
    clock.set_scale(500);
    assert_eq!(clock.sample(2), Ok(1));
}

#[test]
fn cumulative_scaled_time_overflow_is_atomic() {
    let mut clock = Clock::default();
    clock.set_scale(2_000);
    assert_eq!(clock.advance(u64::MAX / 2), Ok(u64::MAX - 1));
    let before = clock;
    assert_eq!(clock.advance(1), Err(ClockError::Overflow));
    assert_eq!(clock, before);
}

#[test]
fn restore_rejects_noncanonical_and_unreachable_totals() {
    let mut clock = Clock::default();
    clock.set_scale(u32::MAX);
    assert_eq!(clock.advance(1), Ok(4_294_967));
    let limit = clock.state();
    assert_eq!(Clock::from_state(limit), Ok(clock));
    for state in [
        ClockState {
            carry: 1_000,
            elapsed_ns: 0,
            ..limit
        },
        ClockState {
            carry: 296,
            ..limit
        },
        ClockState {
            real_ns: 0,
            elapsed_ns: 1,
            carry: 0,
            ..limit
        },
    ] {
        assert_eq!(Clock::from_state(state), Err(ClockError::InvalidState));
    }
}

#[test]
fn restored_samples_rebase_and_keep_fraction_and_pause() {
    let mut clock = Clock::default();
    clock.set_scale(750);
    assert_eq!(clock.sample(100), Ok(0));
    assert_eq!(clock.sample(103), Ok(2));
    clock.set_paused(true);
    let mut restored = Clock::from_state(clock.state()).unwrap();
    assert_eq!(restored.sample(5), Ok(0));
    assert_eq!(restored.state(), clock.state());
    assert_eq!(restored.sample(7), Ok(0));
    restored.set_paused(false);
    assert_eq!(restored.advance(0), Ok(0));
    assert_eq!(restored.sample(8), Ok(1));
    assert_eq!(restored.state().real_ns, 6);
    assert_eq!(restored.state().elapsed_ns, 3);
    assert_eq!(restored.state().carry, 0);
}

#[test]
fn partitioned_updates_match_whole_updates_across_scales() {
    let mut whole = Clock::default();
    let mut split = whole;
    for scale in [1, 333, 0, 999, 1_000, 1_001, u32::MAX] {
        whole.set_scale(scale);
        split.set_scale(scale);
        let expected = whole.advance(37).unwrap();
        let mut produced = 0;
        for delta in [7, 0, 1, 19, 10] {
            split = Clock::from_state(split.state()).unwrap();
            produced += split.advance(delta).unwrap();
        }
        assert_eq!(produced, expected);
        assert_eq!(split, whole);
    }
}
