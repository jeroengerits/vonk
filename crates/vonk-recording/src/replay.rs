//! Frozen confirmed prefixes and private reconstruction.
pub mod portable {
    //! Portable v1 recordings with bounded, read-only access to the frozen timeline.

    use super::Replay;
    use crate::{
        snapshot::{Snapshot, SnapshotReader, portable::snapshot_limit},
        store::RecordingStore,
        stream::{
            Limits, Page, Revision, StoreError, StreamHeader, StreamId, StreamReader, TickBatch,
            crc,
            format::{
                Archive, BATCH_FIELDS, EVENT_FIELDS, HEADER_FIELDS, Temporary, batch_prefix,
                replace,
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
    /// use vonk_recording::{replay::portable::load_replay_from, store::{RecordingStore, InMemoryEventStore, Limits}};
    /// # let bytes = include_bytes!("../tests/fixtures/embedded.vonkreplay");
    /// let file = load_replay_from(&bytes[..], Limits::default(), |h| h.game == 42)?;
    /// let mut target = InMemoryEventStore::new(Limits::default());
    /// target.import_replay(&file, file.descriptor(), file.embedded_snapshot())?;
    /// # Ok::<(), vonk_recording::store::StoreError>(())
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

        fn read_range(
            &self,
            id: StreamId,
            from: Revision,
            to: Revision,
        ) -> Result<Page, StoreError> {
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
}
use crate::stream::*;
mod effects {
    use std::{collections::BTreeMap, fmt};

    /// Rejected speculative work leaves the confirmation frontier untouched.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EffectError {
        /// Pause simulation until capacity is available.
        Full,
        /// A pending occurrence already owns this tick and key.
        Duplicate,
        /// The operation crosses a confirmed tick.
        Confirmed,
    }
    impl fmt::Display for EffectError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "speculative effect rejected: {self:?}")
        }
    }
    impl std::error::Error for EffectError {}

    /// Bounded pending effects ordered by tick and game-assigned occurrence.
    ///
    /// Confirmation transfers ownership once within this process. Durable rewards need
    /// an idempotent sink keyed by timeline, tick and occurrence.
    ///
    /// # Examples
    ///
    /// A corrected input changes the predicted outcome of tick 11. Rewind to the
    /// last valid tick before recording its replacement.
    ///
    /// ```
    /// use vonk_recording::replay::{EffectBuffer, EffectError};
    ///
    /// let mut effects = EffectBuffer::new(2);
    /// effects.push(10, 0, "jump").map_err(|(err, _)| err)?;
    /// effects.push(11, 0, "land").map_err(|(err, _)| err)?;
    /// assert_eq!(effects.rewind(10)?, 1);
    /// effects.push(11, 0, "splash").map_err(|(err, _)| err)?;
    /// assert_eq!(effects.confirm(11)?, ["jump", "splash"]);
    /// assert!(effects.confirm(11)?.is_empty());
    /// # Ok::<(), EffectError>(())
    /// ```
    pub struct EffectBuffer<E> {
        capacity: usize,
        confirmed: Option<u64>,
        pending: BTreeMap<(u64, u64), E>,
    }
    impl<E> EffectBuffer<E> {
        /// Starts with no confirmed ticks. A zero bound rejects every push.
        pub fn new(capacity: usize) -> Self {
            Self {
                capacity,
                confirmed: None,
                pending: BTreeMap::new(),
            }
        }
        /// Buffers one occurrence identified by `(tick, key)` in logarithmic time.
        ///
        /// # Errors
        /// Returns the effect intact with [`EffectError::Confirmed`] for an already
        /// confirmed tick, [`EffectError::Duplicate`] for a pending occurrence or
        /// [`EffectError::Full`] when the buffer has reached capacity.
        pub fn push(&mut self, tick: u64, key: u64, effect: E) -> Result<(), (EffectError, E)> {
            if self.confirmed.is_some_and(|last| last >= tick) {
                return Err((EffectError::Confirmed, effect));
            }
            if self.pending.contains_key(&(tick, key)) {
                return Err((EffectError::Duplicate, effect));
            }
            if self.pending.len() >= self.capacity {
                return Err((EffectError::Full, effect));
            }
            self.pending.insert((tick, key), effect);
            Ok(())
        }
        fn check(&self, tick: u64) -> Result<(), EffectError> {
            if self.confirmed.is_some_and(|last| last > tick) {
                Err(EffectError::Confirmed)
            } else {
                Ok(())
            }
        }
        /// Releases effects through `tick` in tick and key order.
        ///
        /// Call only after the input append succeeds. Repeating the last confirmed
        /// tick returns an empty vector.
        ///
        /// # Errors
        /// Returns [`EffectError::Confirmed`] if `tick` precedes the last confirmation.
        pub fn confirm(&mut self, tick: u64) -> Result<Vec<E>, EffectError> {
            self.check(tick)?;
            let mut batch = Vec::new();
            while self
                .pending
                .first_key_value()
                .is_some_and(|(&(t, _), _)| t <= tick)
            {
                if let Some((_, effect)) = self.pending.pop_first() {
                    batch.push(effect);
                }
            }
            self.confirmed = Some(tick);
            Ok(batch)
        }
        /// Discards predictions strictly after `last_valid` and reports their count.
        ///
        /// # Errors
        /// Returns [`EffectError::Confirmed`] without discarding anything if
        /// `last_valid` precedes the last confirmed tick.
        pub fn rewind(&mut self, last_valid: u64) -> Result<usize, EffectError> {
            self.check(last_valid)?;
            let before = self.pending.len();
            self.pending.retain(|&(t, _), _| t <= last_valid);
            Ok(before - self.pending.len())
        }
    }
}
mod reconciliation {
    use crate::stream::*;

