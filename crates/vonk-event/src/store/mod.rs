//! Select a backend at startup. Storage never participates in live publication.
mod memory;
#[cfg(feature = "sqlite")]
mod sqlite;
pub use crate::stream::{Limits, Operation, StoreError};
use crate::stream::{StreamAppender, StreamReader};
pub use memory::InMemoryEventStore;
#[cfg(feature = "sqlite")]
pub use sqlite::SqliteEventStore;
use std::path::PathBuf;

/// Capabilities of a confirmed input journal.
pub trait EventStore: StreamReader + StreamAppender {}
impl<T: StreamReader + StreamAppender> EventStore for T {}
/// Complete recording backend.
pub trait RecordingStore:
    EventStore + crate::snapshot::SnapshotStore + crate::replay::ReplayStore
{
    /// Attaches one image to a matching confirmed prefix.
    fn import_snapshot(&mut self, snapshot: crate::snapshot::Snapshot) -> Result<(), StoreError> {
        self.save_snapshot(snapshot)
    }
    /// Atomically installs a new timeline, prefix, optional checkpoint and name.
    fn import_replay(
        &mut self,
        source: &dyn StreamReader,
        replay: &crate::replay::Replay,
        snapshot: Option<&crate::snapshot::Snapshot>,
    ) -> Result<(), StoreError>;
    /// Database file to protect from accidental replacement during export.
    fn database_path(&self) -> Option<&std::path::Path> {
        None
    }
}
/// Prevents accidentally creating a new game while opening an existing save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    /// Fail if anything occupies the destination.
    CreateNew,
    /// Require a compatible database.
    OpenExisting,
}
/// Runtime selection. SQLite needs the `sqlite` build feature.
#[derive(Debug, Clone)]
pub enum StoreConfig {
    /// Ephemeral history.
    Memory,
    /// Persistent local history.
    Sqlite {
        /// Local database file.
        path: PathBuf,
        /// Explicit creation or reopening.
        mode: OpenMode,
    },
}
/// Opens exactly the selected adapter, propagating errors without fallback.
pub fn open_store(
    config: StoreConfig,
    limits: Limits,
) -> Result<Box<dyn RecordingStore>, StoreError> {
    match config {
        StoreConfig::Memory => Ok(Box::new(InMemoryEventStore::new(limits))),
        #[cfg(feature = "sqlite")]
        StoreConfig::Sqlite { path, mode } => {
            Ok(Box::new(SqliteEventStore::open(path, mode, limits)?))
        }
        #[cfg(not(feature = "sqlite"))]
        StoreConfig::Sqlite { path: _path, .. } => Err(StoreError::BackendUnavailable),
    }
}
pub(crate) fn stage_import(
    limits: Limits,
    source: &dyn StreamReader,
    r: &crate::replay::Replay,
    snapshot: Option<&crate::snapshot::Snapshot>,
) -> Result<InMemoryEventStore, StoreError> {
    use crate::{replay::ReplayStore, snapshot::SnapshotStore, stream::Revision};
    let id = r.stream_id;
    if r.target.0 > limits.batches as u64 {
        return Err(StoreError::Capacity);
    }
    if source.header(id)? != r.header || source.prefix(id, r.target)? != r.prefix {
        return Err(StoreError::Corrupt);
    }
    let mut stage = InMemoryEventStore::new(limits);
    stage.create_stream(id, r.header.clone())?;
    let mut offset = Revision(0);
    while offset < r.target {
        let page = source.read_range(id, offset, r.target)?;
        if page.batches.is_empty() || page.batches.len() > source.limits().page {
            return Err(StoreError::CorruptBatch(id, offset));
        }
        for b in page.batches {
            offset = stage.append(id, offset, b).map_err(|e| e.reason)?;
        }
        if offset > r.target || page.next != (offset < r.target).then_some(offset) {
            return Err(StoreError::Corrupt);
        }
    }
    if stage.prefix(id, r.target)? != r.prefix {
        return Err(StoreError::Corrupt);
    }
    if let Some(image) = snapshot {
        if image.stream_id != id || image.revision > r.target {
            return Err(StoreError::Corrupt);
        }
        stage.save_snapshot(image.clone())?;
    }
    stage.save_replay(r.replay_id, id, r.target)?;
    Ok(stage)
}
pub(crate) fn charge(used: usize, amount: usize, limit: usize) -> Result<usize, StoreError> {
    used.checked_add(amount)
        .filter(|n| *n <= limit)
        .ok_or(StoreError::Capacity)
}
