use std::fmt;

/// Portable fixed-step settings, tick position and outstanding time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixedStepState {
    /// Positive number of nanoseconds per simulation tick.
    pub step_ns: u64,
    /// Positive maximum number of ticks per call.
    pub budget: u32,
    /// Last issued tick, initially zero.
    pub tick: u64,
    /// Unconsumed nanoseconds, possibly spanning several whole ticks.
    pub backlog_ns: u64,
}

/// A rejected fixed-step configuration, checkpoint or advance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixedStepError {
    /// Each tick must consume time.
    ZeroStep,
    /// Each call must permit at least one ready tick.
    ZeroBudget,
    /// The retained time or the last tick owed exceeds the available range.
    Overflow,
}

impl fmt::Display for FixedStepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroStep => "fixed step must be positive",
            Self::ZeroBudget => "tick budget must be positive",
            Self::Overflow => "fixed-step backlog or tick exceeds its range",
        })
    }
}

impl std::error::Error for FixedStepError {}

/// A bounded fixed-step accumulator that carries unprocessed time forward.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixedStep(FixedStepState);

impl FixedStep {
    /// Restores the tick position and all unconsumed time.
    ///
    /// # Errors
    ///
    /// Returns [`FixedStepError::ZeroStep`] or [`FixedStepError::ZeroBudget`]
    /// for zero settings, or [`FixedStepError::Overflow`] if the backlog
    /// contains more whole ticks than can still be issued.
    pub fn from_state(state: FixedStepState) -> Result<Self, FixedStepError> {
        if state.step_ns == 0 {
            return Err(FixedStepError::ZeroStep);
        }
        if state.budget == 0 {
            return Err(FixedStepError::ZeroBudget);
        }
        if state.backlog_ns / state.step_ns > u64::MAX - state.tick {
            return Err(FixedStepError::Overflow);
        }
        Ok(Self(state))
    }

    /// Starts at tick zero with no accumulated time.
    ///
    /// # Errors
    ///
    /// Returns [`FixedStepError::ZeroStep`] for a zero duration or
    /// [`FixedStepError::ZeroBudget`] for a zero tick budget.
    pub fn new(step_ns: u64, budget: u32) -> Result<Self, FixedStepError> {
        Self::from_state(FixedStepState {
            step_ns,
            budget,
            tick: 0,
            backlog_ns: 0,
        })
    }

    /// Captures the last issued tick, pending time and step settings.
    pub const fn state(&self) -> FixedStepState {
        self.0
    }

    /// Adds simulation nanoseconds and issues up to one budget of whole ticks.
    ///
    /// Returns the number of consecutive ticks after the previous `tick`.
    /// Passing zero drains existing backlog. Skip this call to freeze all work.
    /// For fallible processing, advance a copy and commit it with the batch.
    ///
    /// # Errors
    ///
    /// Returns [`FixedStepError::Overflow`] without changing state if the retained
    /// backlog or any tick owed, including deferred ticks, would overflow.
    pub fn advance(&mut self, delta_ns: u64) -> Result<u32, FixedStepError> {
        let total = u128::from(self.0.backlog_ns) + u128::from(delta_ns);
        let step = u128::from(self.0.step_ns);
        let ready = total / step;
        if ready > u128::from(u64::MAX - self.0.tick) {
            return Err(FixedStepError::Overflow);
        }
        let count = ready.min(u128::from(self.0.budget)) as u32;
        let pending = total - u128::from(count) * step;
        let backlog_ns = u64::try_from(pending).map_err(|_| FixedStepError::Overflow)?;
        self.0.tick += u64::from(count);
        self.0.backlog_ns = backlog_ns;
        Ok(count)
    }
}
