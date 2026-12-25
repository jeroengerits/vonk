//! Small persistent records in application-owned directories.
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
    for i in 0..128 {
        let mut staging = path.as_os_str().to_owned();
        staging.push(format!(".tmp.{i}"));
        let mut file = match File::create_new(&staging) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = file.write_all(&bytes).and_then(|()| file.sync_all());
        drop(file);
        if let Err(e) = result.and_then(|()| fs::rename(&staging, path)) {
            let _ = fs::remove_file(staging);
            return Err(e);
        }
        #[cfg(unix)]
        File::open(
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )?
        .sync_all()?;
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free staging path",
    ))
}
