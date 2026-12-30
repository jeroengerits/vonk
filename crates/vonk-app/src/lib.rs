//! Fixed updates and presentation decisions for a host-driven application.
//!
//! Supply elapsed nanoseconds once per frame. Run up to the returned number
//! of gameplay updates, stopping immediately on a modal transition. Process
//! menus separately and present once if [`App::should_draw`] permits it.
//!
//! Pass elapsed time to `App::advance` once. To drain an existing backlog
//! without counting the frame twice, pass zero on subsequent calls.
//!
//! ```
//! use vonk_app::{App, FixedStepError};
//!
//! let mut app = App::new(10_000_000, 2)?;
//! assert_eq!(app.advance(35_000_000)?, 2);
//! assert_eq!(app.advance(0)?, 1);
//! app.pause();
//! assert_eq!(app.advance(50_000_000)?, 0);
//! assert!(app.should_draw());
//! assert!(app.close());
//! assert!(!app.should_draw());
//! # Ok::<(), FixedStepError>(())
//! ```

#![forbid(unsafe_code)]

use vonk_time::FixedStep;
pub use vonk_time::FixedStepError;

#[derive(Debug, Default, Eq, PartialEq)]
enum State {
    #[default]
    Running,
    Paused,
    Closed,
}

/// Clock-independent application controls. Games decide which events trigger transitions.
#[derive(Debug, Default)]
pub struct Lifecycle {
    state: State,
    muted: bool,
    restart: bool,
}

impl Lifecycle {
    /// Reports whether gameplay is suspended.
    pub fn paused(&self) -> bool {
        self.state == State::Paused
    }

    /// Suspends or resumes gameplay unless shutdown has been requested.
    pub fn set_paused(&mut self, paused: bool) {
        if !self.quitting() {
            self.state = if paused {
                State::Paused
            } else {
                State::Running
            };
        }
    }

    /// Reports the player's audio preference.
    pub fn muted(&self) -> bool {
        self.muted
    }

    /// Switches the audio preference without affecting gameplay.
    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    /// Queues a restart for the next update, coalescing repeated requests.
    pub fn request_restart(&mut self) {
        self.restart = !self.quitting();
    }

    /// Consumes a pending restart and resumes gameplay with the current audio preference.
    pub fn take_restart(&mut self) -> bool {
        let restart = std::mem::take(&mut self.restart);
        if restart {
            self.set_paused(false);
        }
        restart
    }

    /// Requests permanent shutdown, cancelling any pending restart.
    pub fn request_quit(&mut self) {
        self.state = State::Closed;
        self.restart = false;
    }

    /// Reports whether the host should stop before another update.
    pub fn quitting(&self) -> bool {
        self.state == State::Closed
    }
}

/// A fixed-step gameplay clock with pause and permanent shutdown.
#[derive(Debug)]
pub struct App {
    initial: FixedStep,
    clock: FixedStep,
    state: State,
}

impl App {
    /// Starts gameplay with `step_ns` nanoseconds per update and `budget` updates per frame.
    ///
    /// # Errors
    ///
    /// Returns [`FixedStepError::ZeroStep`] for a zero duration or
    /// [`FixedStepError::ZeroBudget`] for a zero budget.
    pub fn new(step_ns: u64, budget: u32) -> Result<Self, FixedStepError> {
        let initial = FixedStep::new(step_ns, budget)?;
        Ok(Self {
            initial,
            clock: initial,
            state: State::Running,
        })
    }

    /// Returns the number of gameplay updates due this frame, carrying excess time forward.
    ///
    /// Zero elapsed time drains backlog. Paused and closed applications ignore
    /// the delta and issue zero updates.
    ///
    /// # Errors
    ///
    /// Returns [`FixedStepError::Overflow`] without changing the clock if the
    /// pending time or tick position would overflow.
    pub fn advance(&mut self, delta_ns: u64) -> Result<u32, FixedStepError> {
        match self.state {
            State::Running => self.clock.advance(delta_ns),
            State::Paused | State::Closed => Ok(0),
        }
    }

    /// Freezes gameplay and preserves outstanding work until resume or reset.
    pub fn pause(&mut self) {
        if self.state == State::Running {
            self.state = State::Paused;
        }
    }

    /// Resumes paused gameplay. Closed applications stay closed.
    pub fn resume(&mut self) {
        if self.state == State::Paused {
            self.state = State::Running;
        }
    }

    /// Discards whole and fractional backlog and restarts the tick count.
    ///
    /// Use this on modal transitions. The application keeps its current
    /// running, paused or closed state.
    pub fn reset(&mut self) {
        self.clock = self.initial;
    }

    /// Allows one presentation per open frame, including paused and zero-update frames.
    #[must_use]
    pub fn should_draw(&self) -> bool {
        self.state != State::Closed
    }

    /// Permanently stops updates and drawing. Returns `true` once for host shutdown.
    pub fn close(&mut self) -> bool {
        let was_open = self.should_draw();
        self.state = State::Closed;
        was_open
    }
}
