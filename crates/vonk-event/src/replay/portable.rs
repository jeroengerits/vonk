//! Portable v1 recordings with bounded, read-only access to the frozen timeline.

use super::Replay;
use crate::{
    snapshot::{Snapshot, SnapshotReader, portable::snapshot_limit},
    store::RecordingStore,
    stream::{
        Limits, Page, Revision, StoreError, StreamHeader, StreamId, StreamReader, TickBatch, crc,
        format::{
            Archive, BATCH_FIELDS, EVENT_FIELDS, HEADER_FIELDS, Temporary, batch_prefix, replace,
        },
    },
};
use std::{
    cell::RefCell,
    fmt,
    fs::File,
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
};

const MAGIC: &[u8; 8] = b"VONKRPLY";
const MIN_FILE: usize = 106;
const MIN_RECORD: usize = 36;
const DESCRIPTOR: usize = 28;
const EMPTY_BATCH_CHARGE: usize = BATCH_FIELDS + size_of::<u64>();

struct Budget {
    bytes: usize,
    events: usize,
}

impl Budget {
    fn new(limits: Limits, target: Revision) -> Result<Self, StoreError> {
        if limits.page == 0
            || limits.streams == 0
            || limits.replays == 0
            || target.0 > limits.batches as u64
            || target.0 > (limits.archive.saturating_sub(MIN_FILE) / MIN_RECORD) as u64
            || target.0
                > (limits.bytes.saturating_sub(DESCRIPTOR + HEADER_FIELDS) / EMPTY_BATCH_CHARGE)
                    as u64
        {
            return Err(StoreError::Capacity);
        }
        let bytes = limits
            .bytes
            .checked_sub(DESCRIPTOR)
            .ok_or(StoreError::Capacity)?;
        Ok(Self {
            bytes,
            events: limits.events,
        })
    }

    fn charge(&mut self, size: usize, count: usize) -> Result<(), StoreError> {
        self.bytes = self.bytes.checked_sub(size).ok_or(StoreError::Capacity)?;
        self.events = self.events.checked_sub(count).ok_or(StoreError::Capacity)?;
        Ok(())
    }
}

/// Streams the chosen prefix and optional checkpoint to `output`, then flushes it.
///
/// Pass `&mut` to retain the writer. Later appends cannot extend the chosen target.
///
/// # Errors
/// Rejects source errors, inconsistent records, quota excesses and I/O failures.
/// A failed write can leave partial bytes in the supplied writer.
pub fn save_replay_to(
    source: &dyn StreamReader,
    replay: &Replay,
    image: Option<&Snapshot>,
    output: impl Write,
) -> Result<(), StoreError> {
    let limits = source.limits();
    let id = replay.stream_id;
    let target = replay.target;
    let mut budget = Budget::new(limits, target)?;
    budget.charge(replay.header.validate(&limits)?, 0)?;
    if source.header(id)? != replay.header || source.prefix(id, target)? != replay.prefix {
        return Err(StoreError::Corrupt);
    }
    if let Some(s) = image {
        if limits.snapshots == 0 {
            return Err(StoreError::Capacity);
        }
        if s.stream_id != id || s.revision > target {
            return Err(StoreError::Corrupt);
        }
        budget.charge(s.validate(source)?, 0)?;
    }
    let mut archive = Archive::writer(output, limits.archive, MAGIC)?;
    archive.put(&replay.replay_id.to_le_bytes())?;
    archive.put(&id.0.to_le_bytes())?;
    archive.put(&target.0.to_le_bytes())?;
    archive.put(&replay.prefix.to_le_bytes())?;
    let mut bytes = replay.header.encode();
    archive.section(&bytes)?;
    let mut prefix = crc(0, &bytes);
    archive.put(&prefix.to_le_bytes())?;
    let mut at = Revision(0);
    let mut last = None;
    while at < target {
        let page = Page::read_checked(source, id, at, target)?;
        for batch in page.batches {
            let charge = batch.validate(&limits)?;
            budget.charge(charge, batch.events.len())?;
            archive.put(&at.0.to_le_bytes())?;
            at = at.advance(last, &batch)?;
            last = Some(batch.tick);
            bytes.clear();
            bytes
                .try_reserve(charge - size_of::<u64>())
                .map_err(|_| StoreError::Capacity)?;
            batch.write_to(|part| bytes.extend_from_slice(part));
            archive.section(&bytes)?;
            prefix = batch_prefix(prefix, &bytes);
            archive.put(&prefix.to_le_bytes())?;
            if let Some(s) = image.filter(|s| s.revision == at)
                && (s.last_tick != batch.tick || s.prefix != prefix)
            {
                return Err(StoreError::Corrupt);
            }
        }
    }
    if prefix != replay.prefix {
        return Err(StoreError::Corrupt);
    }
    archive.section(&image.map_or_else(Vec::new, Snapshot::encode))?;
    archive.finish()
}

