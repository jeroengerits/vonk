//! Standalone v1 checkpoints for exact restoration, branching and import.

use super::{HEADER_FIELDS, SNAPSHOT_FIELDS, Snapshot};
use crate::{
    store::RecordingStore,
    stream::{
        Limits, StoreError, StreamHeader, StreamReader,
        format::{Archive, replace},
    },
};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};

const MAGIC: &[u8; 8] = b"VONKSNAP";

/// Validates the exact checkpoint against `source` and flushes it to `output`.
///
/// # Errors
/// Returns the source or I/O error, a quota failure or an invalid checkpoint error.
/// A failed write can leave partial bytes in the supplied writer.
pub fn save_snapshot_to(
    source: &dyn StreamReader,
    image: &Snapshot,
    output: impl Write,
) -> Result<(), StoreError> {
    let limits = source.limits();
    if limits.snapshots == 0 {
        return Err(StoreError::Capacity);
    }
    image.validate(source)?;
    let mut archive = Archive::writer(output, limits.archive, MAGIC)?;
    archive.section(&image.encode())?;
    archive.finish()
}

/// Loads one complete checkpoint, asking the game to accept its branch header.
///
/// Restore the state privately before using [`Snapshot::branch`] for a new timeline.
/// Attaching the image to its original timeline also requires the matching prefix.
///
/// # Errors
/// Rejects I/O failures, bad framing, damage, quota excesses and incompatible images.
pub fn load_snapshot_from(
    input: impl Read,
    limits: Limits,
    compatible: impl FnOnce(&StreamHeader) -> bool,
) -> Result<Snapshot, StoreError> {
    if limits.snapshots == 0 {
        return Err(StoreError::Capacity);
    }
    let mut archive = Archive::reader(input, limits.archive, MAGIC)?;
    let mut bytes = Vec::new();
    archive.read_section(snapshot_limit(&limits), &mut bytes)?;
    archive.verify()?;
    let image = Snapshot::decode(&bytes, &limits)?;
    if image.revision.0.saturating_sub(1) > image.last_tick {
        return Err(StoreError::Corrupt);
    }
    if !compatible(&image.branch()) {
        return Err(StoreError::Incompatible);
    }
    Ok(image)
}

pub(crate) fn snapshot_limit(limits: &Limits) -> usize {
    limits.bytes.min(
        limits
            .payload
            .saturating_mul(2)
            .saturating_add(HEADER_FIELDS + SNAPSHOT_FIELDS),
    )
}

/// Replaces a standalone checkpoint via a synced sibling in a trusted directory.
///
/// # Errors
/// Propagates [`save_snapshot_to`] and filesystem errors. Rejects active database
/// paths and aliases. On [`StoreError::CommitUnknown`], reload before retrying.
pub fn save_snapshot_path(
    store: &dyn RecordingStore,
    image: &Snapshot,
    path: &Path,
) -> Result<(), StoreError> {
    replace(path, store.database_path(), |file| {
        save_snapshot_to(store, image, BufWriter::new(file))
    })
}

/// Opens and validates a standalone checkpoint without changing a store.
///
/// # Errors
/// Propagates open errors and all failures from [`load_snapshot_from`].
pub fn load_snapshot_path(
    path: &Path,
    limits: Limits,
    compatible: impl FnOnce(&StreamHeader) -> bool,
) -> Result<Snapshot, StoreError> {
    load_snapshot_from(BufReader::new(File::open(path)?), limits, compatible)
}
