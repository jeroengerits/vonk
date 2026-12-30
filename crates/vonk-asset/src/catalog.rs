//! Typed resources with dependency tracking and transactional hot reload.
use super::{AssetError, Assets};
use std::{
    any::Any,
    collections::{BTreeMap, HashMap, HashSet},
    fmt, fs, io,
    marker::PhantomData,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

fn read_file(path: &Path, limit: usize) -> Result<Vec<u8>, AssetError> {
    let metadata = fs::symlink_metadata(path).map_err(AssetError::Read)?;
    if !metadata.is_file() {
        return Err(AssetError::Read(io::ErrorKind::InvalidInput.into()));
    }
    if metadata.len() > limit as u64 {
        return Err(AssetError::LimitExceeded);
    }
    Assets::read_bounded(fs::File::open(path).map_err(AssetError::Read)?, limit)
}

#[derive(PartialEq)]
enum Observation {
    Bytes(Vec<u8>),
    Failed(io::ErrorKind),
    Oversized,
}

/// Debounces content changes across a set of regular files.
///
/// Each poll reads up to the configured limit per file and retains the latest
/// contents. Missing, unreadable and oversized files have distinct states.
/// Keep polling after a failed reload to detect recovery.
pub struct FileWatch {
    quiet: Duration,
    limit: usize,
    observed: Option<BTreeMap<PathBuf, Observation>>,
    since: Option<Duration>,
}

impl FileWatch {
    /// Sets the quiet interval and maximum bytes per file.
    pub fn new(quiet: Duration, limit: usize) -> Self {
        Self {
            quiet,
            limit,
            observed: None,
            since: None,
        }
    }

    /// Returns true once per settled change, including path additions and removals.
    ///
    /// Supply monotonic elapsed time. The first call establishes a baseline.
    /// Order and duplicate paths have no effect.
    pub fn poll<'a>(&mut self, now: Duration, paths: impl IntoIterator<Item = &'a Path>) -> bool {
        let mut current = BTreeMap::new();
        for path in paths {
            current
                .entry(path.to_owned())
                .or_insert_with(|| match read_file(path, self.limit) {
                    Ok(bytes) => Observation::Bytes(bytes),
                    Err(AssetError::Read(e)) => Observation::Failed(e.kind()),
                    Err(_) => Observation::Oversized,
                });
        }
        if self.observed.as_ref().is_some_and(|old| old != &current) {
            self.since = Some(now);
        }
        self.observed = Some(current);
        if self
            .since
            .is_some_and(|start| now.saturating_sub(start) >= self.quiet)
        {
            self.since = None;
            return true;
        }
        false
    }
}

/// A persistent case-sensitive name paired with the expected decoded type.
#[derive(Debug)]
pub struct Handle<T>(String, PhantomData<fn() -> T>);

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        Self::new(&self.0)
    }
}

impl<T> Handle<T> {
    /// Creates a reference that can resolve across catalog reloads.
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into(), PhantomData)
    }

    /// Returns the key to store in scenes and asset manifests.
    pub fn name(&self) -> &str {
        &self.0
    }
}

/// An installation or reload failed before publication.
#[derive(Debug, PartialEq, Eq)]
pub enum LoadError {
    /// The source bytes would exceed the shared budget.
    Budget,
    /// A resource already occupies this name.
    Duplicate(String),
    /// A handle is missing, has a different type, or points forward in load order.
    Unavailable(String),
    /// The importer rejected its source or dependencies.
    Invalid(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Budget => f.write_str("asset source budget exceeded"),
            Self::Duplicate(name) => write!(f, "duplicate asset: {name}"),
            Self::Unavailable(name) => write!(f, "unavailable asset: {name}"),
            Self::Invalid(reason) => write!(f, "invalid asset: {reason}"),
        }
    }
}
impl std::error::Error for LoadError {}

struct Decoded {
    value: Box<dyn Any>,
    inputs: HashSet<usize>,
}

type Importer = dyn Fn(&[u8], &mut Dependencies<'_>) -> Result<Box<dyn Any>, LoadError>;

struct Entry {
    source: Vec<u8>,
    import: Box<Importer>,
    decoded: Decoded,
}

/// Read access to earlier resources, including staged versions during a reload.
pub struct Dependencies<'a> {
    catalog: &'a Catalog,
    staged: &'a HashMap<usize, Decoded>,
    before: usize,
    inputs: HashSet<usize>,
}

impl<'a> Dependencies<'a> {
    /// Records a dependency and borrows its decoded value.
    ///
    /// # Errors
    /// Returns [`LoadError::Unavailable`] for a missing, mistyped, self or forward reference.
    pub fn get<T: 'static>(&mut self, key: &Handle<T>) -> Result<&'a T, LoadError> {
        let unavailable = || LoadError::Unavailable(key.0.clone());
        let index = *self
            .catalog
            .index
            .get(key.name())
            .filter(|&&i| i < self.before)
            .ok_or_else(unavailable)?;
        let decoded = self
            .staged
            .get(&index)
            .unwrap_or(&self.catalog.entries[index].decoded);
        let result = decoded.value.downcast_ref().ok_or_else(unavailable)?;
        self.inputs.insert(index);
        Ok(result)
    }
}

/// Decoded resources in dependency order, retaining the source bytes for reimport.
///
/// ```
/// use vonk_asset::{Catalog, Handle};
/// let mut catalog = Catalog::new(8);
/// let tile = Handle::<usize>::new("tile");
/// catalog.install(&tile, vec![1,2], |data,_| Ok(data.len()))?;
/// catalog.reload(&tile, vec![3])?;
/// assert_eq!(catalog.get(&tile), Some(&1));
/// # Ok::<(), vonk_asset::LoadError>(())
/// ```
pub struct Catalog {
    remaining: usize,
    index: HashMap<String, usize>,
    entries: Vec<Entry>,
}

