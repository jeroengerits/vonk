use std::collections::{HashMap, hash_map::Entry};
use std::hash::Hash;

/// Yields the second occurrence of each repeated key and skips subsequent occurrences.
pub(super) fn seconds<T, K: Eq + Hash>(
    items: impl Iterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> impl Iterator<Item = T> {
    let mut emitted = HashMap::new();
    items.filter(move |item| match emitted.entry(key(item)) {
        Entry::Vacant(entry) => {
            entry.insert(false);
            false
        }
        Entry::Occupied(mut entry) => !entry.insert(true),
    })
}
