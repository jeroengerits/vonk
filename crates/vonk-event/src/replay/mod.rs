//! Frozen confirmed prefixes and private reconstruction.
pub mod portable;
use crate::stream::*;
mod effects;
mod reconciliation;
mod runner;
mod trace;
pub use effects::{EffectBuffer, EffectError};
pub use reconciliation::{AppendStatus, reconcile_append};
pub use runner::{
    DriverError, ExecutionMode, GameDriver, Reconstruction, ReplayError, ReplayRunner, ReplaySource,
};
pub use trace::{Difference, TraceEntry, first_difference};
/// A named prefix. Later appends and snapshot retirement never change its endpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    /// Stable save identifier.
    pub replay_id: u64,
    /// Owning timeline.
    pub stream_id: StreamId,
    /// Exclusive frozen revision.
    pub target: Revision,
    /// Header and input checksum at the endpoint.
    pub prefix: u32,
    /// Resolved revision-zero state.
    pub header: StreamHeader,
}
impl Replay {
    /// Reads one page of `[from, to)` within the frozen replay.
    ///
    /// # Errors
    /// Rejects reversed ranges, endpoints beyond the saved revision and a zero
    /// page size. A mismatched header or prefix returns [`StoreError::Corrupt`].
    /// Source read and page validation errors propagate.
    pub fn read_range<S: StreamReader + ?Sized>(
        &self,
        s: &S,
        from: Revision,
        to: Revision,
    ) -> Result<Page, StoreError> {
        self.target.page(from, to, s.limits().page)?;
        if s.prefix(self.stream_id, self.target)? != self.prefix
            || s.header(self.stream_id)? != self.header
        {
            return Err(StoreError::Corrupt);
        }
        Page::read_checked(s, self.stream_id, from, to)
    }
}
/// Lookup of immutable saved runs.
pub trait ReplayReader {
    /// Looks up a saved prefix by its stable replay ID.
    ///
    /// # Errors
    /// Returns [`StoreError::ReplayNotFound`] for an unknown ID or a store
    /// error if the saved record cannot be read.
    fn load_replay(&self, replay_id: u64) -> Result<Replay, StoreError>;
}
/// Named replay management with unique IDs.
pub trait ReplayStore: ReplayReader {
    /// Freezes a confirmed endpoint, including revision zero, under a unique ID.
    ///
    /// # Errors
    /// Fails for a duplicate ID, missing stream, unconfirmed revision, exhausted
    /// storage quota or backend failure.
    fn save_replay(
        &mut self,
        replay_id: u64,
        id: StreamId,
        target: Revision,
    ) -> Result<(), StoreError>;
}
