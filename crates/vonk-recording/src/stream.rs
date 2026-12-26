//! Ordered external inputs and canonical timeline identity.
pub(crate) mod format {
    use super::{Limits, StoreError, StoredEvent, StreamHeader, TickBatch, crc};
    use std::{
        fs::{self, File},
        io::{self, Read, Write},
        path::{Path, PathBuf},
    };

    const VERSION: u16 = 1;

    pub(crate) struct Archive<T> {
        io: T,
        remaining: usize,
        checksum: u32,
    }

    impl<T> Archive<T> {
        fn new(io: T, limit: usize) -> Result<Self, StoreError> {
            Ok(Self {
                io,
                remaining: limit.checked_sub(4).ok_or(StoreError::Capacity)?,
                checksum: 0,
            })
        }

        fn consume(&mut self, n: usize) -> Result<(), StoreError> {
            self.remaining = self.remaining.checked_sub(n).ok_or(StoreError::Capacity)?;
            Ok(())
        }
    }

    impl<W: Write> Archive<W> {
        pub(crate) fn writer(io: W, limit: usize, magic: &[u8; 8]) -> Result<Self, StoreError> {
            let mut archive = Self::new(io, limit)?;
            archive.put(magic)?;
            archive.put(&VERSION.to_le_bytes())?;
            Ok(archive)
        }

        pub(crate) fn put(&mut self, data: &[u8]) -> Result<(), StoreError> {
            self.consume(data.len())?;
            self.io.write_all(data)?;
            self.checksum = crc(self.checksum, data);
            Ok(())
        }

        pub(crate) fn section(&mut self, data: &[u8]) -> Result<(), StoreError> {
            self.put(&(data.len() as u64).to_le_bytes())?;
            self.put(data)
        }

        pub(crate) fn finish(mut self) -> Result<(), StoreError> {
            self.io.write_all(&self.checksum.to_le_bytes())?;
            self.io.flush()?;
            Ok(())
        }
    }

    impl<R: Read> Archive<R> {
        pub(crate) fn reader(io: R, limit: usize, magic: &[u8; 8]) -> Result<Self, StoreError> {
            let mut archive = Self::new(io, limit)?;
            if &archive.fixed::<8>()? != magic || u16::from_le_bytes(archive.fixed()?) != VERSION {
                return Err(StoreError::Incompatible);
            }
            Ok(archive)
        }

        fn fixed<const N: usize>(&mut self) -> Result<[u8; N], StoreError> {
            self.consume(N)?;
            let mut data = [0; N];
            self.io.read_exact(&mut data)?;
            self.checksum = crc(self.checksum, &data);
            Ok(data)
        }

        pub(crate) fn u64(&mut self) -> Result<u64, StoreError> {
            Ok(u64::from_le_bytes(self.fixed()?))
        }

        pub(crate) fn u32(&mut self) -> Result<u32, StoreError> {
            Ok(u32::from_le_bytes(self.fixed()?))
        }

        pub(crate) fn read_section(
            &mut self,
            max: usize,
            data: &mut Vec<u8>,
        ) -> Result<(), StoreError> {
            let len = usize::try_from(self.u64()?).map_err(|_| StoreError::Capacity)?;
            if len > max {
                return Err(StoreError::Capacity);
            }
            self.consume(len)?;
            data.clear();
            // A truncated stream can claim the entire archive budget in a single length word.
            while data.len() < len {
                let start = data.len();
                let chunk = (len - start).min(8192);
                data.try_reserve(chunk).map_err(|_| StoreError::Capacity)?;
                data.resize(start + chunk, 0);
                self.io.read_exact(&mut data[start..])?;
            }
            self.checksum = crc(self.checksum, data);
            Ok(())
        }

