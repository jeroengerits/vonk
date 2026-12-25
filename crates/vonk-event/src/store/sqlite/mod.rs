#[cfg(test)]
mod interruption;
mod saves;
mod schema;
mod streams;

use super::{OpenMode, RecordingStore, charge, stage_import};
use crate::stream::*;
use rusqlite::{Connection, ErrorCode, Row, Transaction, TransactionBehavior, params};
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// A durable local recording store with one SQLite connection per handle.
///
/// Writers serialize across handles. A failed lock acquisition returns
/// [`StoreError::Busy`] after a bounded wait. On [`StoreError::CommitUnknown`],
/// reopen and compare the operation's saved contents before retrying.
#[derive(Debug)]
pub struct SqliteEventStore {
    db: Connection,
    path: PathBuf,
    limits: Limits,
}

impl SqliteEventStore {
    /// Creates a new local database or opens a compatible existing recording.
    ///
    /// Keep the database and its WAL sidecars together. Use portable exports
    /// to copy a save while a connection is active.
    ///
    /// # Examples
    /// ```
    /// use vonk_event::store::{Limits, OpenMode, SqliteEventStore};
    /// # let dir = tempfile::TempDir::new()?;
    /// let path = dir.path().join("game.db");
    /// let store = SqliteEventStore::open(&path, OpenMode::CreateNew, Limits::default())?;
    /// drop(store);
    /// let store = SqliteEventStore::open(path, OpenMode::OpenExisting, Limits::default())?;
    /// # Ok::<(), vonk_event::store::StoreError>(())
    /// ```
    ///
    /// # Errors
    /// Returns [`StoreError::Duplicate`] for an occupied creation path,
    /// [`StoreError::Incompatible`] for an unrelated or unsupported database,
    /// [`StoreError::Corrupt`] for malformed storage, or a lock or I/O error
    /// if the database cannot be opened, configured or migrated.
    pub fn open(
        path: impl AsRef<Path>,
        mode: OpenMode,
        limits: Limits,
    ) -> Result<Self, StoreError> {
        let path = std::path::absolute(path)?;
        let db = schema::open(&path, mode)?;
        Ok(Self { db, path, limits })
    }

    fn write<T>(
        &self,
        op: Operation,
        change: impl FnOnce(&mut Usage) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        // Snapshot validation reads through this same connection under the writer lock.
        let tx = Transaction::new_unchecked(&self.db, TransactionBehavior::Immediate)?;
        let mut usage = Usage::load(&tx)?;
        let result = change(&mut usage)?;
        usage.store(&tx)?;
        #[cfg(test)]
        interruption::stop_at(self, "before");
        tx.commit().map_err(|error| match StoreError::from(error) {
            StoreError::Busy => StoreError::Busy,
            _ => StoreError::CommitUnknown(op),
        })?;
        #[cfg(test)]
        interruption::stop_at(self, "after");
        Ok(result)
    }
}

// Fixed-width big-endian keys preserve unsigned order in SQLite's BLOB indexes.
fn key(n: u64) -> [u8; 8] {
    n.to_be_bytes()
}

fn number(row: &Row<'_>, index: usize) -> rusqlite::Result<u64> {
    row.get(index).map(u64::from_be_bytes)
}

fn count(row: &Row<'_>, index: usize) -> rusqlite::Result<usize> {
    usize::try_from(number(row, index)?).map_err(|_| rusqlite::Error::InvalidQuery)
}

fn blob<'a>(row: &'a Row<'_>, index: usize) -> Result<&'a [u8], StoreError> {
    row.get_ref(index)?
        .as_blob()
        .map_err(|_| StoreError::Corrupt)
}

fn change_one(db: &Connection, sql: &str, values: impl rusqlite::Params) -> Result<(), StoreError> {
    if db.execute(sql, values)? != 1 {
        return Err(StoreError::Corrupt);
    }
    Ok(())
}

struct Usage {
    streams: usize,
    batches: usize,
    events: usize,
    replays: usize,
    bytes: usize,
}

impl Usage {
    fn load(db: &Connection) -> Result<Self, StoreError> {
        Ok(db.query_row(
            "SELECT streams,batches,events,replays,bytes FROM usage WHERE singleton=1",
            [],
            |r| {
                Ok(Self {
                    streams: count(r, 0)?,
                    batches: count(r, 1)?,
                    events: count(r, 2)?,
                    replays: count(r, 3)?,
                    bytes: count(r, 4)?,
                })
            },
        )?)
    }

    fn store(&self, db: &Connection) -> Result<(), StoreError> {
        change_one(
            db,
            "UPDATE usage SET streams=?,batches=?,events=?,replays=?,bytes=? WHERE singleton=1",
            params![
                key(self.streams as u64),
                key(self.batches as u64),
                key(self.events as u64),
                key(self.replays as u64),
                key(self.bytes as u64)
            ],
        )
    }
}

#[doc(hidden)]
impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::Busy,
            Some(ErrorCode::OutOfMemory | ErrorCode::TooBig) => Self::Capacity,
            Some(ErrorCode::ReadOnly | ErrorCode::PermissionDenied) => {
                Self::Io(ErrorKind::PermissionDenied)
            }
            Some(ErrorCode::DiskFull) => Self::Io(ErrorKind::StorageFull),
            Some(
                ErrorCode::CannotOpen
                | ErrorCode::SystemIoFailure
                | ErrorCode::FileLockingProtocolFailed,
            ) => Self::Io(ErrorKind::Other),
            _ => Self::Corrupt,
        }
    }
}
