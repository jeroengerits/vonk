//! Asset names can contain several numbers, as in `set2/icon_004`.
//! Natural ordering compares every digit run, while suffix extraction
//! borrows just the final digits so a caller can reuse their padding.

use std::cmp::Ordering;

/// Splits off trailing ASCII digits, preserving zero padding and borrowing both parts.
///
/// The second slice is empty when the input ends in a non-digit.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::split_numeric_suffix("walk_004"), ("walk_", "004"));
/// ```
#[must_use]
pub fn split_numeric_suffix(name: &str) -> (&str, &str) {
    let prefix = name.trim_end_matches(|c: char| c.is_ascii_digit());
    name.split_at(prefix.len())
}

/// Compares names case-sensitively with ASCII digit runs ordered by numeric value.
///
/// Equal numbers sort by shorter run first, then comparison continues with
/// the remaining text. Numbers can exceed machine integer limits.
///
/// # Examples
/// ```
/// let mut frames = ["run10", "run02", "run2"];
/// frames.sort_by(|a, b| vonk_string::natural_cmp(a, b));
/// assert_eq!(frames, ["run2", "run02", "run10"]);
/// ```
#[must_use]
pub fn natural_cmp(mut left: &str, mut right: &str) -> Ordering {
    while let (Some(a), Some(b)) = (left.chars().next(), right.chars().next()) {
        if a.is_ascii_digit() && b.is_ascii_digit() {
            let (x, rest_left) = leading_digits(left);
            let (y, rest_right) = leading_digits(right);
            let m = x.trim_start_matches('0');
            let n = y.trim_start_matches('0');
            let order = m
                .len()
                .cmp(&n.len())
                .then_with(|| m.cmp(n))
                .then_with(|| x.len().cmp(&y.len()));
            if order != Ordering::Equal {
                return order;
            }
            left = rest_left;
            right = rest_right;
        } else if a == b {
            left = &left[a.len_utf8()..];
            right = &right[b.len_utf8()..];
        } else {
            return a.cmp(&b);
        }
    }
    left.len().cmp(&right.len())
}

/// Splits off the maximal ASCII digit prefix without consuming the next character.
fn leading_digits(text: &str) -> (&str, &str) {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    text.split_at(text.len() - rest.len())
}

/// Matches an entire asset key against a case-sensitive wildcard pattern.
///
/// `?` matches one Unicode scalar value and `*` matches zero or more,
/// including path separators. All other characters are literal.
///
/// # Examples
/// ```
/// assert!(vonk_string::matches_wildcard("icons/tab01.png", "icons/tab??.png"));
/// ```
#[must_use]
pub fn matches_wildcard(mut key: &str, mut pattern: &str) -> bool {
    let mut retry = None;
    while let Some(c) = key.chars().next() {
        match pattern.chars().next() {
            Some('*') => {
                pattern = &pattern[1..];
                retry = Some((key, pattern));
            }
            Some(p) if p == '?' || p == c => {
                key = &key[c.len_utf8()..];
                pattern = &pattern[p.len_utf8()..];
            }
            _ if let Some((candidate, suffix)) = retry => {
                // Grow only the most recent star: it can absorb any earlier match.
                let mut chars = candidate.chars();
                chars.next();
                key = chars.as_str();
                pattern = suffix;
                retry = Some((key, pattern));
            }
            _ => return false,
        }
    }
    pattern.chars().all(|c| c == '*')
}
