use super::{OpenMode, StoreError, Usage};
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::{fs, io::ErrorKind, path::Path, time::Duration};

const APPLICATION_ID: i32 = i32::from_be_bytes(*b"VONK");
const MIGRATIONS: &[&str] = &["CREATE INDEX replays_by_stream ON replays(stream_id);
     CREATE UNIQUE INDEX batches_by_tick ON batches(stream_id, tick);"];

fn version(db: &Connection) -> Result<usize, StoreError> {
    let app: i32 = db.query_row("PRAGMA application_id", [], |row| row.get(0))?;
    let version: i32 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if app != APPLICATION_ID {
        return Err(StoreError::Incompatible);
    }
    usize::try_from(version)
        .ok()
        .filter(|&v| v <= MIGRATIONS.len())
        .ok_or(StoreError::Incompatible)
}

fn migrate(db: &mut Connection, mode: OpenMode) -> Result<(), StoreError> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let start = match mode {
        OpenMode::CreateNew => {
            tx.pragma_update(None, "application_id", APPLICATION_ID)?;
            tx.execute_batch(include_str!("schema.sql"))?;
            0
        }
        OpenMode::OpenExisting => version(&tx)?,
    };
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(start) {
        tx.execute_batch(sql)?;
        let version = i32::try_from(index + 1).map_err(|_| StoreError::Incompatible)?;
        tx.pragma_update(None, "user_version", version)?;
    }
    verify(&tx)?;
    tx.commit()?;
    Ok(())
}

fn verify(db: &Connection) -> Result<(), StoreError> {
    Usage::load(db)?;
    db.prepare(
        "SELECT stream_id,header,header_crc,head,last_tick,prefix,events,bytes FROM streams",
    )?;
    db.prepare("SELECT stream_id,offset,tick,records,data,checksum,prefix FROM batches INDEXED BY batches_by_tick")?;
    db.prepare("SELECT stream_id,revision,tick,prefix,state_version,image FROM snapshots")?;
    db.prepare(
        "SELECT replay_id,stream_id,target,prefix FROM replays INDEXED BY replays_by_stream",
    )?;
    Ok(())
}

pub(super) fn open(path: &Path, mode: OpenMode) -> Result<Connection, StoreError> {
    match mode {
        OpenMode::CreateNew => {
            fs::File::create_new(path).map_err(|e| match e.kind() {
                ErrorKind::AlreadyExists => StoreError::Duplicate,
                _ => e.into(),
            })?;
        }
        OpenMode::OpenExisting => {
            if fs::metadata(path)?.len() == 0 {
                return Err(StoreError::Corrupt);
            }
        }
    }
    let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    db.busy_timeout(Duration::from_millis(250))?;
    db.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = FULL;")?;
    if mode == OpenMode::OpenExisting && version(&db)? == MIGRATIONS.len() {
        verify(&db)?;
    } else {
        migrate(&mut db, mode)?;
    }
    // Changing the journal mode persists even when a subsequent migration rolls back.
    let journal: String = db.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
    let sync: i32 = db.query_row("PRAGMA synchronous", [], |row| row.get(0))?;
    let keys: bool = db.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?;
    if journal != "wal" || sync != 2 || !keys {
        return Err(StoreError::Io(ErrorKind::Unsupported));
    }
    Ok(db)
}
