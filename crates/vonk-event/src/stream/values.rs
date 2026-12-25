use super::{Revision, StreamId};
use std::fmt;

/// Logical quotas, independent of physical database overhead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum distinct timelines.
    pub streams: usize,
    /// Total confirmed ticks, including empty ones.
    pub batches: usize,
    /// Total admitted records.
    pub events: usize,
    /// Retained checkpoints per stream.
    pub snapshots: usize,
    /// Maximum named replays.
    pub replays: usize,
    /// Maximum bytes per payload, configuration or image.
    pub payload: usize,
    /// Total canonical bytes, including headers and saves.
    pub bytes: usize,
    /// Maximum batches per read, positive for usable streams.
    pub page: usize,
    /// Maximum portable file bytes.
    pub archive: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            streams: 64,
            batches: 1_000_000,
            events: 4_000_000,
            snapshots: 16,
            replays: 1024,
            payload: 1 << 20,
            bytes: 64 << 20,
            page: 64,
            archive: 128 << 20,
        }
    }
}

/// Identity to verify after reopening an uncertain write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// New timeline.
    Create(StreamId),
    /// Batch at the expected offset.
    Append(StreamId, Revision),
    /// Exact saved checkpoint.
    Snapshot(StreamId, Revision),
    /// Named prefix or atomic import.
    Replay(u64),
    /// Replacement file at the requested destination.
    Replace,
}
/// Shared error classifications. No variant carries gameplay bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// Enable the selected adapter at build time.
    BackendUnavailable,
    /// The timeline was never created.
    StreamNotFound(StreamId),
    /// Missing or evicted checkpoint.
    SnapshotNotFound(StreamId, Revision),
    /// Unknown replay identifier.
    ReplayNotFound(u64),
    /// Destination already has this identifier or path.
    Duplicate,
    /// Another batch advanced this stream.
    Conflict {
        /// Timeline being appended.
        id: StreamId,
        /// Original caller precondition.
        expected: Revision,
        /// Head observed under the write lock.
        actual: Revision,
    },
    /// Invalid request or admission metadata.
    Invalid(&'static str),
    /// Logical quota, arithmetic or reservation limit.
    Capacity,
    /// Database lock timeout.
    Busy,
    /// Filesystem or device failure.
    Io(std::io::ErrorKind),
    /// Unsupported format, rules or schema.
    Incompatible,
    /// Invalid encoding or inconsistent stored metadata.
    Corrupt,
    /// Broken interior record.
    CorruptBatch(StreamId, Revision),
    /// Reopen and verify this operation before retrying.
    CommitUnknown(Operation),
}
impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "recording store: {self:?}")
    }
}
impl std::error::Error for StoreError {}
impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            Self::Corrupt
        } else {
            Self::Io(e.kind())
        }
    }
}
