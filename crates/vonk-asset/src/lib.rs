//! Named byte resources with a shared payload budget.
//!
//! Use `Assets::insert` when the bytes are already in memory. Use `Assets::load`
//! for a reader so the remaining payload budget also limits the read.
//!
//! ```
//! use vonk_asset::Assets;
//!
//! let mut assets = Assets::new(4);
//! assets.insert("palette", &[1, 2, 3])?;
//! assets.load("mask", &[255][..])?;
//! assert_eq!(assets.get("mask"), Some(&[255][..]));
//! # Ok::<(), vonk_asset::AssetError>(())
//! ```

#![forbid(unsafe_code)]

use std::{collections::HashMap, error::Error, fmt, io};

mod catalog;
mod package;
pub use catalog::{Catalog, Dependencies, FileWatch, Handle, LoadError, read_async};
pub use package::{Entry, Package, PackageError, Source, compress_package, expand_package, pack};

/// A resource could not be installed. Existing entries and the budget are unchanged.
#[derive(Debug)]
pub enum AssetError {
    /// Another resource already uses the exact name.
    Duplicate,
    /// The payload exceeds the remaining byte budget.
    LimitExceeded,
    /// The reader failed before reaching the end of the resource.
    Read(io::Error),
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate => f.write_str("asset name already in use"),
            Self::LimitExceeded => f.write_str("asset exceeds remaining byte budget"),
            Self::Read(err) => write!(f, "could not read asset: {err}"),
        }
    }
}

impl Error for AssetError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read(err) => Some(err),
            Self::Duplicate | Self::LimitExceeded => None,
        }
    }
}

/// Owned byte resources indexed by case-sensitive names.
#[derive(Debug)]
pub struct Assets {
    entries: HashMap<String, Box<[u8]>>,
    remaining: usize,
}

impl Assets {
    /// Limits the sum of payload sizes to `limit` bytes, excluding names and map storage.
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self {
            entries: HashMap::new(),
            remaining: limit,
        }
    }

    /// Copies a complete resource into the store.
    ///
    /// # Errors
    ///
    /// Returns [`AssetError::Duplicate`] for a used name or [`AssetError::LimitExceeded`]
    /// if the bytes do not fit.
    pub fn insert(&mut self, name: &str, bytes: &[u8]) -> Result<(), AssetError> {
        self.check_name(name)?;
        if bytes.len() > self.remaining {
            return Err(AssetError::LimitExceeded);
        }
        self.install(name, bytes.into());
        Ok(())
    }

    /// Reads through EOF or the first excess byte, committing only a complete resource.
    ///
    /// # Errors
    ///
    /// Returns [`AssetError::Duplicate`] before reading a used name,
    /// [`AssetError::LimitExceeded`] on excess input, or [`AssetError::Read`]
    /// for any reader failure, including interruption.
    pub fn load(&mut self, name: &str, mut reader: impl io::Read) -> Result<(), AssetError> {
        self.check_name(name)?;
        let bytes = Self::read_bounded(&mut reader, self.remaining)?;
        self.install(name, bytes.into_boxed_slice());
        Ok(())
    }

    fn read_bounded(mut reader: impl io::Read, limit: usize) -> Result<Vec<u8>, AssetError> {
        let mut bytes = Vec::new();
        let mut chunk = [0; 8192];
        loop {
            let available = limit - bytes.len();
            let size = chunk.len().min(available.saturating_add(1));
            let buffer = &mut chunk[..size];
            let n = reader.read(buffer).map_err(AssetError::Read)?;
            if n == 0 {
                break;
            }
            let data = buffer.get(..n).ok_or_else(|| {
                AssetError::Read(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "reader reported more bytes than requested",
                ))
            })?;
            if n > available {
                return Err(AssetError::LimitExceeded);
            }
            bytes.extend_from_slice(data);
        }
        Ok(bytes)
    }

    /// Borrows an installed payload, returning `None` for an unknown name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.entries.get(name).map(Box::as_ref)
    }

    fn check_name(&self, name: &str) -> Result<(), AssetError> {
        if self.entries.contains_key(name) {
            return Err(AssetError::Duplicate);
        }
        Ok(())
    }

    fn install(&mut self, name: &str, bytes: Box<[u8]>) {
        self.remaining -= bytes.len();
        self.entries.insert(name.to_owned(), bytes);
    }
}