impl Catalog {
    /// Limits retained source lengths. Decoded values and staging memory are separate.
    pub fn new(limit: usize) -> Self {
        Self {
            remaining: limit,
            index: HashMap::new(),
            entries: Vec::new(),
        }
    }

    /// Resolves the latest committed version, or `None` for absent or mistyped handles.
    pub fn get<T: 'static>(&self, key: &Handle<T>) -> Option<&T> {
        self.entries[*self.index.get(key.name())?]
            .decoded
            .value
            .downcast_ref()
    }

    fn decode(
        &self,
        before: usize,
        staged: &HashMap<usize, Decoded>,
        source: &[u8],
        import: &Importer,
    ) -> Result<Decoded, LoadError> {
        let mut deps = Dependencies {
            catalog: self,
            staged,
            before,
            inputs: HashSet::new(),
        };
        let value = import(source, &mut deps)?;
        Ok(Decoded {
            value,
            inputs: deps.inputs,
        })
    }

    /// Imports a new resource. Install dependencies first and keep importers free of side effects.
    ///
    /// # Errors
    /// Rejects duplicate names, excess source bytes and importer errors without consuming budget.
    pub fn install<T: 'static>(
        &mut self,
        key: &Handle<T>,
        source: Vec<u8>,
        import: impl Fn(&[u8], &mut Dependencies<'_>) -> Result<T, LoadError> + 'static,
    ) -> Result<(), LoadError> {
        if self.index.contains_key(key.name()) {
            return Err(LoadError::Duplicate(key.0.clone()));
        }
        if source.len() > self.remaining {
            return Err(LoadError::Budget);
        }
        let import: Box<Importer> = Box::new(move |bytes, deps| Ok(Box::new(import(bytes, deps)?)));
        let index = self.entries.len();
        let decoded = self.decode(index, &HashMap::new(), &source, &*import)?;
        self.remaining -= source.len();
        self.index.insert(key.0.clone(), index);
        self.entries.push(Entry {
            source,
            import,
            decoded,
        });
        Ok(())
    }

    /// Reimports a changed resource and its dependents once each, returning their total count.
    ///
    /// Identical bytes skip all work. Publish between frames so readers see consistent versions.
    ///
    /// # Errors
    /// Missing or mistyped handles, budget overruns and importer errors preserve all previous entries.
    pub fn reload<T: 'static>(
        &mut self,
        key: &Handle<T>,
        source: Vec<u8>,
    ) -> Result<usize, LoadError> {
        self.get(key)
            .ok_or_else(|| LoadError::Unavailable(key.0.clone()))?;
        let root = self.index[key.name()];
        let old = &self.entries[root].source;
        if old == &source {
            return Ok(0);
        }
        let remaining = (self.remaining + old.len())
            .checked_sub(source.len())
            .ok_or(LoadError::Budget)?;
        self.publish(HashMap::from([(root, source)]), remaining)
    }

    /// Reloads named sources and their transitive dependents in one transaction.
    ///
    /// Returns the number of rebuilt entries. Each affected importer runs once
    /// in installation order, with access to the staged versions of its inputs.
    ///
    /// # Errors
    /// Rejects missing or duplicate registrations, unreadable or nonregular
    /// files, budget overruns and importer failures. All entries retain their
    /// previous values, source bytes and dependency links on failure.
    pub fn reload_files(&mut self, files: &[(&str, &Path)]) -> Result<usize, LoadError> {
        let mut remaining = self.remaining;
        let mut seen = HashSet::new();
        for &(name, _) in files {
            let &i = self
                .index
                .get(name)
                .ok_or_else(|| LoadError::Unavailable(name.into()))?;
            if !seen.insert(i) {
                return Err(LoadError::Duplicate(name.into()));
            }
            remaining += self.entries[i].source.len();
        }
        let mut sources = HashMap::new();
        for &(name, path) in files {
            let i = self.index[name];
            let bytes = read_file(path, remaining).map_err(|e| match e {
                AssetError::LimitExceeded => LoadError::Budget,
                _ => LoadError::Invalid(format!("{}: {e}", path.display())),
            })?;
            remaining -= bytes.len();
            if self.entries[i].source != bytes {
                sources.insert(i, bytes);
            }
        }
        self.publish(sources, remaining)
    }

    fn publish(
        &mut self,
        sources: HashMap<usize, Vec<u8>>,
        remaining: usize,
    ) -> Result<usize, LoadError> {
        let Some(&first) = sources.keys().min() else {
            return Ok(0);
        };
        let mut staged = HashMap::new();
        for (i, entry) in self.entries.iter().enumerate().skip(first) {
            let bytes = if let Some(source) = sources.get(&i) {
                source
            } else if entry.decoded.inputs.iter().any(|k| staged.contains_key(k)) {
                &entry.source
            } else {
                continue;
            };
            let decoded = self.decode(i, &staged, bytes, &*entry.import)?;
            staged.insert(i, decoded);
        }
        let count = staged.len();
        self.remaining = remaining;
        for (i, source) in sources {
            self.entries[i].source = source;
        }
        for (i, value) in staged {
            self.entries[i].decoded = value;
        }
        Ok(count)
    }
}

/// Starts one bounded background read. Join the worker before importing its result.
///
/// # Errors
/// Returns a thread creation error immediately. The worker reports read or size errors.
pub fn read_async(
    reader: impl io::Read + Send + 'static,
    limit: usize,
) -> io::Result<thread::JoinHandle<Result<Vec<u8>, AssetError>>> {
    thread::Builder::new().spawn(move || Assets::read_bounded(reader, limit))
}
