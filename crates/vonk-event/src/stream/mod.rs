//! Ordered external inputs and canonical timeline identity.
pub(crate) mod format;
mod ports;
pub use ports::{AppendError, StreamAppender, StreamReader};
mod values;
pub(crate) use format::Decoder;
pub use values::{Limits, Operation, StoreError};
pub(crate) use vonk_checksum::crc32c as crc;

/// Caller-assigned stable timeline identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StreamId(pub u64);

/// Exclusive number of confirmed batches. Zero denotes the header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(pub u64);
impl Revision {
    /// Checks the next batch against the last tick and returns the next revision.
    ///
    /// Pass `None` only at revision zero. The first tick may have any number.
    ///
    /// # Errors
    /// Returns [`StoreError::Invalid`] if `last` disagrees with the revision or
    /// the next tick is discontinuous, and [`StoreError::Capacity`] on revision overflow.
    pub fn advance(self, last: Option<u64>, batch: &TickBatch) -> Result<Self, StoreError> {
        if (self.0 == 0) != last.is_none()
            || last.is_some_and(|t| t.checked_add(1) != Some(batch.tick))
        {
            return Err(StoreError::Invalid("tick discontinuity"));
        }
        self.0.checked_add(1).map(Self).ok_or(StoreError::Capacity)
    }
    /// Returns the exclusive end of the first page within `[from, to)`.
    ///
    /// # Errors
    /// Returns [`StoreError::Invalid`] unless `from <= to <= self` and `size > 0`.
    pub fn page(self, from: Self, to: Self, size: usize) -> Result<Self, StoreError> {
        if from > to || to > self || size == 0 {
            return Err(StoreError::Invalid("revision range or page size"));
        }
        Ok(Self(to.0.min(from.0.saturating_add(size as u64))))
    }
}

/// Immutable game configuration and state before the first admitted tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamHeader {
    /// Stable game identifier.
    pub game: u64,
    /// Nonzero rules revision.
    pub rules: u32,
    /// Positive simulation steps per second.
    pub tick_rate: u32,
    /// Nonzero initial image version.
    pub state_version: u32,
    /// Initial deterministic RNG seed.
    pub seed: u64,
    /// Game-owned deterministic settings.
    pub config: Vec<u8>,
    /// Revision-zero image.
    pub initial: Vec<u8>,
}

/// A versioned external fact in admission order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredEvent {
    /// Phase at which the input becomes available.
    pub phase: u16,
    /// Stable game-defined input kind.
    pub schema: u64,
    /// Positive codec version.
    pub version: u32,
    /// Canonical input data.
    pub payload: Vec<u8>,
}

/// Inputs for one tick, including ticks without input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickBatch {
    /// Consecutive after the first arbitrary tick.
    pub tick: u64,
    /// Increasing phase order, preserving ties.
    pub events: Vec<StoredEvent>,
}

/// Owned result for a bounded read. Keep the original upper bound on subsequent calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// Consecutive ticks starting at the requested offset.
    pub batches: Vec<TickBatch>,
    /// First unread offset, absent when the fixed range is complete.
    pub next: Option<Revision>,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revision_counts_batches_including_empty_ticks() {
        let empty = TickBatch {
            tick: 120,
            events: vec![],
        };
        assert_eq!(Revision(0).advance(None, &empty), Ok(Revision(1)));
        assert!(Revision(u64::MAX).advance(Some(119), &empty).is_err());
        assert!(Revision(1).advance(Some(118), &empty).is_err());
        assert!(Revision(1).advance(Some(u64::MAX), &empty).is_err());
        assert!(Revision(2).page(Revision(2), Revision(1), 1).is_err());
        assert_eq!(
            Revision(2).page(Revision(0), Revision(2), 1),
            Ok(Revision(1))
        );
    }
    #[test]
    fn canonical_order_and_running_crc() {
        let e = StoredEvent {
            phase: 2,
            schema: 1,
            version: 1,
            payload: vec![4],
        };
        let mut b = TickBatch {
            tick: 1,
            events: vec![e.clone(), e],
        };
        let data = b.encode();
        assert_eq!(b.prefix(0), 0xec76_7404);
        assert_eq!(TickBatch::decode(&data, &Limits::default()), Ok(b.clone()));
        b.events[1].phase = 1;
        assert!(b.validate(&Limits::default()).is_err());
        b.events[1].phase = 2;
        b.events[0].version = 0;
        assert!(b.validate(&Limits::default()).is_err());
    }
}
