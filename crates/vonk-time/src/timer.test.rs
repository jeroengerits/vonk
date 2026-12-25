use vonk_time::{Timer, TimerError, TimerState};

#[test]
fn both_modes_require_a_positive_period() {
    assert_eq!(Timer::once(0), Err(TimerError::ZeroPeriod));
    assert_eq!(Timer::repeating(0), Err(TimerError::ZeroPeriod));
}

#[test]
fn one_shot_stays_finished_until_reset() {
    let mut timer = Timer::once(5).unwrap();
    assert_eq!(timer.advance(4), 0);
    assert_eq!(timer.advance(u64::MAX), 1);
    assert_eq!(timer.state().elapsed_ns, 5);
    assert_eq!(timer.advance(0), 0);
    assert_eq!(timer.advance(5), 0);
    timer.reset();
    assert_eq!(timer.advance(5), 1);
}

#[test]
fn repeating_timer_counts_every_crossing_and_keeps_overshoot() {
    let mut timer = Timer::repeating(5).unwrap();
    assert_eq!(timer.advance(18), 3);
    assert_eq!(timer.state().elapsed_ns, 3);
    assert_eq!(timer.advance(2), 1);
    assert_eq!(timer.state().elapsed_ns, 0);
}

#[test]
fn counts_and_progress_cover_the_full_delta_range() {
    let mut timer = Timer::repeating(u64::MAX).unwrap();
    assert_eq!(timer.advance(u64::MAX - 1), 0);
    assert_eq!(timer.advance(u64::MAX), 1);
    assert_eq!(timer.state().elapsed_ns, u64::MAX - 1);
    assert_eq!(Timer::repeating(1).unwrap().advance(u64::MAX), u64::MAX);
}

#[test]
fn pause_freezes_progress_and_reset_preserves_pause() {
    for mut timer in [Timer::once(4).unwrap(), Timer::repeating(4).unwrap()] {
        assert_eq!(timer.advance(3), 0);
        timer.set_paused(true);
        assert_eq!(timer.advance(8), 0);
        assert_eq!(timer.state().elapsed_ns, 3);
        timer.reset();
        assert_eq!(timer.advance(4), 0);
        timer.set_paused(false);
        assert_eq!(timer.advance(3), 0);
        assert_eq!(timer.advance(1), 1);
    }
}

#[test]
fn invalid_period_and_noncanonical_progress_are_rejected() {
    let state = Timer::repeating(5).unwrap().state();
    assert_eq!(
        Timer::from_state(TimerState {
            period_ns: 0,
            ..state
        }),
        Err(TimerError::ZeroPeriod)
    );
    for invalid in [
        TimerState {
            elapsed_ns: 5,
            ..state
        },
        TimerState {
            elapsed_ns: 6,
            repeating: false,
            ..state
        },
    ] {
        assert_eq!(Timer::from_state(invalid), Err(TimerError::InvalidProgress));
    }
}

#[test]
fn snapshots_preserve_pause_and_one_shot_completion() {
    let mut timer = Timer::once(2).unwrap();
    assert_eq!(timer.advance(2), 1);
    timer.set_paused(true);
    let mut restored = Timer::from_state(timer.state()).unwrap();
    assert_eq!(restored, timer);
    restored.set_paused(false);
    assert_eq!(restored.advance(2), 0);
}

#[test]
fn interrupted_and_whole_intervals_count_the_same_expirations() {
    for period in 1..=16 {
        for mut whole in [
            Timer::once(period).unwrap(),
            Timer::repeating(period).unwrap(),
        ] {
            let mut split = whole;
            let expected = whole.advance(41);
            let mut expirations = 0;
            for delta in [1, 0, 13, 27] {
                split = Timer::from_state(split.state()).unwrap();
                expirations += split.advance(delta);
            }
            assert_eq!(expirations, expected);
            assert_eq!(split, whole);
        }
    }
}