/// Replaces a replay via a synced sibling in a trusted directory.
///
/// # Errors
/// Propagates [`save_replay_to`] and filesystem errors. Rejects active database
/// paths and aliases. On [`StoreError::CommitUnknown`], reload before retrying.
pub fn save_replay_path(
    store: &dyn RecordingStore,
    replay: &Replay,
    image: Option<&Snapshot>,
    path: &Path,
) -> Result<(), StoreError> {
    replace(path, store.database_path(), |file| {
        save_replay_to(store, replay, image, BufWriter::new(file))
    })
}

/// Opens and stages a complete recording independently of the source file.
///
/// # Errors
/// Propagates open errors and all failures from [`load_replay_from`].
pub fn load_replay_path(
    path: &Path,
    limits: Limits,
    compatible: impl Fn(&StreamHeader) -> bool,
) -> Result<LoadedReplay, StoreError> {
    load_replay_from(BufReader::new(File::open(path)?), limits, compatible)
}

/// Loads and validates one replay, staging long recordings in private temporary files.
///
/// `compatible` must accept the initial header and any embedded checkpoint's branch
/// header. The game driver decodes individual input payloads during reconstruction.
/// The returned reader owns its storage independently of `input`.
///
/// # Errors
/// Rejects damaged, incompatible or over-budget data and propagates I/O failures.
pub fn load_replay_from(
    input: impl Read,
    limits: Limits,
    compatible: impl Fn(&StreamHeader) -> bool,
) -> Result<LoadedReplay, StoreError> {
    let mut archive = Archive::reader(input, limits.archive, MAGIC)?;
    let replay_id = archive.u64()?;
    let stream_id = StreamId(archive.u64()?);
    let target = Revision(archive.u64()?);
    let mut budget = Budget::new(limits, target)?;
    let prefix = archive.u32()?;
    let max_header = limits
        .payload
        .saturating_mul(2)
        .saturating_add(HEADER_FIELDS);
    let mut bytes = Vec::new();
    archive.read_section(max_header.min(budget.bytes), &mut bytes)?;
    budget.charge(bytes.len(), 0)?;
    let header = StreamHeader::decode(&bytes, &limits)?;
    let mut running = crc(0, &bytes);
    if archive.u32()? != running {
        return Err(StoreError::Corrupt);
    }
    let mut stage = Stage::default();
    stage.mark(running)?;
    let mut last = None;
    for offset in 0..target.0 {
        let at = Revision(offset);
        if archive.u64()? != offset {
            return Err(StoreError::CorruptBatch(stream_id, at));
        }
        budget.charge(8, 0)?;
        let max_batch = budget
            .events
            .saturating_mul(limits.payload.saturating_add(EVENT_FIELDS))
            .saturating_add(BATCH_FIELDS);
        archive.read_section(budget.bytes.min(max_batch), &mut bytes)?;
        running = batch_prefix(running, &bytes);
        if archive.u32()? != running {
            return Err(StoreError::CorruptBatch(stream_id, at));
        }
        let batch = TickBatch::decode(
            &bytes,
            &Limits {
                events: budget.events,
                ..limits
            },
        )?;
        at.advance(last, &batch)
            .map_err(|_| StoreError::CorruptBatch(stream_id, at))?;
        last = Some(batch.tick);
        budget.charge(bytes.len(), batch.events.len())?;
        stage.data.append(&bytes)?;
        stage.mark(running)?;
    }
    if running != prefix {
        return Err(StoreError::Corrupt);
    }
    let max_image = if limits.snapshots == 0 {
        0
    } else {
        snapshot_limit(&limits).min(budget.bytes)
    };
    archive.read_section(max_image, &mut bytes)?;
    archive.verify()?;
    let image = (!bytes.is_empty())
        .then(|| Snapshot::decode(&bytes, &limits))
        .transpose()?;
    let file = LoadedReplay {
        replay: Replay {
            replay_id,
            stream_id,
            target,
            prefix,
            header,
        },
        image,
        limits,
        stage: RefCell::new(stage),
    };
    if let Some(image) = &file.image {
        if image.stream_id != stream_id || image.revision > target {
            return Err(StoreError::Corrupt);
        }
        image.validate(&file)?;
        if !compatible(&image.branch()) {
            return Err(StoreError::Incompatible);
        }
    }
    if !compatible(&file.replay.header) {
        return Err(StoreError::Incompatible);
    }
    Ok(file)
}

/// An independent read-only timeline, ready for playback or atomic import.
///
/// # Examples
/// ```
/// use vonk_event::{replay::portable::load_replay_from, store::{RecordingStore, InMemoryEventStore, Limits}};
/// # let bytes = include_bytes!("../../tests/fixtures/embedded.vonkreplay");
/// let file = load_replay_from(&bytes[..], Limits::default(), |h| h.game == 42)?;
/// let mut target = InMemoryEventStore::new(Limits::default());
/// target.import_replay(&file, file.descriptor(), file.embedded_snapshot())?;
/// # Ok::<(), vonk_event::store::StoreError>(())
/// ```
pub struct LoadedReplay {
    replay: Replay,
    image: Option<Snapshot>,
    limits: Limits,
    stage: RefCell<Stage>,
}

impl fmt::Debug for LoadedReplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedReplay")
            .field("replay_id", &self.replay.replay_id)
            .field("stream_id", &self.replay.stream_id)
            .field("target", &self.replay.target)
            .field("checkpoint", &self.image.as_ref().map(|s| s.revision))
            .finish_non_exhaustive()
    }
}

