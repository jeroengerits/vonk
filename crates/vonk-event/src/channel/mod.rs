use crate::{Producer, Sequence, Step, event::Record, queue::Queue};
use std::{collections::VecDeque, fmt};

/// Logical limits, independent of allocator rounding.
#[derive(Debug, Clone, Copy)]
pub struct ChannelConfig {
    /// Largest burst between commits, positive and at most `history`.
    pub max_pending: usize,
    /// Maximum number of committed records retained.
    pub history: usize,
}
/// Registration failed before the new topic became available.
#[derive(Debug, PartialEq, Eq)]
pub enum RegisterError {
    /// Require `0 < max_pending <= history`.
    InvalidLimits,
    /// This world already has the requested topic.
    Duplicate,
    /// Reduce the requested capacities.
    Reservation,
}
impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLimits => "require 0 < max_pending <= history",
            Self::Duplicate => "topic already registered",
            Self::Reservation => "unable to reserve topic capacity",
        })
    }
}
impl std::error::Error for RegisterError {}

/// Reason a fact remains owned by its producer.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PublishReason {
    /// Register this type before publishing.
    Unregistered,
    /// No more slots are available before commit.
    Full,
}
/// A rejected fact. Formatting never exposes the payload.
pub struct PublishError<E> {
    /// Original value available for retry or explicit discard.
    pub event: E,
    /// Failed precondition.
    pub reason: PublishReason,
}
impl<E> fmt::Display for PublishError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.reason {
            PublishReason::Unregistered => "register topic before publication",
            PublishReason::Full => "pending queue full",
        })
    }
}
impl<E> fmt::Debug for PublishError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl<E> std::error::Error for PublishError<E> {}

pub(crate) struct Channel<E> {
    pub pending: Queue<(E, Option<Producer>)>,
    pub history: VecDeque<Record<E>>,
    limit: usize,
    pub tail: u64,
    pub rejected: u64,
    pub discarded: u64,
    pub high_water: usize,
}
impl<E> Channel<E> {
    pub fn new(config: ChannelConfig) -> Result<Self, RegisterError> {
        if config.history < config.max_pending {
            return Err(RegisterError::InvalidLimits);
        }
        let pending = Queue::new(config.max_pending)?;
        let mut history = VecDeque::new();
        history
            .try_reserve_exact(config.history)
            .map_err(|_| RegisterError::Reservation)?;
        Ok(Self {
            pending,
            history,
            limit: config.history,
            tail: 0,
            rejected: 0,
            discarded: 0,
            high_water: 0,
        })
    }
    pub fn publish(&mut self, event: E) -> Result<(), PublishError<E>> {
        self.stage(event, None)
    }
    pub fn stage(&mut self, event: E, producer: Option<Producer>) -> Result<(), PublishError<E>> {
        self.pending.push((event, producer)).map_err(|(event, _)| {
            self.rejected = self.rejected.saturating_add(1);
            PublishError {
                event,
                reason: PublishReason::Full,
            }
        })?;
        self.high_water = self.high_water.max(self.pending.len());
        Ok(())
    }
    pub fn can_commit(&self) -> bool {
        self.tail.checked_add(self.pending.len() as u64).is_some()
    }
    pub fn commit(&mut self, step: Step) {
        for (event, producer) in self.pending.drain() {
            if self.history.len() == self.limit {
                self.history.pop_front();
            }
            self.history.push_back(Record {
                event,
                producer,
                step,
                sequence: Sequence(self.tail),
            });
            self.tail += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_wrap_and_exhaustion() {
        for (max_pending, history) in [(0, 1), (2, 1), (1, usize::MAX)] {
            assert!(
                Channel::<u8>::new(ChannelConfig {
                    max_pending,
                    history
                })
                .is_err()
            );
        }
        let mut c = Channel::new(ChannelConfig {
            max_pending: 1,
            history: 3,
        })
        .unwrap();
        for n in 0..5 {
            c.publish(n).unwrap();
            c.commit(Step::new(n, 0));
        }
        assert_eq!(
            c.history.iter().map(|r| r.event).collect::<Vec<_>>(),
            [2, 3, 4]
        );
        c.tail = u64::MAX;
        c.publish(7).unwrap();
        assert!(!c.can_commit());
    }
}
