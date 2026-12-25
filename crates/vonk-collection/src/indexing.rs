use std::collections::{HashMap, hash_map::Entry};
use std::hash::Hash;

/// Indexes by key, retaining the last item when keys repeat.
pub(super) fn key_by<T, K: Eq + Hash>(
    items: impl Iterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> HashMap<K, T> {
    let mut index = HashMap::new();
    for item in items {
        index.insert(key(&item), item);
    }
    index
}

/// Indexes items only when every key is unique.
///
/// # Errors
///
/// Returns the first duplicate key encountered.
pub(super) fn checked<T, K: Eq + Hash>(
    items: impl Iterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> Result<HashMap<K, T>, K> {
    let mut index = HashMap::new();
    for item in items {
        match index.entry(key(&item)) {
            Entry::Occupied(entry) => return Err(entry.remove_entry().0),
            Entry::Vacant(entry) => {
                entry.insert(item);
            }
        }
    }
    Ok(index)
}
