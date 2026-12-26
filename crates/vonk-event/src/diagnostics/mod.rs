//! Topic statistics and opt-in event inspection. Counters saturate at [`u64::MAX`].
//!
//! [`EventBus::stats`](crate::EventBus::stats) reports transport activity.
//! An [`Inspector`] has its own cursor and a bounded history of observations.
//! Only polling scans committed records, so publication never calls the inspector.
//!
//! # Examples
//!
//! ```
//! use vonk_event::{diagnostics::Inspector, prelude::*};
//! # let mut bus = EventBus::new();
//! # bus.register::<u16>(ChannelConfig { max_pending: 1, history: 16 })?;
//! let mut updates = Inspector::<u16>::new(&bus, Start::Now, 8)?;
//! # bus.try_publish(7_u16)?;
//! # bus.commit(Step::new(1, 0))?;
//! updates.poll(&bus, .., None)?;
//! assert_eq!(updates.entries().next().map(|r| r.sequence), Some(Sequence(0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
mod inspector;
pub use inspector::{Inspector, InspectorStats, Observation, Preview};

use crate::{Sequence, Step};

/// A point-in-time view. Eviction measures retention pressure; only a reader can detect loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Last successful commit, including empty steps.
    pub step: Option<Step>,
    /// Successfully staged since registration.
    pub accepted: u64,
    /// Full-queue failures, including retried attempts.
    pub rejected: u64,
    /// Rejected facts explicitly abandoned through this bus.
    pub discarded: u64,
    /// Records awaiting commit.
    pub pending: usize,
    /// Peak simultaneous pending count.
    pub high_water: usize,
    /// Total records exposed.
    pub committed: u64,
    /// Current history length.
    pub retained: usize,
    /// Records removed from the front of history.
    pub evicted: u64,
    /// First retained sequence, equal to `end` when empty.
    pub base: Sequence,
    /// Exclusive committed tail.
    pub end: Sequence,
}
