//! Character offsets count Unicode scalar values from zero. Locating a
//! boundary requires scanning the preceding UTF-8 text. An empty slice at
//! the end of the input is valid.

use std::ops::Range;

/// Borrows a half-open range of Unicode scalar values.
///
/// Returns `None` for reversed ranges or either endpoint beyond the character count.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::slice_chars("A猫B", 1..2), Some("猫"));
/// ```
#[must_use]
pub fn slice_chars(text: &str, range: Range<usize>) -> Option<&str> {
    let count = range.end.checked_sub(range.start)?;
    let mut chars = text.char_indices();
    if range.start > 0 {
        chars.nth(range.start - 1)?;
    }
    let start = chars.offset();
    if count > 0 {
        chars.nth(count - 1)?;
    }
    Some(&text[start..chars.offset()])
}

/// Borrows up to `limit` Unicode scalar values from the start of the text.
///
/// A zero limit gives the empty prefix. A limit at or beyond the character
/// count returns the whole input. Use [`slice_chars`] for strict bounds.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::truncate_chars("猫猫猫", 2), "猫猫");
/// ```
#[must_use]
pub fn truncate_chars(text: &str, limit: usize) -> &str {
    match text.char_indices().nth(limit) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

/// Reverses Unicode scalar values, including individual combining marks.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::reverse_chars("A猫"), "猫A");
/// ```
#[must_use]
pub fn reverse_chars(text: &str) -> String {
    text.chars().rev().collect()
}