    /// Outcome after reopening the original database following an uncertain append.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum AppendStatus {
        /// Matching input exists. Reconstruct through this revision without repeating effects.
        Committed(Revision),
        /// The original expected head still holds. Retry only with this precondition.
        Retry(Revision),
    }

    /// Compares an uncertain input with the exact stored batch at its original offset.
    ///
    /// Retry only if the head still equals `expected`. A matching batch confirms
    /// the append even if the journal has advanced further.
    ///
    /// # Errors
    /// Returns [`StoreError::Conflict`] for a different batch or a regressed head
    /// and [`StoreError::CorruptBatch`] for a malformed single-batch page.
    /// Read failures propagate and leave the append outcome unknown.
    pub fn reconcile_append(
        store: &(impl StreamReader + ?Sized),
        id: StreamId,
        expected: Revision,
        input: &TickBatch,
    ) -> Result<AppendStatus, StoreError> {
        let actual = store.head(id)?;
        if actual == expected {
            return Ok(AppendStatus::Retry(expected));
        }
        if actual > expected {
            let next = Revision(expected.0 + 1);
            let page = store.read_range(id, expected, next)?;
            let ([stored], None) = (page.batches.as_slice(), page.next) else {
                return Err(StoreError::CorruptBatch(id, expected));
            };
            if stored == input {
                return Ok(AppendStatus::Committed(next));
            }
        }
        Err(StoreError::Conflict {
            id,
            expected,
            actual,
        })
    }
}
mod runner {
    use super::Replay;
    use crate::{
        snapshot::{Snapshot, SnapshotReader},
        stream::*,
    };
    use std::fmt;