        pub(crate) fn verify(mut self) -> Result<(), StoreError> {
            let mut trailer = [0; 4];
            self.io.read_exact(&mut trailer)?;
            if u32::from_le_bytes(trailer) != self.checksum {
                return Err(StoreError::Corrupt);
            }
            loop {
                match self.io.read(&mut [0]) {
                    Ok(0) => return Ok(()),
                    Ok(_) => return Err(StoreError::Corrupt),
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e.into()),
                }
            }
        }
    }

    pub(crate) use vonk_storage::Temporary;
    use vonk_storage::{same_file, same_name};
    fn destination(path: &Path) -> Result<PathBuf, StoreError> {
        let name = path
            .file_name()
            .ok_or(StoreError::Invalid("save filename"))?;
        if !path
            .as_os_str()
            .as_encoded_bytes()
            .ends_with(name.as_encoded_bytes())
        {
            return Err(StoreError::Invalid("save path ends in directory syntax"));
        }
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Ok(dir.canonicalize()?.join(name))
    }

    fn check_destination(dest: &Path, database: Option<&Path>) -> Result<(), StoreError> {
        let existing = match fs::symlink_metadata(dest) {
            Ok(meta) if meta.is_file() => Some(meta),
            Ok(_) => {
                return Err(StoreError::Invalid(
                    "save destination must be a regular file",
                ));
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };
        let Some(db) = database else { return Ok(()) };
        for base in [destination(db)?, db.canonicalize()?] {
            for suffix in ["", "-wal", "-shm", "-journal"] {
                let mut name = base.clone().into_os_string();
                name.push(suffix);
                let protected = Path::new(&name);
                if same_name(dest, protected) {
                    return Err(StoreError::Invalid("active database path"));
                }
                if let Some(meta) = &existing {
                    match fs::metadata(protected) {
                        Ok(other) if same_file(meta, &other) => {
                            return Err(StoreError::Invalid("active database alias"));
                        }
                        Ok(_) => {}
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                        Err(e) => return Err(e.into()),
                    }
                }
            }
        }
        Ok(())
    }

    pub(crate) fn replace(
        path: &Path,
        database: Option<&Path>,
        write: impl FnOnce(&mut File) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        let dest = destination(path)?;
        vonk_storage::replace_checked(
            &dest,
            |path| check_destination(path, database),
            write,
            |_| StoreError::CommitUnknown(super::Operation::Replace),
        )
    }

    pub(crate) fn batch_prefix(prefix: u32, bytes: &[u8]) -> u32 {
        crc(crc(prefix, &(bytes.len() as u64).to_le_bytes()), bytes)
    }
    fn section(put: &mut impl FnMut(&[u8]), bytes: &[u8]) {
        put(&(bytes.len() as u64).to_le_bytes());
        put(bytes);
    }
    pub(crate) struct Decoder<'a>(pub &'a [u8]);
    impl<'a> Decoder<'a> {
        pub fn take(&mut self, n: usize) -> Result<&'a [u8], StoreError> {
            let (value, rest) = self.0.split_at_checked(n).ok_or(StoreError::Corrupt)?;
            self.0 = rest;
            Ok(value)
        }
        pub fn fixed<const N: usize>(&mut self) -> Result<[u8; N], StoreError> {
            self.take(N)?.try_into().map_err(|_| StoreError::Corrupt)
        }
        pub fn u64(&mut self) -> Result<u64, StoreError> {
            Ok(u64::from_le_bytes(self.fixed()?))
        }
        pub fn u32(&mut self) -> Result<u32, StoreError> {
            Ok(u32::from_le_bytes(self.fixed()?))
        }
        pub fn length(&mut self, max: usize) -> Result<usize, StoreError> {
            let n = usize::try_from(self.u64()?).map_err(|_| StoreError::Capacity)?;
            if n > max {
                return Err(StoreError::Capacity);
            }
            Ok(n)
        }
        pub fn bytes(&mut self, max: usize) -> Result<&'a [u8], StoreError> {
            let n = self.length(max)?;
            self.take(n)
        }
        pub fn finish(self) -> Result<(), StoreError> {
            if self.0.is_empty() {
                Ok(())
            } else {
                Err(StoreError::Corrupt)
            }
        }
    }

    pub(crate) const HEADER_FIELDS: usize = 44;
    pub(crate) const EVENT_FIELDS: usize = 22;
    pub(crate) const BATCH_FIELDS: usize = 16;

    pub(crate) struct HeaderRef<'a> {
        pub game: u64,
        pub rules: u32,
        pub tick_rate: u32,
        pub state_version: u32,
        pub seed: u64,
        pub config: &'a [u8],
        pub initial: &'a [u8],
    }

    impl HeaderRef<'_> {
        pub(crate) fn validate(&self, l: &Limits) -> Result<usize, StoreError> {
            if self.rules == 0 || self.tick_rate == 0 || self.state_version == 0 {
                return Err(StoreError::Invalid("header version or tick rate"));
            }
            if self.config.len().max(self.initial.len()) > l.payload {
                return Err(StoreError::Capacity);
            }
            HEADER_FIELDS
                .checked_add(self.config.len())
                .and_then(|n| n.checked_add(self.initial.len()))
                .filter(|n| *n <= l.bytes)
                .ok_or(StoreError::Capacity)
        }

        pub(crate) fn write_to(&self, mut put: impl FnMut(&[u8])) {
            put(&self.game.to_le_bytes());
            put(&self.rules.to_le_bytes());
            put(&self.tick_rate.to_le_bytes());
            put(&self.state_version.to_le_bytes());
            put(&self.seed.to_le_bytes());
            section(&mut put, self.config);
            section(&mut put, self.initial);
        }
    }

    impl StreamHeader {
        fn fields(&self) -> HeaderRef<'_> {
            HeaderRef {
                game: self.game,
                rules: self.rules,
                tick_rate: self.tick_rate,
                state_version: self.state_version,
                seed: self.seed,
                config: &self.config,
                initial: &self.initial,
            }
        }

        /// Checks the stream header and returns its logical byte charge.
        ///
        /// # Errors
        /// Returns [`StoreError::Invalid`] for zero rules version, state version or
        /// tick rate. [`StoreError::Capacity`] indicates a payload or total size overrun.
        pub fn validate(&self, l: &Limits) -> Result<usize, StoreError> {
            self.fields().validate(l)
        }
        /// Canonical little-endian v1 image.
        pub fn encode(&self) -> Vec<u8> {
            let mut out =
                Vec::with_capacity(HEADER_FIELDS + self.config.len() + self.initial.len());
            self.fields().write_to(|bytes| out.extend_from_slice(bytes));
            out
        }
        /// Decodes exactly one bounded stream header.
        ///
        /// # Errors
        /// Rejects truncation, trailing bytes and lengths exceeding the configured
        /// limits. Propagates header errors from [`Self::validate`].
        pub fn decode(data: &[u8], l: &Limits) -> Result<Self, StoreError> {
            if data.len() > l.bytes {
                return Err(StoreError::Capacity);
            }
            let mut d = Decoder(data);
            let h = Self {
                game: d.u64()?,
                rules: d.u32()?,
                tick_rate: d.u32()?,
                state_version: d.u32()?,
                seed: d.u64()?,
                config: d.bytes(l.payload)?.to_vec(),
                initial: d.bytes(l.payload)?.to_vec(),
            };
            d.finish()?;
            h.validate(l)?;
            Ok(h)
        }
        /// CRC-32C at revision zero.
        pub fn prefix(&self) -> u32 {
            let mut prefix = 0;
            self.fields().write_to(|bytes| prefix = crc(prefix, bytes));
            prefix
        }
    }

    impl TickBatch {
        /// Returns the validated batch size including the outer length word.
        ///
        /// # Errors
        /// Returns [`StoreError::Invalid`] for a zero event version or decreasing
        /// phase. [`StoreError::Capacity`] indicates too many events, oversized
        /// payloads or an excessive total charge.
        pub fn validate(&self, l: &Limits) -> Result<usize, StoreError> {
            if self.events.len() > l.events {
                return Err(StoreError::Capacity);
            }
            let mut size = BATCH_FIELDS + size_of::<u64>();
            let mut phase = 0;
            for e in &self.events {
                if e.version == 0 || e.phase < phase {
                    return Err(StoreError::Invalid("event phase or version"));
                }
                phase = e.phase;
                if e.payload.len() > l.payload {
                    return Err(StoreError::Capacity);
                }
                size = size
                    .checked_add(EVENT_FIELDS)
                    .and_then(|n| n.checked_add(e.payload.len()))
                    .ok_or(StoreError::Capacity)?;
            }
            if size > l.bytes {
                return Err(StoreError::Capacity);
            }
            Ok(size)
        }
        fn encoded_len(&self) -> usize {
            BATCH_FIELDS
                + self
                    .events
                    .iter()
                    .map(|e| EVENT_FIELDS + e.payload.len())
                    .sum::<usize>()
        }

        pub(crate) fn write_to(&self, mut put: impl FnMut(&[u8])) {
            put(&self.tick.to_le_bytes());
            put(&(self.events.len() as u64).to_le_bytes());
            for e in &self.events {
                put(&e.phase.to_le_bytes());
                put(&e.schema.to_le_bytes());
                put(&e.version.to_le_bytes());
                section(&mut put, &e.payload);
            }
        }

        /// Canonical batch without its outer length word.
        pub fn encode(&self) -> Vec<u8> {
            let mut out = Vec::with_capacity(self.encoded_len());
            self.write_to(|bytes| out.extend_from_slice(bytes));
            out
        }
        /// Decodes one batch without its outer length word.
        ///
        /// # Errors
        /// Rejects impossible counts, truncated payloads, trailing bytes and
        /// allocation failures. Propagates phase, version and size errors from
        /// [`Self::validate`].
        pub fn decode(data: &[u8], l: &Limits) -> Result<Self, StoreError> {
            if data.len() > l.bytes {
                return Err(StoreError::Capacity);
            }
            let mut d = Decoder(data);
            let tick = d.u64()?;
            let n = d.length(l.events)?;
            if n > d.0.len() / EVENT_FIELDS {
                return Err(StoreError::Corrupt);
            }
            let mut events = Vec::new();
            events
                .try_reserve_exact(n)
                .map_err(|_| StoreError::Capacity)?;
            for _ in 0..n {
                events.push(StoredEvent {
                    phase: u16::from_le_bytes(d.fixed()?),
                    schema: d.u64()?,
                    version: d.u32()?,
                    payload: d.bytes(l.payload)?.to_vec(),
                });
            }
            d.finish()?;
            let batch = Self { tick, events };
            batch.validate(l)?;
            Ok(batch)
        }
        /// Extends a header or batch prefix with the length-delimited batch.
        pub fn prefix(&self, prior: u32) -> u32 {
            let mut prefix = crc(prior, &(self.encoded_len() as u64).to_le_bytes());
            self.write_to(|bytes| prefix = crc(prefix, bytes));
            prefix
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn protects_database_sidecars_and_aliases_before_writing() {
            let dir = tempfile::tempdir().unwrap();
            let db = dir.path().join("game.db");
            fs::write(&db, b"game").unwrap();
            let reject = |dest: &Path| {
                assert!(replace(dest, Some(&db), |_| panic!("protected file opened")).is_err());
            };
            for suffix in ["", "-wal", "-shm", "-journal"] {
                let protected = dir.path().join(format!("game.db{suffix}"));
                reject(&protected);
                fs::write(&protected, b"game").unwrap();
                reject(&protected);
                let alias = dir.path().join(format!("alias{suffix}"));
                fs::hard_link(&protected, &alias).unwrap();
                reject(&alias);
                #[cfg(unix)]
                {
                    let link = dir.path().join(format!("link{suffix}"));
                    std::os::unix::fs::symlink(&protected, &link).unwrap();
                    reject(&link);
                }
                assert_eq!(fs::read(&protected).unwrap(), b"game");
            }
            #[cfg(unix)]
            {
                let alias = dir.path().join("alias-dir");
                std::os::unix::fs::symlink(dir.path(), &alias).unwrap();
                reject(&alias.join("game.db-wal"));
            }
        }
    }
}
mod ports {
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
        fn read_range(
            &self,
            id: StreamId,
            from: Revision,
            to: Revision,
        ) -> Result<Page, StoreError>;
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
}
pub use ports::{AppendError, StreamAppender, StreamReader};
mod values {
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
}
pub(crate) use format::Decoder;
pub use values::{Limits, Operation, StoreError};
pub(crate) use vonk_checksum::crc32c as crc;

