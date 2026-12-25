use std::error::Error;
use vonk_time::{
    Clock, ClockError, ClockState, FixedStep, FixedStepError, FixedStepState, Timer, TimerError,
    TimerState,
};

#[test]
fn errors_support_standard_error_reporting() {
    let errors: [&dyn Error; 8] = [
        &ClockError::BackwardSample,
        &ClockError::InvalidState,
        &ClockError::Overflow,
        &FixedStepError::ZeroStep,
        &FixedStepError::ZeroBudget,
        &FixedStepError::Overflow,
        &TimerError::ZeroPeriod,
        &TimerError::InvalidProgress,
    ];
    for error in errors {
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn checkpoint_after_120_replays_each_tick_including_empty_123() -> Result<(), Box<dyn Error>> {
    let mut clock = Clock::default();
    clock.set_scale(500);
    let mut fixed = FixedStep::new(10, 1)?;
    let mut timer = Timer::once(40)?;
    assert_eq!(fixed.advance(clock.advance(81)?)?, 1);
    assert_eq!(timer.advance(10), 0);
    let saved: (ClockState, FixedStepState, TimerState) =
        (clock.state(), fixed.state(), timer.state());

    let suffix =
        |mut clock: Clock, mut fixed: FixedStep, mut timer: Timer| -> Result<_, Box<dyn Error>> {
            let mut trace = Vec::new();
            for _ in 0..3 {
                assert_eq!(fixed.advance(clock.advance(0)?)?, 1);
                trace.push((119 + fixed.state().tick, timer.advance(10)));
            }
            Ok((trace, clock.state(), fixed.state(), timer.state()))
        };
    let live = suffix(clock, fixed, timer)?;
    assert_eq!(live.0, [(121, 0), (122, 0), (123, 1)]);
    let replay = suffix(
        Clock::from_state(saved.0)?,
        FixedStep::from_state(saved.1)?,
        Timer::from_state(saved.2)?,
    )?;
    assert_eq!(replay, live);
    Ok(())
}
