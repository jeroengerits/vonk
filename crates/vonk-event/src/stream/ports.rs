use super::{Limits, Page, Revision, StoreError, StreamHeader, StreamId, TickBatch};
use std::fmt;

/// Read-only access to immutable confirmed prefixes. Missing timelines return `StreamNotFound`.
pub trait StreamReader {
    /// Configured logical quotas.
    fn limits(&self) -> Limits;
    /// Retrieves the immutable initial image.
    ///
    /// # Errors
    /// Returns [`StoreError::StreamNotFound`] for an unknown timeline or a
    /// store error if its header cannot be read.
    fn header(&self, id: StreamId) -> Result<StreamHeader, StoreError>;
    /// Returns the exclusive end of the confirmed batches.
    ///
    /// # Errors
    /// Returns [`StoreError::StreamNotFound`] for an unknown timeline or a
    /// store error if its head cannot be read.
    fn head(&self, id: StreamId) -> Result<Revision, StoreError>;
    /// Returns one page of `[from, to)` in admission order.
    ///
    /// Continue at [`Page::next`] with the same `to` to keep the endpoint
    /// stable across concurrent appends.
    ///
    /// # Errors
    /// Rejects reversed or unconfirmed ranges and a zero page size. Missing
    /// streams, corrupt batches and backend failures also prevent a read.
    fn read_range(&self, id: StreamId, from: Revision, to: Revision) -> Result<Page, StoreError>;
    /// Returns the running checksum through `at`, including the stream header.
    ///
    /// # Errors
    /// Fails for an unknown stream, an unconfirmed revision or an unreadable checksum.
    fn prefix(&self, id: StreamId, at: Revision) -> Result<u32, StoreError>;
}

impl Page {
    pub(crate) fn read_checked(
        source: &(impl StreamReader + ?Sized),
        id: StreamId,
        from: Revision,
        to: Revision,
    ) -> Result<Self, StoreError> {
        let page = source.read_range(id, from, to)?;
        let count = page.batches.len();
        let end = from
            .0
            .checked_add(count as u64)
            .map(Revision)
            .ok_or(StoreError::CorruptBatch(id, from))?;
        if end > to
            || (from < to && count == 0)
            || count > source.limits().page
            || page.next != (end < to).then_some(end)
        {
            return Err(StoreError::CorruptBatch(id, from));
        }
        Ok(page)
    }
}

/// A failed append retains the attempted input for reconciliation or explicit retry.
#[derive(PartialEq, Eq)]
pub struct AppendError {
    /// Original admission order and bytes.
    pub batch: TickBatch,
    /// Check for uncertain completion before considering retry.
    pub reason: StoreError,
}
impl fmt::Debug for AppendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.reason, f)
    }
}
impl fmt::Display for AppendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.reason, f)
    }
}
impl std::error::Error for AppendError {}
/// Write access to confirmed, append-only timelines.
pub trait StreamAppender {
    /// Creates a unique timeline at revision zero after validating the header and quotas.
    ///
    /// # Errors
    /// Rejects duplicate IDs, invalid headers and quota overruns. Backend
    /// failures propagate without switching stores.
    fn create_stream(&mut self, id: StreamId, header: StreamHeader) -> Result<(), StoreError>;
    /// Appends one tick if the head matches `expected` and returns the new head.
    ///
    /// # Errors
    /// [`AppendError`] retains the batch on conflicts, invalid input, quota
    /// overruns and storage failures. For [`StoreError::CommitUnknown`], reopen
    /// the original store and call [`crate::replay::reconcile_append`] before retrying.
    fn append(
        &mut self,
        id: StreamId,
        expected: Revision,
        batch: TickBatch,
    ) -> Result<Revision, AppendError>;
}
