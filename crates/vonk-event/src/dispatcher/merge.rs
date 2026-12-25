use super::{Outbox, Producer};
use crate::{Event, EventBus, Step};
use std::{
    any::{TypeId, type_name},
    collections::HashMap,
    fmt,
};

/// A producer required to submit one outbox for a specific event type.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Expected {
    topic: TypeId,
    name: &'static str,
    producer: Producer,
}

impl Expected {
    /// Scopes a logical producer to topic `E`.
    pub fn of<E: Event>(producer: Producer) -> Self {
        Self {
            topic: TypeId::of::<E>(),
            name: type_name::<E>(),
            producer,
        }
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} from system {}, partition {}",
            self.name, self.producer.system_order, self.producer.partition_index
        )
    }
}

/// Exclusive borrow of one typed outbox for a heterogeneous merge.
pub struct Batch<'a>(&'a mut dyn ErasedBatch);

trait ErasedBatch {
    fn key(&self) -> Expected;
    fn preflight(&self, bus: &EventBus, step: Step, total: &mut usize) -> Result<(), MergeError>;
    fn stage(&mut self, bus: &mut EventBus);
}

impl<E: Event> Outbox<E> {
    /// Includes this outbox in an [`EventBus::merge`] without transferring ownership.
    pub fn batch(&mut self) -> Batch<'_> {
        Batch(self)
    }
}

impl<E: Event> ErasedBatch for Outbox<E> {
    fn key(&self) -> Expected {
        Expected::of::<E>(self.producer)
    }

    fn preflight(&self, bus: &EventBus, step: Step, total: &mut usize) -> Result<(), MergeError> {
        if self.step != step {
            return Err(MergeError::InvalidStep);
        }
        let remaining = bus
            .remaining_pending::<E>()
            .map_err(|_| MergeError::Unregistered(self.key()))?;
        *total = total
            .checked_add(self.events.len())
            .filter(|&n| n <= remaining)
            .ok_or_else(|| MergeError::Full(self.key()))?;
        Ok(())
    }

    fn stage(&mut self, bus: &mut EventBus) {
        let channel = bus
            .channel_mut::<E>()
            .expect("preflight verified registration");
        for event in self.events.drain() {
            channel
                .stage(event, Some(self.producer))
                .expect("preflight reserved pending space");
        }
    }
}

/// A failed merge leaves all payloads in their original queues.
#[derive(Debug, PartialEq, Eq)]
pub enum MergeError {
    /// The step is stale, mismatched, or already has a merged set.
    InvalidStep,
    /// The engine expected an outbox that was absent.
    Missing(Expected),
    /// The expected set or the submissions repeat a topic and producer.
    Duplicate(Expected),
    /// This producer submitted a topic outside the expected set.
    Unexpected(Expected),
    /// The named producer submitted to an unregistered topic.
    Unregistered(Expected),
    /// This batch would exceed its topic's remaining pending capacity.
    Full(Expected),
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStep => {
                f.write_str("merge once per fresh step and match every outbox step")
            }
            Self::Missing(key) => write!(f, "missing outbox for {key}"),
            Self::Duplicate(key) => write!(f, "duplicate outbox key for {key}"),
            Self::Unexpected(key) => write!(f, "unexpected outbox for {key}"),
            Self::Unregistered(key) => write!(f, "register topic before merging {key}"),
            Self::Full(key) => write!(f, "insufficient pending capacity for {key}"),
        }
    }
}

impl std::error::Error for MergeError {}

impl EventBus {
    /// Stages a complete set of producer outputs for a later commit.
    ///
    /// Submit exactly one batch per expected topic and producer, including empty
    /// batches. Success sorts the batch handles by producer, appends each FIFO
    /// after existing pending facts and empties the outboxes for reuse. Call
    /// [`Self::commit`] with `step` before merging again.
    ///
    /// # Errors
    /// Returns [`MergeError`] for an invalid step, missing, duplicate or unexpected
    /// keys, unregistered topics or insufficient combined capacity. Preflight
    /// failures leave both the outboxes and bus unchanged.
    pub fn merge(
        &mut self,
        step: Step,
        expected: &[Expected],
        batches: &mut [Batch<'_>],
    ) -> Result<(), MergeError> {
        if self.step.is_some_and(|last| step <= last) || self.merged_step.is_some() {
            return Err(MergeError::InvalidStep);
        }
        let mut submitted = HashMap::with_capacity(expected.len());
        for &key in expected {
            if submitted.insert(key, false).is_some() {
                return Err(MergeError::Duplicate(key));
            }
        }
        let mut totals = HashMap::new();
        for batch in batches.iter() {
            let key = batch.0.key();
            let seen = submitted.get_mut(&key).ok_or(MergeError::Unexpected(key))?;
            if *seen {
                return Err(MergeError::Duplicate(key));
            }
            *seen = true;
            batch
                .0
                .preflight(self, step, totals.entry(key.topic).or_default())?;
        }
        if let Some(&key) = expected.iter().find(|key| !submitted[key]) {
            return Err(MergeError::Missing(key));
        }
        batches.sort_unstable_by_key(|batch| batch.0.key().producer);
        for batch in batches {
            batch.0.stage(self);
        }
        self.merged_step = Some(step);
        Ok(())
    }
}