/// Caller-assigned stable timeline identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StreamId(pub u64);

/// Exclusive number of confirmed batches. Zero denotes the header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(pub u64);
impl Revision {
    /// Checks the next batch against the last tick and returns the next revision.
    ///
    /// Pass `None` only at revision zero. The first tick may have any number.
    ///
    /// # Errors
    /// Returns [`StoreError::Invalid`] if `last` disagrees with the revision or
    /// the next tick is discontinuous, and [`StoreError::Capacity`] on revision overflow.
    pub fn advance(self, last: Option<u64>, batch: &TickBatch) -> Result<Self, StoreError> {
        if (self.0 == 0) != last.is_none()
            || last.is_some_and(|t| t.checked_add(1) != Some(batch.tick))
        {
            return Err(StoreError::Invalid("tick discontinuity"));
        }
        self.0.checked_add(1).map(Self).ok_or(StoreError::Capacity)
    }
    /// Returns the exclusive end of the first page within `[from, to)`.
    ///
    /// # Errors
    /// Returns [`StoreError::Invalid`] unless `from <= to <= self` and `size > 0`.
    pub fn page(self, from: Self, to: Self, size: usize) -> Result<Self, StoreError> {
        if from > to || to > self || size == 0 {
            return Err(StoreError::Invalid("revision range or page size"));
        }
        Ok(Self(to.0.min(from.0.saturating_add(size as u64))))
    }
}

