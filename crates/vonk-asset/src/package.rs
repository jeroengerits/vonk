use std::collections::{BTreeMap, BTreeSet};
use vonk_checksum::crc32c;

const VERSION: u16 = 1;
const COMPRESSION_VERSION: u16 = 1;

/// Wraps a validated VPAK in a deterministic level-six zlib stream.
///
/// # Errors
/// Returns [`Package::open`] errors for malformed archives.
pub fn compress_package(bytes: &[u8]) -> Result<Vec<u8>, PackageError> {
    Package::open(bytes, bytes.len())?;
    let mut out = b"VPKZ".to_vec();
    out.extend(COMPRESSION_VERSION.to_le_bytes());
    out.extend((bytes.len() as u64).to_le_bytes());
    out.extend(miniz_oxide::deflate::compress_to_vec_zlib(bytes, 6));
    out.extend(crc32c(0, &out).to_le_bytes());
    Ok(out)
}

/// Expands exactly one VPKZ stream and validates the enclosed VPAK.
///
/// Bound the encoded file separately before reading. `limit` bounds the
/// expanded archive including its manifest. Open the returned buffer with
/// [`Package::open`] to borrow entries.
///
/// # Errors
/// Rejects corruption, unsupported versions, trailing data, invalid archives
/// and declared sizes above `limit` or inconsistent with the stream.
pub fn expand_package(bytes: &[u8], limit: usize) -> Result<Vec<u8>, PackageError> {
    use miniz_oxide::inflate::{
        TINFLStatus,
        core::{DecompressorOxide, decompress, inflate_flags},
    };
    let (mut input, checksum) = bytes.split_last_chunk::<4>().ok_or(PackageError::Invalid)?;
    if crc32c(0, input) != u32::from_le_bytes(*checksum) {
        return Err(PackageError::Integrity);
    }
    if take(&mut input, 4)? != b"VPKZ" {
        return Err(PackageError::Invalid);
    }
    let version = word(&mut input)?;
    if version != COMPRESSION_VERSION {
        return Err(PackageError::Version(version));
    }
    let (size, stream) = input
        .split_first_chunk::<8>()
        .ok_or(PackageError::Invalid)?;
    let size = usize::try_from(u64::from_le_bytes(*size)).map_err(|_| PackageError::Limit)?;
    if size > limit {
        return Err(PackageError::Limit);
    }
    let mut out = Vec::new();
    out.try_reserve_exact(size)
        .map_err(|_| PackageError::Limit)?;
    out.resize(size, 0);
    let flags = inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
        | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
    let result = decompress(&mut DecompressorOxide::new(), stream, &mut out, 0, flags);
    if result != (TINFLStatus::Done, stream.len(), size) {
        return Err(PackageError::Invalid);
    }
    Package::open(&out, limit)?;
    Ok(out)
}

/// One input with explicit direct dependencies, in any declaration order.
#[derive(Clone, Copy, Debug)]
pub struct Source<'a> {
    /// Case-sensitive logical path with `/` separators.
    pub name: &'a str,
    /// Names of other sources needed to decode this one.
    pub dependencies: &'a [&'a str],
    /// Unmodified source data.
    pub bytes: &'a [u8],
}

/// A checked manifest record borrowing its payload from the archive.
#[derive(Debug)]
pub struct Entry<'a> {
    /// Unique logical path.
    pub name: &'a str,
    /// Direct inputs in lexical order.
    pub dependencies: Vec<&'a str>,
    /// Raw content for an application importer.
    pub bytes: &'a [u8],
}

/// Packaging or runtime validation failure.
#[derive(Debug, PartialEq, Eq)]
pub enum PackageError {
    /// Invalid path, framing, dependency order or unreachable record.
    Invalid,
    /// Unsupported manifest version.
    Version(u16),
    /// Checksum mismatch.
    Integrity,
    /// Exceeded the caller's archive budget or a format field width.
    Limit,
    /// Multiple definitions or repeated dependency.
    Duplicate(String),
    /// No source for a reachable name.
    Missing(String),
    /// A dependency leads back to an active ancestor.
    Cycle(String),
}
impl std::fmt::Display for PackageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "asset package: {self:?}")
    }
}
impl std::error::Error for PackageError {}

fn validate(name: &str) -> Result<(), PackageError> {
    if name.contains(['\\', ':'])
        || name.chars().any(char::is_control)
        || name.split('/').any(|s| matches!(s, "" | "." | ".."))
    {
        return Err(PackageError::Invalid);
    }
    Ok(())
}

fn short(n: usize) -> Result<u16, PackageError> {
    u16::try_from(n).map_err(|_| PackageError::Limit)
}

