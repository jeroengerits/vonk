//! Commands due at simulation ticks.
//!
//! # Examples
//!
//! ```
//! use vonk_event::scheduler::TickScheduler;
//!
//! let mut queue = TickScheduler::new(8);
//! queue.advance_to(120)?;
//! queue.schedule_after(3, "respawn")?;
//! let mut restored = TickScheduler::restore(8, queue.checkpoint())?;
//! assert_eq!(restored.advance_to(123)?, ["respawn"]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod checkpoint;
pub use checkpoint::{RestoreError, Scheduled, SchedulerCheckpoint};

use std::{collections::BTreeMap, fmt, sync::Arc};

/// A cancellation token valid only for its originating scheduler and slot generation.
#[derive(Clone, Debug)]
pub struct ScheduleHandle {
    owner: Arc<()>,
    slot: usize,
    generation: u64,
}

impl ScheduleHandle {
    /// Stable insertion position for matching a handle after snapshot restoration.
    #[must_use]
    pub const fn sequence(&self) -> u64 {
        self.generation
    }
}

/// Why a command could not be scheduled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleReason {
    /// Process a tick before scheduling relative to it.
    Uninitialized,
    /// A delay must advance the clock.
    ZeroDelay,
    /// The relative deadline exceeds the tick range.
    TickOverflow,
    /// The deadline is at or before the last processed tick.
    AlreadyProcessed,
    /// Cancel or deliver existing commands to free a slot.
    Full,
    /// The insertion counter has no representable successor.
    SequenceExhausted,
}

/// A rejected command returned intact to its producer.
pub struct ScheduleError<C> {
    /// The failed precondition.
    pub reason: ScheduleReason,
    /// The original value available for retry or disposal.
    pub command: C,
}

impl<C> fmt::Display for ScheduleError<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.reason {
            ScheduleReason::Uninitialized => "scheduler has no current tick",
            ScheduleReason::ZeroDelay => "delay must be positive",
            ScheduleReason::TickOverflow => "deadline exceeds maximum tick",
            ScheduleReason::AlreadyProcessed => "deadline already processed",
            ScheduleReason::Full => "scheduler full",
            ScheduleReason::SequenceExhausted => "scheduler sequence exhausted",
        })
    }
}

impl<C> fmt::Debug for ScheduleError<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl<C> std::error::Error for ScheduleError<C> {}

/// The requested tick precedes the last processed tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeReversed;

impl fmt::Display for TimeReversed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("scheduler cannot advance backwards")
    }
}

impl std::error::Error for TimeReversed {}

type Key = (u64, u64);

/// A bounded queue of single-owner commands ordered by deadline, then insertion.
pub struct TickScheduler<C> {
    owner: Arc<()>,
    capacity: usize,
    current_tick: Option<u64>,
    next_sequence: u64,
    pending: BTreeMap<Key, (usize, C)>,
    slots: Vec<Option<Key>>,
    free: Vec<usize>,
}

impl<C> TickScheduler<C> {
    /// Allows at most `capacity` pending commands. Zero disables scheduling.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            owner: Arc::new(()),
            capacity,
            current_tick: None,
            next_sequence: 0,
            pending: BTreeMap::new(),
            slots: Vec::new(),
            free: Vec::new(),
        }
    }

    /// Queues a command at an absolute tick.
    ///
    /// # Errors
    ///
    /// Returns the command for a processed deadline, full queue, or exhausted sequence.
    pub fn schedule_at(
        &mut self,
        due_tick: u64,
        command: C,
    ) -> Result<ScheduleHandle, ScheduleError<C>> {
        if self.current_tick.is_some_and(|tick| due_tick <= tick) {
            return Err(ScheduleError {
                reason: ScheduleReason::AlreadyProcessed,
                command,
            });
        }
        if self.pending.len() == self.capacity {
            return Err(ScheduleError {
                reason: ScheduleReason::Full,
                command,
            });
        }
        let sequence = self.next_sequence;
        let Some(next) = sequence.checked_add(1) else {
            return Err(ScheduleError {
                reason: ScheduleReason::SequenceExhausted,
                command,
            });
        };
        self.next_sequence = next;
        let slot = self.insert((due_tick, sequence), command);
        Ok(self.handle(slot, sequence))
    }

    fn insert(&mut self, key: Key, command: C) -> usize {
        let slot = self.free.pop().unwrap_or_else(|| {
            self.slots.push(None);
            self.slots.len() - 1
        });
        self.slots[slot] = Some(key);
        self.pending.insert(key, (slot, command));
        slot
    }

    fn handle(&self, slot: usize, generation: u64) -> ScheduleHandle {
        ScheduleHandle {
            owner: Arc::clone(&self.owner),
            slot,
            generation,
        }
    }

    /// Queues a command relative to the last tick processed by [`Self::advance_to`].
    ///
    /// # Errors
    ///
    /// Returns the command for an uninitialized clock, zero delay, tick overflow,
    /// or any failure of [`Self::schedule_at`].
    pub fn schedule_after(
        &mut self,
        delay: u64,
        command: C,
    ) -> Result<ScheduleHandle, ScheduleError<C>> {
        let Some(current) = self.current_tick else {
            return Err(ScheduleError {
                reason: ScheduleReason::Uninitialized,
                command,
            });
        };
        if delay == 0 {
            return Err(ScheduleError {
                reason: ScheduleReason::ZeroDelay,
                command,
            });
        }
        let Some(due) = current.checked_add(delay) else {
            return Err(ScheduleError {
                reason: ScheduleReason::TickOverflow,
                command,
            });
        };
        self.schedule_at(due, command)
    }

    /// Returns a pending command once. Foreign or expired tokens have no effect.
    pub fn cancel(&mut self, handle: &ScheduleHandle) -> Option<C> {
        if !Arc::ptr_eq(&self.owner, &handle.owner) {
            return None;
        }
        let key = self.slots[handle.slot]?;
        if key.1 != handle.generation {
            return None;
        }
        let (_, command) = self.pending.remove(&key)?;
        self.release(handle.slot);
        Some(command)
    }

    fn release(&mut self, slot: usize) {
        self.slots[slot] = None;
        self.free.push(slot);
    }

    /// Takes all commands due through `tick` in deadline and insertion order.
    ///
    /// Repeating the current tick returns an empty batch.
    ///
    /// # Errors
    ///
    /// Returns [`TimeReversed`] without changing state if the clock would go backwards.
    pub fn advance_to(&mut self, tick: u64) -> Result<Vec<C>, TimeReversed> {
        if self.current_tick.is_some_and(|current| tick < current) {
            return Err(TimeReversed);
        }
        self.current_tick = Some(tick);
        let mut due = Vec::new();
        while let Some(entry) = self.pending.first_entry() {
            if entry.key().0 > tick {
                break;
            }
            let (slot, command) = entry.remove();
            self.release(slot);
            due.push(command);
        }
        Ok(due)
    }
}

#[cfg(test)]
mod tests {
    use super::TickScheduler;

    #[test]
    fn repeated_cancellations_reuse_one_slot_without_leaving_deadlines_behind() {
        let mut scheduler = TickScheduler::new(1);
        for due in 0..10_000 {
            let handle = scheduler.schedule_at(due, ()).unwrap();
            assert_eq!(scheduler.cancel(&handle), Some(()));
            assert!(scheduler.pending.is_empty());
            assert_eq!(scheduler.slots.len(), 1);
            assert_eq!(scheduler.free.len(), 1);
        }
    }
}
