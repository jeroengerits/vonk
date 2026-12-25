use super::Queue;
use crate::{Event, Producer, PublishError, PublishReason, RegisterError, Step};

/// Bounded FIFO owned by one logical producer for one topic.
pub struct Outbox<E> {
    pub(crate) step: Step,
    pub(crate) producer: Producer,
    pub(crate) events: Queue<E>,
}

/// A producer must finish its current batch before changing the step.
#[derive(Debug, PartialEq, Eq)]
pub struct OutboxNotEmpty;

impl std::fmt::Display for OutboxNotEmpty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("finish the current outbox before changing steps")
    }
}

impl std::error::Error for OutboxNotEmpty {}

impl<E: Event> Outbox<E> {
    /// Reserves space for `capacity` events before the producer starts work.
    ///
    /// # Errors
    /// Returns [`RegisterError::InvalidLimits`] for zero capacity or
    /// [`RegisterError::Reservation`] if reservation fails.
    pub fn new(step: Step, producer: Producer, capacity: usize) -> Result<Self, RegisterError> {
        Ok(Self {
            step,
            producer,
            events: Queue::new(capacity)?,
        })
    }

    /// Appends a fact in local production order.
    ///
    /// # Errors
    /// Returns the original value with [`PublishReason::Full`] at capacity.
    pub fn push(&mut self, event: E) -> Result<(), PublishError<E>> {
        self.events.push(event).map_err(|event| PublishError {
            event,
            reason: PublishReason::Full,
        })
    }

    /// Whether this producer has no pending facts.
    pub fn is_empty(&self) -> bool {
        self.events.len() == 0
    }

    /// Reclaims a rejected batch in production order, retaining the outbox allocation.
    ///
    /// Dropping the iterator drops any remaining facts in this batch.
    pub fn drain(&mut self) -> std::vec::Drain<'_, E> {
        self.events.drain()
    }

    /// Reuses the reserved storage for a new production step.
    ///
    /// # Errors
    /// Returns [`OutboxNotEmpty`] if the old step still has pending facts.
    pub fn begin_step(&mut self, step: Step) -> Result<(), OutboxNotEmpty> {
        if !self.is_empty() {
            return Err(OutboxNotEmpty);
        }
        self.step = step;
        Ok(())
    }
}
