use std::collections::HashSet;
use std::hash::Hash;

/// Collects the distinct keys used for membership tests on the other input.
fn keys<T, K: Eq + Hash>(
    items: impl IntoIterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> HashSet<K> {
    let mut result = HashSet::new();
    for item in items {
        result.insert(key(&item));
    }
    result
}

/// Yields the first left item for each key absent from the right input.
pub(super) fn difference<T, K: Eq + Hash>(
    left: impl Iterator<Item = T>,
    right: impl IntoIterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> impl Iterator<Item = T> {
    let mut excluded = keys(right, &mut key);
    left.filter(move |item| excluded.insert(key(item)))
}

/// Yields one left representative of each shared key in left input order.
pub(super) fn intersection<T, K: Eq + Hash>(
    left: impl Iterator<Item = T>,
    right: impl IntoIterator<Item = T>,
    mut key: impl FnMut(&T) -> K,
) -> impl Iterator<Item = T> {
    let mut remaining = keys(right, &mut key);
    left.filter(move |item| remaining.remove(&key(item)))
}

/// Yields distinct items belonging to just one input, with left-only items first.
pub(super) fn exclusive<T: Eq + Hash + Clone>(
    left: impl Iterator<Item = T>,
    right: impl IntoIterator<Item = T>,
) -> impl Iterator<Item = T> {
    let mut right_only = HashSet::new();
    let mut order = Vec::new();
    for item in right {
        if right_only.insert(item.clone()) {
            order.push(item);
        }
    }
    let mut seen = HashSet::new();
    let mut output = Vec::new();
    for item in left {
        if seen.insert(item.clone()) && !right_only.remove(&item) {
            output.push(item);
        }
    }
    output.into_iter().chain(
        order
            .into_iter()
            .filter(move |item| right_only.contains(item)),
    )
}
