use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// Returns the lower middle item in sorted order, or `None` for empty input.
pub(super) fn median<T: Ord>(items: impl Iterator<Item = T>) -> Option<T> {
    let mut values: Vec<_> = items.collect();
    let mid = values.len().checked_sub(1)? / 2;
    values.select_nth_unstable(mid);
    Some(values.swap_remove(mid))
}

/// Returns all most frequent values in order of first appearance.
pub(super) fn modes<T: Eq + Hash>(items: impl Iterator<Item = T>) -> Vec<T> {
    let mut counts = HashMap::new();
    let mut max = 0;
    for item in items {
        let position = counts.len();
        let (_, count) = counts.entry(item).or_insert((position, 0usize));
        *count = count.saturating_add(1);
        max = max.max(*count);
    }
    let distinct = counts.len();
    let mut winners = counts
        .into_iter()
        .filter(|(_, (_, count))| *count == max)
        .peekable();
    let Some((first, (position, _))) = winners.next() else {
        return Vec::new();
    };
    if winners.peek().is_none() {
        return vec![first];
    }
    let mut ordered = Vec::from_fn(distinct, |_| None);
    ordered[position] = Some(first);
    for (item, (position, _)) in winners {
        ordered[position] = Some(item);
    }
    ordered.into_iter().flatten().collect()
}

/// Returns both extremes, repeating the value for singleton input.
pub(super) fn extrema<T: Ord + Clone>(mut items: impl Iterator<Item = T>) -> Option<(T, T)> {
    let mut min = items.next()?;
    let Some(mut max) = items.next() else {
        return Some((min.clone(), min));
    };
    if min > max {
        std::mem::swap(&mut min, &mut max);
    }
    for item in items {
        if item < min {
            min = item;
        } else if item > max {
            max = item;
        }
    }
    Some((min, max))
}

/// Keeps at most `limit` items with the smallest keys, breaking ties by input order.
pub(super) fn rank<T, K: Ord>(
    items: impl Iterator<Item = T>,
    limit: usize,
    mut key: impl FnMut(&T) -> K,
) -> Vec<T> {
    if limit == 0 {
        return Vec::new();
    }
    let mut best = BTreeMap::new();
    for (position, item) in items.enumerate() {
        let rank = (key(&item), position);
        if best.len() == limit {
            if best
                .last_key_value()
                .is_some_and(|(worst, _)| &rank >= worst)
            {
                continue;
            }
            best.pop_last();
        }
        best.insert(rank, item);
    }
    best.into_values().collect()
}
