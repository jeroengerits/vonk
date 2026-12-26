use vonk_app::{App, FixedStepError};

#[test]
fn lifecycle_preserves_mute_across_restart_and_quit_is_terminal() {
    let mut life = vonk_app::Lifecycle::default();
    assert!(!life.paused() && !life.muted() && !life.quitting());
    life.toggle_mute();
    life.set_paused(true);
    life.request_restart();
    assert!(life.take_restart());
    assert!(!life.take_restart());
    assert!(life.muted() && !life.paused());
    life.request_restart();
    life.request_quit();
    life.request_restart();
    assert!(!life.take_restart());
    assert!(life.quitting());
}

#[test]
fn zero_step_and_zero_budget_are_rejected() {
    assert_eq!(App::new(0, 1).unwrap_err(), FixedStepError::ZeroStep);
    assert_eq!(App::new(1, 0).unwrap_err(), FixedStepError::ZeroBudget);
}

#[test]
fn budget_defers_work_and_retains_fractional_ticks() -> Result<(), FixedStepError> {
    let mut app = App::new(10, 2)?;
    assert_eq!(app.advance(59)?, 2);
    assert_eq!(app.advance(0)?, 2);
    assert_eq!(app.advance(0)?, 1);
    assert_eq!(app.advance(1)?, 1);
    Ok(())
}

#[test]
fn equal_elapsed_totals_agree_after_backlog_drains() -> Result<(), FixedStepError> {
    fn run(deltas: &[u64]) -> Result<u32, FixedStepError> {
        let mut app = App::new(10, 2)?;
        let mut count = 0;
        for &delta in deltas {
            count += app.advance(delta)?;
        }
        while let steps @ 1.. = app.advance(0)? {
            count += steps;
        }
        Ok(count)
    }
    assert_eq!(run(&[105])?, 10);
    assert_eq!(run(&[105])?, run(&[3, 10, 32, 29, 31])?);
    Ok(())
}

#[test]
fn overflow_leaves_pending_ticks_intact() -> Result<(), FixedStepError> {
    let mut app = App::new(1, 2)?;
    assert_eq!(app.advance(u64::MAX)?, 2);
    assert_eq!(app.advance(1), Err(FixedStepError::Overflow));
    assert_eq!(app.advance(0)?, 2);
    app.reset();
    assert_eq!(app.advance(1)?, 1);
    Ok(())
}

#[test]
fn pause_freezes_backlog_and_reset_discards_it_without_resuming() -> Result<(), FixedStepError> {
    let mut app = App::new(10, 1)?;
    assert_eq!(app.advance(39)?, 1);
    app.pause();
    assert_eq!(app.advance(u64::MAX)?, 0);
    app.resume();
    assert_eq!(app.advance(0)?, 1);
    app.pause();
    app.reset();
    assert_eq!(app.advance(10)?, 0);
    app.resume();
    assert_eq!(app.advance(1)?, 0);
    assert_eq!(app.advance(9)?, 1);
    Ok(())
}

#[derive(Default)]
struct Host(Vec<&'static str>);

impl Host {
    fn frame(&mut self, app: &mut App, delta: u64) -> Result<(), FixedStepError> {
        for _ in 0..app.advance(delta)? {
            self.0.push("update");
        }
        if app.should_draw() {
            self.0.push("draw");
        }
        Ok(())
    }

    fn close(&mut self, app: &mut App) {
        if app.close() {
            self.0.push("shutdown");
        }
    }
}

#[test]
fn draw_once_per_open_frame_and_shutdown_once_even_when_paused() -> Result<(), FixedStepError> {
    let mut app = App::new(10, 2)?;
    let mut host = Host::default();
    host.frame(&mut app, 5)?;
    host.frame(&mut app, 15)?;
    app.pause();
    host.frame(&mut app, 10)?;
    host.close(&mut app);
    app.reset();
    app.resume();
    host.frame(&mut app, 10)?;
    host.close(&mut app);
    assert_eq!(
        host.0,
        ["draw", "update", "update", "draw", "draw", "shutdown"]
    );
    Ok(())
}
