use std::{collections::BTreeMap, fmt};

/// Rejected speculative work leaves the confirmation frontier untouched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectError {
    /// Pause simulation until capacity is available.
    Full,
    /// A pending occurrence already owns this tick and key.
    Duplicate,
    /// The operation crosses a confirmed tick.
    Confirmed,
}
impl fmt::Display for EffectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "speculative effect rejected: {self:?}")
    }
}
impl std::error::Error for EffectError {}

/// Bounded pending effects ordered by tick and game-assigned occurrence.
///
/// Confirmation transfers ownership once within this process. Durable rewards need
/// an idempotent sink keyed by timeline, tick and occurrence.
///
/// # Examples
///
/// A corrected input changes the predicted outcome of tick 11. Rewind to the
/// last valid tick before recording its replacement.
///
/// ```
/// use vonk_event::replay::{EffectBuffer, EffectError};
///
/// let mut effects = EffectBuffer::new(2);
/// effects.push(10, 0, "jump").map_err(|(err, _)| err)?;
/// effects.push(11, 0, "land").map_err(|(err, _)| err)?;
/// assert_eq!(effects.rewind(10)?, 1);
/// effects.push(11, 0, "splash").map_err(|(err, _)| err)?;
/// assert_eq!(effects.confirm(11)?, ["jump", "splash"]);
/// assert!(effects.confirm(11)?.is_empty());
/// # Ok::<(), EffectError>(())
/// ```
pub struct EffectBuffer<E> {
    capacity: usize,
    confirmed: Option<u64>,
    pending: BTreeMap<(u64, u64), E>,
}
impl<E> EffectBuffer<E> {
    /// Starts with no confirmed ticks. A zero bound rejects every push.
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            confirmed: None,
            pending: BTreeMap::new(),
        }
    }
    /// Buffers one occurrence identified by `(tick, key)` in logarithmic time.
    ///
    /// # Errors
    /// Returns the effect intact with [`EffectError::Confirmed`] for an already
    /// confirmed tick, [`EffectError::Duplicate`] for a pending occurrence or
    /// [`EffectError::Full`] when the buffer has reached capacity.
    pub fn push(&mut self, tick: u64, key: u64, effect: E) -> Result<(), (EffectError, E)> {
        if self.confirmed.is_some_and(|last| last >= tick) {
            return Err((EffectError::Confirmed, effect));
        }
        if self.pending.contains_key(&(tick, key)) {
            return Err((EffectError::Duplicate, effect));
        }
        if self.pending.len() >= self.capacity {
            return Err((EffectError::Full, effect));
        }
        self.pending.insert((tick, key), effect);
        Ok(())
    }
    fn check(&self, tick: u64) -> Result<(), EffectError> {
        if self.confirmed.is_some_and(|last| last > tick) {
            Err(EffectError::Confirmed)
        } else {
            Ok(())
        }
    }
    /// Releases effects through `tick` in tick and key order.
    ///
    /// Call only after the input append succeeds. Repeating the last confirmed
    /// tick returns an empty vector.
    ///
    /// # Errors
    /// Returns [`EffectError::Confirmed`] if `tick` precedes the last confirmation.
    pub fn confirm(&mut self, tick: u64) -> Result<Vec<E>, EffectError> {
        self.check(tick)?;
        let mut batch = Vec::new();
        while self
            .pending
            .first_key_value()
            .is_some_and(|(&(t, _), _)| t <= tick)
        {
            if let Some((_, effect)) = self.pending.pop_first() {
                batch.push(effect);
            }
        }
        self.confirmed = Some(tick);
        Ok(batch)
    }
    /// Discards predictions strictly after `last_valid` and reports their count.
    ///
    /// # Errors
    /// Returns [`EffectError::Confirmed`] without discarding anything if
    /// `last_valid` precedes the last confirmed tick.
    pub fn rewind(&mut self, last_valid: u64) -> Result<usize, EffectError> {
        self.check(last_valid)?;
        let before = self.pending.len();
        self.pending.retain(|&(t, _), _| t <= last_valid);
        Ok(before - self.pending.len())
    }
}