impl LoadedReplay {
    /// Returns the original save identity and frozen endpoint.
    pub fn descriptor(&self) -> &Replay {
        &self.replay
    }

    /// Borrows the validated checkpoint, if present.
    pub fn embedded_snapshot(&self) -> Option<&Snapshot> {
        self.image.as_ref()
    }
}

impl StreamReader for LoadedReplay {
    fn limits(&self) -> Limits {
        self.limits
    }

    fn header(&self, id: StreamId) -> Result<StreamHeader, StoreError> {
        self.head(id)?;
        Ok(self.replay.header.clone())
    }

    fn head(&self, id: StreamId) -> Result<Revision, StoreError> {
        if id != self.replay.stream_id {
            return Err(StoreError::StreamNotFound(id));
        }
        Ok(self.replay.target)
    }

    fn prefix(&self, id: StreamId, at: Revision) -> Result<u32, StoreError> {
        self.head(id)?.page(at, at, self.limits.page)?;
        Ok(self.stage.borrow_mut().entry(at.0)?.1)
    }

    fn read_range(&self, id: StreamId, from: Revision, to: Revision) -> Result<Page, StoreError> {
        let end = self.head(id)?.page(from, to, self.limits.page)?;
        let mut stage = self.stage.borrow_mut();
        let (mut start, mut prefix) = stage.entry(from.0)?;
        let mut batches = Vec::new();
        let mut bytes = Vec::new();
        for offset in from.0..end.0 {
            let (stop, expected) = stage.entry(offset + 1)?;
            let size = stop
                .checked_sub(start)
                .filter(|n| *n <= self.limits.bytes as u64)
                .ok_or(StoreError::Corrupt)?;
            let size = usize::try_from(size).map_err(|_| StoreError::Capacity)?;
            bytes
                .try_reserve(size.saturating_sub(bytes.len()))
                .map_err(|_| StoreError::Capacity)?;
            bytes.resize(size, 0);
            stage.data.read_at(start, &mut bytes)?;
            if batch_prefix(prefix, &bytes) != expected {
                return Err(StoreError::CorruptBatch(id, Revision(offset)));
            }
            batches.push(TickBatch::decode(&bytes, &self.limits)?);
            (start, prefix) = (stop, expected);
        }
        Ok(Page {
            batches,
            next: (end < to).then_some(end),
        })
    }
}

impl SnapshotReader for LoadedReplay {
    fn load_snapshot(&self, id: StreamId, at: Revision) -> Result<Snapshot, StoreError> {
        self.head(id)?;
        self.image
            .as_ref()
            .filter(|s| s.revision == at)
            .cloned()
            .ok_or(StoreError::SnapshotNotFound(id, at))
    }

    fn latest_at_or_before(
        &self,
        id: StreamId,
        target: Revision,
    ) -> Result<Option<Snapshot>, StoreError> {
        self.head(id)?;
        Ok(self
            .image
            .as_ref()
            .filter(|s| s.revision <= target)
            .cloned())
    }
}

#[derive(Default)]
struct Stage {
    index: Spool,
    data: Spool,
}

impl Stage {
    fn mark(&mut self, prefix: u32) -> Result<(), StoreError> {
        self.index.append(&self.data.len.to_le_bytes())?;
        self.index.append(&prefix.to_le_bytes())
    }

    fn entry(&mut self, revision: u64) -> Result<(u64, u32), StoreError> {
        let mut row = [0; 12];
        self.index.read_at(
            revision.checked_mul(12).ok_or(StoreError::Capacity)?,
            &mut row,
        )?;
        let mut decoder = crate::stream::Decoder(&row);
        Ok((decoder.u64()?, decoder.u32()?))
    }
}

// Spill the offset index too, so empty ticks cannot grow resident memory indefinitely.
#[derive(Default)]
struct Spool {
    len: u64,
    memory: Vec<u8>,
    disk: Option<Temporary>,
}

impl Spool {
    fn append(&mut self, bytes: &[u8]) -> Result<(), StoreError> {
        self.len = self
            .len
            .checked_add(bytes.len() as u64)
            .ok_or(StoreError::Capacity)?;
        if self.disk.is_none() && self.len > 64 * 1024 {
            let mut temp = Temporary::spool()?;
            temp.file.write_all(&self.memory)?;
            self.memory = Vec::new();
            self.disk = Some(temp);
        }
        if let Some(temp) = &mut self.disk {
            temp.file.write_all(bytes)?;
        } else {
            self.memory.extend_from_slice(bytes);
        }
        Ok(())
    }

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<(), StoreError> {
        if offset
            .checked_add(out.len() as u64)
            .is_none_or(|end| end > self.len)
        {
            return Err(StoreError::Corrupt);
        }
        if let Some(temp) = &mut self.disk {
            temp.file.seek(SeekFrom::Start(offset))?;
            temp.file.read_exact(out)?;
        } else {
            (&self.memory[offset as usize..]).read_exact(out)?;
        }
        Ok(())
    }
}
