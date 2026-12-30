//! Small persistent records in application-owned directories.
//!
//! Use `update` when a write depends on the previous value. Read that value
//! inside the callback so another writer cannot change it between the read and
//! the decision.
//!
//! ```
//! # let dir = tempfile::tempdir()?;
//! let path = dir.path().join("slot");
//! vonk_storage::update(&path, || Ok(Some(vec![1, 2])))?;
//! assert_eq!(vonk_storage::read(&path, 2)?, Some(vec![1,2]));
//! # Ok::<(),std::io::Error>(())
//! ```
#![forbid(unsafe_code)]
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

/// Creates the configured directory or a home-relative fallback.
///
/// # Errors
/// Returns an error when no home exists or directory creation fails.
pub fn directory(variable: &str, fallback: &str) -> io::Result<PathBuf> {
    let path = env::var_os(variable)
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .or_else(|| env::var_os("USERPROFILE"))
                .map(|p| PathBuf::from(p).join(fallback))
        })
        .ok_or_else(|| io::Error::other(format!("set {variable} to a writable directory")))?;
    fs::create_dir_all(&path)?;
    Ok(path)
}

/// Reads at most `limit` bytes, returning `None` for a missing file.
///
/// # Errors
/// Returns invalid data for an oversized file and propagates other I/O failures.
pub fn read(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "record exceeds limit",
        ));
    }
    Ok(Some(bytes))
}

/// Runs a read-modify-write decision under a nonblocking sibling `.lock`.
///
/// Read the previous record inside `decide`. Return `None` to leave it untouched.
/// Reserve `.lock` and `.tmp.0` through `.tmp.127` suffixes for storage.
///
/// # Errors
/// Propagates lock, decision, staging, rename and sync failures. A directory
/// sync failure occurs after the replacement has become visible.
pub fn update(path: &Path, decide: impl FnOnce() -> io::Result<Option<Vec<u8>>>) -> io::Result<()> {
    let mut lock_path = path.as_os_str().to_owned();
    lock_path.push(".lock");
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)?;
    lock.try_lock()?;
    let Some(bytes) = decide()? else {
        return Ok(());
    };
    replace_checked(
        path,
        |_| Ok(()),
        |file| file.write_all(&bytes),
        |error| error,
    )
}

use std::{
    fs::OpenOptions,
    sync::atomic::{AtomicU64, Ordering},
};
/// A private staging file removed when dropped.
pub struct Temporary {
    /// Handle for streaming and rewinding the staged data.
    pub file: File,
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
    fn create(dir: &Path, destination: Option<&Path>) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        for i in 0..128 {
            let path = if let Some(dest) = destination {
                let mut name = dest.as_os_str().to_owned();
                name.push(format!(".tmp.{i}"));
                PathBuf::from(name)
            } else {
                let n = NEXT.fetch_add(1, Ordering::Relaxed);
                dir.join(format!(".vonk-{}-{n}.tmp", std::process::id()))
            };
            match options.open(&path) {
                Ok(file) => {
                    return Ok(Self {
                        file,
                        cleanup: Cleanup(Some(path)),
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }

    /// Creates a temporary scratch file, unlinked immediately on Unix.
    ///
    /// # Errors
    /// Returns creation or unlink errors.
    pub fn spool() -> io::Result<Self> {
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

/// Compares paths conservatively on case-insensitive filesystems.
pub fn same_name(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

/// Reports whether two metadata records could refer to the same file.
pub fn same_file(a: &fs::Metadata, b: &fs::Metadata) -> bool {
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

/// Stages a streamed replacement without locking. Validates before opening
/// staging and again immediately before rename. `unconfirmed` maps failures
/// after the new file has become visible.
///
/// # Errors
/// Returns validation, write, rename or synchronization errors.
pub fn replace_checked<E: From<io::Error>>(
    path: &Path,
    validate: impl Fn(&Path) -> Result<(), E>,
    write: impl FnOnce(&mut File) -> Result<(), E>,
    unconfirmed: impl FnOnce(io::Error) -> E,
) -> Result<(), E> {
    replace_with(
        path,
        validate,
        write,
        unconfirmed,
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

fn replace_with<E: From<io::Error>>(
    path: &Path,
    validate: impl Fn(&Path) -> Result<(), E>,
    write: impl FnOnce(&mut File) -> Result<(), E>,
    unconfirmed: impl FnOnce(io::Error) -> E,
    sync: impl FnOnce(&File) -> io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
    sync_dir: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), E> {
    let dest = path;
    validate(dest)?;
    let dir = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = Temporary::create(dir, Some(dest))?;
    write(&mut temp.file)?;
    temp.file.flush()?;
    sync(&temp.file)?;
    drop(temp.file);
    validate(dest)?;
    let from = temp
        .cleanup
        .0
        .as_deref()
        .ok_or_else(|| io::Error::other("missing staging path"))?;
    rename(from, dest)?;
    temp.cleanup.0 = None;
    sync_dir(dir).map_err(unconfirmed)
}

#[cfg(test)]
mod tests {
    use super::*;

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
                |_| Ok(()),
                |file| {
                    file.write_all(b"new")?;
                    inject(0)?;
                    Ok(())
                },
                |_| io::Error::other("unconfirmed"),
                |_| inject(1),
                |src, target| {
                    inject(2)?;
                    fs::rename(src, target)
                },
                |_| inject(3),
            );
            if failure == 3 {
                assert_eq!(result.unwrap_err().to_string(), "unconfirmed");
                assert_eq!(fs::read(&dest).unwrap(), b"new");
            } else {
                assert_eq!(result.unwrap_err().to_string(), "injected");
                assert_eq!(fs::read(&dest).unwrap(), b"old");
            }
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        }
    }
}
