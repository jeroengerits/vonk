use super::{ScheduleHandle, TickScheduler};
use std::{collections::BTreeSet, fmt};

/// One pending command with its absolute deadline and stable tie breaker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scheduled<C> {
    /// First simulation tick eligible for delivery.
    pub due_tick: u64,
    /// Original zero-based insertion position, unique across all deadlines.
    pub sequence: u64,
    /// Game-owned command to deliver.
    pub command: C,
}

/// Logical scheduler state suitable for a game snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchedulerCheckpoint<C> {
    /// Last completed tick, or `None` before the first advance.
    pub current_tick: Option<u64>,
    /// Exclusive insertion count, including fired and cancelled commands.
    pub next_sequence: u64,
    /// Live commands in delivery order.
    pub pending: Vec<Scheduled<C>>,
}

/// A checkpoint cannot initialize a fresh scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreError {
    /// Pending commands exceed the caller's capacity.
    TooManyCommands,
    /// A pending deadline was already processed.
    InvalidDeadline,
    /// An insertion sequence is duplicated or outside the assigned range.
    InvalidSequence,
}

impl fmt::Display for RestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooManyCommands => "checkpoint exceeds scheduler capacity",
            Self::InvalidDeadline => "checkpoint contains a processed deadline",
            Self::InvalidSequence => "checkpoint contains an invalid insertion sequence",
        })
    }
}

impl std::error::Error for RestoreError {}

impl<C> TickScheduler<C> {
    /// Copies logical state without retaining runtime handles or scheduler identity.
    #[must_use]
    pub fn checkpoint(&self) -> SchedulerCheckpoint<C>
    where
        C: Clone,
    {
        SchedulerCheckpoint {
            current_tick: self.current_tick,
            next_sequence: self.next_sequence,
            pending: self
                .pending
                .iter()
                .map(|(&(due_tick, sequence), (_, command))| Scheduled {
                    due_tick,
                    sequence,
                    command: command.clone(),
                })
                .collect(),
        }
    }

    /// Rebuilds a scheduler with a fresh identity and the caller's capacity limit.
    ///
    /// Use [`Self::handles`] to reconnect cancellation tokens by insertion sequence.
    ///
    /// # Errors
    ///
    /// Returns [`RestoreError`] if the checkpoint exceeds capacity, contains a processed
    /// deadline, or has duplicate or unassigned sequences.
    pub fn restore(capacity: usize, image: SchedulerCheckpoint<C>) -> Result<Self, RestoreError> {
        if image.pending.len() > capacity {
            return Err(RestoreError::TooManyCommands);
        }
        let mut scheduler = Self::new(capacity);
        scheduler.current_tick = image.current_tick;
        scheduler.next_sequence = image.next_sequence;
        let mut seen = BTreeSet::new();
        for item in image.pending {
            if image.current_tick.is_some_and(|tick| item.due_tick <= tick) {
                return Err(RestoreError::InvalidDeadline);
            }
            if item.sequence >= image.next_sequence || !seen.insert(item.sequence) {
                return Err(RestoreError::InvalidSequence);
            }
            scheduler.insert((item.due_tick, item.sequence), item.command);
        }
        Ok(scheduler)
    }

    /// Yields local cancellation handles in delivery order. Match by [`ScheduleHandle::sequence`].
    pub fn handles(&self) -> impl Iterator<Item = ScheduleHandle> + '_ {
        self.pending
            .iter()
            .map(|(&(_, sequence), (slot, _))| self.handle(*slot, sequence))
    }
}
