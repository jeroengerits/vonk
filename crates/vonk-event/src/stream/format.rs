use super::{Limits, StoreError, StoredEvent, StreamHeader, TickBatch, crc};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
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

pub(crate) struct Temporary {
    pub(crate) file: File,
    cleanup: Cleanup,
}

struct Cleanup(Option<PathBuf>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}

impl Temporary {
    fn create(dir: &Path, destination: Option<&Path>) -> Result<Self, StoreError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        for _ in 0..128 {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = dir.join(format!(".vonk-{}-{n}.tmp", std::process::id()));
            if destination.is_some_and(|dest| same_name(dest, &path)) {
                continue;
            }
            match options.open(&path) {
                Ok(file) => {
                    return Ok(Self {
                        file,
                        cleanup: Cleanup(Some(path)),
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Err(StoreError::Io(io::ErrorKind::AlreadyExists))
    }

    pub(crate) fn spool() -> Result<Self, StoreError> {
        let temp = Self::create(&std::env::temp_dir(), None)?;
        #[cfg(unix)]
        {
            let mut temp = temp;
            if let Some(path) = temp.cleanup.0.as_ref() {
                fs::remove_file(path)?;
                temp.cleanup.0 = None;
            }
            Ok(temp)
        }
        #[cfg(not(unix))]
        Ok(temp)
    }
}

fn same_name(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

fn same_file(a: &fs::Metadata, b: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        (a.dev(), a.ino()) == (b.dev(), b.ino())
    }
    #[cfg(not(unix))]
    {
        // Without stable file IDs, fail closed when creation times cannot distinguish files.
        !matches!((a.created(), b.created()), (Ok(x), Ok(y)) if x != y)
    }
}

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
    replace_with(
        path,
        database,
        write,
        File::sync_all,
        |from, to| fs::rename(from, to),
        |dir| {
            #[cfg(unix)]
            File::open(dir)?.sync_all()?;
            #[cfg(not(unix))]
            let _ = dir;
            Ok(())
        },
    )
}

fn replace_with(
    path: &Path,
    database: Option<&Path>,
    write: impl FnOnce(&mut File) -> Result<(), StoreError>,
    sync: impl FnOnce(&File) -> io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
    sync_dir: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), StoreError> {
    let dest = destination(path)?;
    check_destination(&dest, database)?;
    let dir = dest.parent().ok_or(StoreError::Invalid("save directory"))?;
    let mut temp = Temporary::create(dir, Some(&dest))?;
    write(&mut temp.file)?;
    temp.file.flush()?;
    sync(&temp.file)?;
    drop(temp.file);
    check_destination(&dest, database)?;
    let from = temp.cleanup.0.as_deref().ok_or(StoreError::Corrupt)?;
    rename(from, &dest)?;
    temp.cleanup.0 = None;
    sync_dir(dir).map_err(|_| StoreError::CommitUnknown(super::Operation::Replace))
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
        let mut out = Vec::with_capacity(HEADER_FIELDS + self.config.len() + self.initial.len());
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
    use crate::stream::Operation;

    #[test]
    fn sync_rename_and_directory_failures_have_distinct_commit_points() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("slot");
        for failure in 0..4 {
            fs::write(&dest, b"old").unwrap();
            let inject = |stage| {
                if stage == failure {
                    Err(io::Error::other("injected"))
                } else {
                    Ok(())
                }
            };
            let result = replace_with(
                &dest,
                None,
                |file| {
                    file.write_all(b"new")?;
                    inject(0)?;
                    Ok(())
                },
                |_| inject(1),
                |src, target| {
                    inject(2)?;
                    fs::rename(src, target)
                },
                |_| inject(3),
            );
            if failure == 3 {
                assert_eq!(result, Err(StoreError::CommitUnknown(Operation::Replace)));
                assert_eq!(fs::read(&dest).unwrap(), b"new");
            } else {
                assert_eq!(result, Err(StoreError::Io(io::ErrorKind::Other)));
                assert_eq!(fs::read(&dest).unwrap(), b"old");
            }
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        }
    }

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