/// Encodes one root and its transitive dependencies in canonical dependency-first order.
///
/// # Errors
/// Rejects invalid or duplicate source names, missing inputs, cycles, repeated
/// dependencies and values exceeding the version-one format limits.
pub fn pack(root: &str, sources: &[Source<'_>]) -> Result<Vec<u8>, PackageError> {
    let mut index = BTreeMap::new();
    for source in sources {
        validate(source.name)?;
        if index.insert(source.name, source).is_some() {
            return Err(PackageError::Duplicate(source.name.into()));
        }
    }
    let mut out = b"VPAK".to_vec();
    out.extend(VERSION.to_le_bytes());
    out.extend([0; 2]);
    let mut active = BTreeSet::new();
    let mut done = BTreeMap::<&str, u16>::new();
    let mut stack = vec![(root, None::<Vec<&str>>)];
    while let Some((name, finish)) = stack.pop() {
        if done.contains_key(name) {
            continue;
        }
        let source = index
            .get(name)
            .ok_or_else(|| PackageError::Missing(name.into()))?;
        let Some(deps) = finish else {
            if !active.insert(name) {
                return Err(PackageError::Cycle(name.into()));
            }
            short(source.dependencies.len())?;
            let mut deps = source.dependencies.to_vec();
            deps.sort_unstable();
            if let Some(pair) = deps.windows(2).find(|p| p[0] == p[1]) {
                return Err(PackageError::Duplicate(pair[0].into()));
            }
            let parent = stack.len();
            stack.push((name, None));
            stack.extend(deps.iter().rev().map(|&dep| (dep, None)));
            stack[parent].1 = Some(deps);
            continue;
        };
        active.remove(name);
        done.insert(name, short(done.len())?);
        out.extend(short(name.len())?.to_le_bytes());
        out.extend(name.as_bytes());
        out.extend(short(deps.len())?.to_le_bytes());
        for dep in deps {
            out.extend(done[dep].to_le_bytes());
        }
        out.extend(
            u32::try_from(source.bytes.len())
                .map_err(|_| PackageError::Limit)?
                .to_le_bytes(),
        );
        out.extend(source.bytes);
    }
    out[6..8].copy_from_slice(&short(done.len())?.to_le_bytes());
    out.extend(crc32c(0, &out).to_le_bytes());
    Ok(out)
}

/// A validated archive with dependency-first iteration and indexed lookup.
#[derive(Debug)]
pub struct Package<'a> {
    entries: Vec<Entry<'a>>,
    index: BTreeMap<&'a str, usize>,
}

fn take<'a>(input: &mut &'a [u8], n: usize) -> Result<&'a [u8], PackageError> {
    input.split_off(..n).ok_or(PackageError::Invalid)
}
fn word(input: &mut &[u8]) -> Result<u16, PackageError> {
    Ok(u16::from_le_bytes(
        take(input, 2)?
            .try_into()
            .map_err(|_| PackageError::Invalid)?,
    ))
}

impl<'a> Package<'a> {
    /// Checks the entire archive before returning any payload.
    ///
    /// `limit` includes metadata and checksum. CRC-32C detects accidental
    /// damage. Authenticate archives separately when provenance matters.
    ///
    /// # Errors
    /// Rejects oversized, corrupt, unsupported or malformed archives, including
    /// forward references and records outside the final root's closure.
    pub fn open(bytes: &'a [u8], limit: usize) -> Result<Self, PackageError> {
        if bytes.len() > limit {
            return Err(PackageError::Limit);
        }
        let (mut input, checksum) = bytes.split_last_chunk::<4>().ok_or(PackageError::Invalid)?;
        if crc32c(0, input) != u32::from_le_bytes(*checksum) {
            return Err(PackageError::Integrity);
        }
        if take(&mut input, 4)? != b"VPAK" {
            return Err(PackageError::Invalid);
        }
        let version = word(&mut input)?;
        if version != VERSION {
            return Err(PackageError::Version(version));
        }
        let count = usize::from(word(&mut input)?);
        let mut entries = Vec::<Entry>::new();
        let mut index = BTreeMap::new();
        let mut referenced = Vec::new();
        for i in 0..count {
            let len = usize::from(word(&mut input)?);
            let name =
                std::str::from_utf8(take(&mut input, len)?).map_err(|_| PackageError::Invalid)?;
            validate(name)?;
            if index.insert(name, i).is_some() {
                return Err(PackageError::Duplicate(name.into()));
            }
            let mut dependencies = Vec::new();
            for _ in 0..word(&mut input)? {
                let j = usize::from(word(&mut input)?);
                let dep = entries.get(j).ok_or(PackageError::Invalid)?.name;
                if dependencies.last().is_some_and(|&prev| prev >= dep) {
                    return Err(PackageError::Invalid);
                }
                dependencies.push(dep);
                referenced[j] = true;
            }
            let size = u32::from_le_bytes(
                take(&mut input, 4)?
                    .try_into()
                    .map_err(|_| PackageError::Invalid)?,
            );
            let bytes = take(
                &mut input,
                usize::try_from(size).map_err(|_| PackageError::Limit)?,
            )?;
            entries.push(Entry {
                name,
                dependencies,
                bytes,
            });
            referenced.push(false);
        }
        if !input.is_empty() || referenced.pop() != Some(false) || referenced.contains(&false) {
            return Err(PackageError::Invalid);
        }
        Ok(Self { entries, index })
    }
    /// Manifest format accepted by this loader.
    pub fn version(&self) -> u16 {
        VERSION
    }
    /// Each dependency precedes its consumers. The last entry is the root.
    pub fn entries(&self) -> &[Entry<'a>] {
        &self.entries
    }
    /// Looks up a logical name without touching the filesystem.
    pub fn get(&self, name: &str) -> Option<&Entry<'a>> {
        self.index.get(name).map(|&i| &self.entries[i])
    }
}
