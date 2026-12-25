use std::fmt;

/// Portable progress and settings for one timer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimerState {
    /// Positive duration of each period in nanoseconds.
    pub period_ns: u64,
    /// Progress in nanoseconds, equal to the period only for a finished one-shot.
    pub elapsed_ns: u64,
    /// Whether the timer starts a new period after each expiration.
    pub repeating: bool,
    /// Whether incoming time is discarded.
    pub paused: bool,
}

/// A rejected timer configuration or checkpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TimerError {
    /// Every period must last at least one nanosecond.
    ZeroPeriod,
    /// Progress exceeds a period or a repeating timer is exactly at its boundary.
    InvalidProgress,
}

impl fmt::Display for TimerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroPeriod => "timer period must be positive",
            Self::InvalidProgress => "timer progress is outside its period",
        })
    }
}

impl std::error::Error for TimerError {}

/// A one-shot or repeating timer driven by supplied nanoseconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Timer(TimerState);

impl Timer {
    /// Restores the timer with its original pause and completion status.
    ///
    /// # Errors
    ///
    /// Returns [`TimerError::ZeroPeriod`] for a zero duration or
    /// [`TimerError::InvalidProgress`] for progress beyond the period.
    /// Only a completed one-shot may have progress equal to its period.
    pub fn from_state(state: TimerState) -> Result<Self, TimerError> {
        if state.period_ns == 0 {
            return Err(TimerError::ZeroPeriod);
        }
        if state.elapsed_ns > state.period_ns
            || (state.repeating && state.elapsed_ns == state.period_ns)
        {
            return Err(TimerError::InvalidProgress);
        }
        Ok(Self(state))
    }

    /// Starts a timer that fires once and stays finished until reset.
    ///
    /// # Errors
    ///
    /// Returns [`TimerError::ZeroPeriod`] for a zero duration.
    pub fn once(period_ns: u64) -> Result<Self, TimerError> {
        Self::new(period_ns, false)
    }

    /// Starts a timer that counts every elapsed period.
    ///
    /// # Errors
    ///
    /// Returns [`TimerError::ZeroPeriod`] for a zero duration.
    pub fn repeating(period_ns: u64) -> Result<Self, TimerError> {
        Self::new(period_ns, true)
    }

    fn new(period_ns: u64, repeating: bool) -> Result<Self, TimerError> {
        Self::from_state(TimerState {
            period_ns,
            elapsed_ns: 0,
            repeating,
            paused: false,
        })
    }

    /// Captures progress, including the completion of a one-shot.
    pub const fn state(&self) -> TimerState {
        self.0
    }

    /// Freezes or resumes progress without changing the current period.
    pub fn set_paused(&mut self, paused: bool) {
        self.0.paused = paused;
    }

    /// Restarts the current period and preserves the pause setting.
    pub fn reset(&mut self) {
        self.0.elapsed_ns = 0;
    }

    /// Consumes nanoseconds and returns the number of new expirations.
    ///
    /// Repeating timers retain progress into the next period. One-shots discard
    /// excess time. Paused and finished timers return zero and ignore the delta.
    #[must_use]
    pub fn advance(&mut self, delta_ns: u64) -> u64 {
        let state = &mut self.0;
        if state.paused || state.elapsed_ns == state.period_ns {
            return 0;
        }
        let remaining = state.period_ns - state.elapsed_ns;
        if delta_ns < remaining {
            state.elapsed_ns += delta_ns;
            return 0;
        }
        if !state.repeating {
            state.elapsed_ns = state.period_ns;
            return 1;
        }
        let overshoot = delta_ns - remaining;
        state.elapsed_ns = overshoot % state.period_ns;
        1 + overshoot / state.period_ns
    }
}
