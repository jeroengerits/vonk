use std::fmt;

const NORMAL_SCALE: u32 = 1_000;

/// Portable clock totals and settings, independent of the sampling source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClockState {
    /// Total supplied nanoseconds, including time spent paused.
    pub real_ns: u64,
    /// Whole simulation nanoseconds produced since the clock started.
    pub elapsed_ns: u64,
    /// Simulation rate in thousandths of real time.
    pub scale: u32,
    /// Fraction of a simulation nanosecond, in thousandths from 0 to 999.
    pub carry: u16,
    /// Whether input time advances only the real total.
    pub paused: bool,
}

/// A rejected clock update or checkpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClockError {
    /// The sample precedes the last accepted sample.
    BackwardSample,
    /// An elapsed time exceeds the nanosecond range.
    Overflow,
    /// The fraction is out of range or the totals exceed the maximum rate.
    InvalidState,
}

impl fmt::Display for ClockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BackwardSample => "clock sample precedes the previous sample",
            Self::Overflow => "clock time exceeds the nanosecond range",
            Self::InvalidState => "clock fraction or elapsed time is out of range",
        })
    }
}

impl std::error::Error for ClockError {}

/// A manually driven clock that starts at zero and runs at real speed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Clock {
    state: ClockState,
    anchor: Option<u64>,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            state: ClockState {
                real_ns: 0,
                elapsed_ns: 0,
                scale: NORMAL_SCALE,
                carry: 0,
                paused: false,
            },
            anchor: None,
        }
    }
}

impl Clock {
    /// Restores logical time and rebases sampling at the next supplied sample.
    ///
    /// # Errors
    ///
    /// Returns [`ClockError::InvalidState`] for a carry of 1,000 or more, or
    /// if even the largest possible scale could not produce the saved time.
    pub fn from_state(state: ClockState) -> Result<Self, ClockError> {
        let produced =
            u128::from(state.elapsed_ns) * u128::from(NORMAL_SCALE) + u128::from(state.carry);
        let maximum = u128::from(state.real_ns) * u128::from(u32::MAX);
        if u32::from(state.carry) >= NORMAL_SCALE || produced > maximum {
            return Err(ClockError::InvalidState);
        }
        Ok(Self {
            state,
            anchor: None,
        })
    }

    /// Captures the logical clock without its external sampling anchor.
    pub const fn state(&self) -> ClockState {
        self.state
    }

    /// Sets the rate for future input, preserving fractional time.
    ///
    /// A scale of 1,000 runs at real speed. Zero freezes simulation time.
    pub fn set_scale(&mut self, scale: u32) {
        self.state.scale = scale;
    }

    /// Freezes or resumes simulation time while continuing to accept real time.
    pub fn set_paused(&mut self, paused: bool) {
        self.state.paused = paused;
    }

    /// Consumes real nanoseconds and returns the whole simulation nanoseconds produced.
    ///
    /// A positive manual delta clears the sampling anchor to avoid double counting.
    /// A zero delta leaves the clock unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`ClockError::Overflow`] without changing the clock if either total
    /// would exceed the nanosecond range.
    pub fn advance(&mut self, delta_ns: u64) -> Result<u64, ClockError> {
        if delta_ns == 0 {
            return Ok(0);
        }
        let state = self.state;
        let real_ns = state
            .real_ns
            .checked_add(delta_ns)
            .ok_or(ClockError::Overflow)?;
        let rate = if state.paused { 0 } else { state.scale };
        let scaled = u128::from(delta_ns) * u128::from(rate) + u128::from(state.carry);
        let unit = u128::from(NORMAL_SCALE);
        let produced = u64::try_from(scaled / unit).map_err(|_| ClockError::Overflow)?;
        let elapsed_ns = state
            .elapsed_ns
            .checked_add(produced)
            .ok_or(ClockError::Overflow)?;
        self.state = ClockState {
            real_ns,
            elapsed_ns,
            carry: (scaled % unit) as u16,
            ..state
        };
        self.anchor = None;
        Ok(produced)
    }

    /// Advances from the previous monotonic sample and returns simulation nanoseconds.
    ///
    /// The first sample sets the anchor and returns zero. Sample while paused to
    /// exclude that interval from simulation time. The current scale and pause
    /// setting apply to the entire interval since the last sample.
    ///
    /// # Errors
    ///
    /// Returns [`ClockError::BackwardSample`] for a decreasing sample or
    /// [`ClockError::Overflow`] if either total would overflow. Both preserve the
    /// previous anchor and clock state.
    pub fn sample(&mut self, now_ns: u64) -> Result<u64, ClockError> {
        let delta_ns = now_ns
            .checked_sub(self.anchor.unwrap_or(now_ns))
            .ok_or(ClockError::BackwardSample)?;
        let produced = self.advance(delta_ns)?;
        self.anchor = Some(now_ns);
        Ok(produced)
    }
}