/// Immutable game configuration and state before the first admitted tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamHeader {
    /// Stable game identifier.
    pub game: u64,
    /// Nonzero rules revision.
    pub rules: u32,
    /// Positive simulation steps per second.
    pub tick_rate: u32,
    /// Nonzero initial image version.
    pub state_version: u32,
    /// Initial deterministic RNG seed.
    pub seed: u64,
    /// Game-owned deterministic settings.
    pub config: Vec<u8>,
    /// Revision-zero image.
    pub initial: Vec<u8>,
}

/// A versioned external fact in admission order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredEvent {
    /// Phase at which the input becomes available.
    pub phase: u16,
    /// Stable game-defined input kind.
    pub schema: u64,
    /// Positive codec version.
    pub version: u32,
    /// Canonical input data.
    pub payload: Vec<u8>,
}

/// Inputs for one tick, including ticks without input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickBatch {
    /// Consecutive after the first arbitrary tick.
    pub tick: u64,
    /// Increasing phase order, preserving ties.
    pub events: Vec<StoredEvent>,
}

/// Owned result for a bounded read. Keep the original upper bound on subsequent calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// Consecutive ticks starting at the requested offset.
    pub batches: Vec<TickBatch>,
    /// First unread offset, absent when the fixed range is complete.
    pub next: Option<Revision>,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revision_counts_batches_including_empty_ticks() {
        let empty = TickBatch {
            tick: 120,
            events: vec![],
        };
        assert_eq!(Revision(0).advance(None, &empty), Ok(Revision(1)));
        assert!(Revision(u64::MAX).advance(Some(119), &empty).is_err());
        assert!(Revision(1).advance(Some(118), &empty).is_err());
        assert!(Revision(1).advance(Some(u64::MAX), &empty).is_err());
        assert!(Revision(2).page(Revision(2), Revision(1), 1).is_err());
        assert_eq!(
            Revision(2).page(Revision(0), Revision(2), 1),
            Ok(Revision(1))
        );
    }
    #[test]
    fn canonical_order_and_running_crc() {
        let e = StoredEvent {
            phase: 2,
            schema: 1,
            version: 1,
            payload: vec![4],
        };
        let mut b = TickBatch {
            tick: 1,
            events: vec![e.clone(), e],
        };
        let data = b.encode();
        assert_eq!(b.prefix(0), 0xec76_7404);
        assert_eq!(TickBatch::decode(&data, &Limits::default()), Ok(b.clone()));
        b.events[1].phase = 1;
        assert!(b.validate(&Limits::default()).is_err());
        b.events[1].phase = 2;
        b.events[0].version = 0;
        assert!(b.validate(&Limits::default()).is_err());
    }
}