    /// Drivers must withhold recording and external effects outside confirmed live play.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ExecutionMode {
        /// Simulate for admission. Expose effects only after durable confirmation.
        Live,
        /// Reconstruct privately, suppressing presentation and recording.
        Replay,
        /// Buffer speculative effects pending confirmation.
        Prediction,
    }
    /// Game-side failures without state or input bytes.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum DriverError {
        /// Unsupported game, rules or codec.
        Incompatible,
        /// The decoded world failed validation.
        InvalidState,
        /// Bad schema or bytes for one input.
        Decode {
            /// Position within this tick, starting at zero.
            index: usize,
        },
        /// Critical simulation work could not complete.
        Simulation,
    }
    impl fmt::Display for DriverError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "game driver: {self:?}")
        }
    }
    impl std::error::Error for DriverError {}
    /// Game-owned codec and tick execution. Never retain handles across restoration.
    pub trait GameDriver: Sized {
        /// Whether this image version can be restored. Only unsupported versions allow fallback.
        fn supports(version: u32) -> bool;
        /// Creates a private world with fresh readers from the header or a checkpoint.
        ///
        /// # Errors
        /// Reject incompatible rules or codecs and any invalid state or logical clock.
        fn restore(header: &StreamHeader, at: Option<&Snapshot>) -> Result<Self, DriverError>;
        /// Executes one tick, including an empty batch, under the supplied effect policy.
        ///
        /// # Errors
        /// Report invalid input with its position in the batch, or a simulation
        /// failure if the driver cannot finish the tick. Discard a failed reconstruction.
        fn tick(&mut self, batch: &TickBatch, mode: ExecutionMode) -> Result<(), DriverError>;
    }
    /// Stage-specific reconstruction error.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum ReplayError {
        /// Source, quota, integrity or range error.
        Store(StoreError),
        /// A specific batch or restoration point failed.
        Driver {
            /// Timeline being reconstructed.
            id: StreamId,
            /// Failing batch offset or checkpoint revision.
            offset: Revision,
            /// Game-level diagnosis.
            reason: DriverError,
        },
    }
    impl fmt::Display for ReplayError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "reconstruction failed: {self:?}")
        }
    }
    impl std::error::Error for ReplayError {}
    impl From<StoreError> for ReplayError {
        fn from(value: StoreError) -> Self {
            Self::Store(value)
        }
    }
    /// Private result, ready to swap into the active game only after success.
    pub struct Reconstruction<G> {
        /// Game after the requested prefix.
        pub game: G,
        /// First batch simulated, or the target for an exact match.
        pub from: Revision,
        /// Unsupported checkpoints skipped newest first.
        pub skipped: Vec<Revision>,
    }
    /// Read-only capabilities required to seek.
    pub trait ReplaySource: StreamReader + SnapshotReader {}
    impl<T: StreamReader + SnapshotReader + ?Sized> ReplaySource for T {}
    /// Reconstructs one page at a time in linear suffix time.
    pub struct ReplayRunner;
    impl ReplayRunner {
        /// Reconstructs from revision zero without consulting checkpoints.
        ///
        /// Use this as a reference trace when verifying checkpoint restoration.
        ///
        /// # Errors
        /// Returns [`ReplayError::Store`] for invalid replay metadata, read failures
        /// or corrupt batches. [`ReplayError::Driver`] identifies the failing restore or tick.
        pub fn from_start<G: GameDriver>(
            s: &(impl StreamReader + ?Sized),
            r: &Replay,
        ) -> Result<Reconstruction<G>, ReplayError> {
            s.head(r.stream_id)?
                .page(Revision(0), r.target, s.limits().page)?;
            Self::verify(s, r)?;
            r.header.validate(&s.limits())?;
            Self::simulate(s, r.stream_id, r.target, &r.header, None, vec![])
        }
        fn verify(s: &(impl StreamReader + ?Sized), r: &Replay) -> Result<(), ReplayError> {
            if s.header(r.stream_id)? != r.header || s.prefix(r.stream_id, r.target)? != r.prefix {
                return Err(StoreError::Corrupt.into());
            }
            Ok(())
        }
        /// Uses the saved endpoint unless an earlier position is requested.
        ///
        /// # Errors
        /// Rejects targets beyond the saved endpoint and mismatched replay headers
        /// or prefixes. Propagates read and reconstruction errors from [`Self::seek`].
        pub fn play<G: GameDriver>(
            s: &(impl ReplaySource + ?Sized),
            r: &Replay,
            at: Option<Revision>,
        ) -> Result<Reconstruction<G>, ReplayError> {
            let target = at.unwrap_or(r.target);
            r.target.page(target, target, s.limits().page)?;
            Self::verify(s, r)?;
            Self::seek(s, r.stream_id, target)
        }
        /// Restores the newest supported checkpoint through `target` and simulates the remaining ticks.
        ///
        /// Unsupported checkpoint versions are skipped after validation. If none
        /// qualify, reconstruction starts from the stream header.
        ///
        /// # Errors
        /// Returns [`ReplayError::Store`] for unconfirmed targets, broken checkpoint
        /// links, invalid pages or read failures. Corruption stops the search.
        /// [`ReplayError::Driver`] identifies a failed restore or simulation tick.
        pub fn seek<G: GameDriver>(
            s: &(impl ReplaySource + ?Sized),
            id: StreamId,
            target: Revision,
        ) -> Result<Reconstruction<G>, ReplayError> {
            let limits = s.limits();
            s.head(id)?.page(target, target, limits.page)?;
            let header = s.header(id)?;
            header.validate(&limits)?;
            let mut skipped = vec![];
            let mut bound = target;
            let image = loop {
                let Some(image) = s.latest_at_or_before(id, bound)? else {
                    break None;
                };
                if image.stream_id != id || image.revision > bound {
                    return Err(StoreError::Corrupt.into());
                }
                image.validate(s)?;
                if G::supports(image.state_version) {
                    break Some(image);
                }
                skipped.push(image.revision);
                bound = Revision(image.revision.0 - 1);
            };
            Self::simulate(s, id, target, &header, image.as_ref(), skipped)
        }
        fn simulate<G: GameDriver>(
            s: &(impl StreamReader + ?Sized),
            id: StreamId,
            target: Revision,
            header: &StreamHeader,
            image: Option<&Snapshot>,
            skipped: Vec<Revision>,
        ) -> Result<Reconstruction<G>, ReplayError> {
            let limits = s.limits();
            let from = image.map_or(Revision(0), |i| i.revision);
            if image.is_none() && !G::supports(header.state_version) {
                return Err(ReplayError::Driver {
                    id,
                    offset: from,
                    reason: DriverError::Incompatible,
                });
            }
            let mut game = G::restore(header, image).map_err(|reason| ReplayError::Driver {
                id,
                offset: from,
                reason,
            })?;
            let mut last = image.map(|i| i.last_tick);
            let mut prefix = image.map_or_else(|| header.prefix(), |i| i.prefix);
            let mut offset = from;
            while offset < target {
                let page = Page::read_checked(s, id, offset, target)?;
                for b in page.batches {
                    let next = offset
                        .advance(last, &b)
                        .map_err(|_| StoreError::CorruptBatch(id, offset))?;
                    b.validate(&limits)?;
                    prefix = b.prefix(prefix);
                    game.tick(&b, ExecutionMode::Replay)
                        .map_err(|reason| ReplayError::Driver { id, offset, reason })?;
                    last = Some(b.tick);
                    offset = next;
                }
            }
            if s.prefix(id, target)? != prefix {
                return Err(StoreError::CorruptBatch(id, target).into());
            }
            Ok(Reconstruction {
                game,
                from,
                skipped,
            })
        }
    }
}

pub use effects::{EffectBuffer, EffectError};
pub use reconciliation::{AppendStatus, reconcile_append};
pub use runner::{
    DriverError, ExecutionMode, GameDriver, Reconstruction, ReplayError, ReplayRunner, ReplaySource,
};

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
