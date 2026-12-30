//! Multibyte characters distinguish scalar offsets from byte indices.
//! Combining marks exercise the boundary between a scalar and a visible glyph.

use vonk_string::{reverse_chars, slice_chars, truncate_chars};

#[test]
fn borrowed_ranges_and_reversal_count_the_accent_separately() {
    let text = "aé中e\u{301}🚀Z";
    let middle = slice_chars(text, 1..5).unwrap();
    assert_eq!(middle, "é中e\u{301}");
    assert!(std::ptr::eq(middle, &text[1..9]));
    let prefix = truncate_chars(text, 4);
    assert_eq!(prefix, "aé中e");
    assert!(std::ptr::eq(prefix, &text[..7]));
    assert_eq!(slice_chars(text, 4..5), Some("\u{301}"));
    assert_eq!(reverse_chars(text), "Z🚀\u{301}e中éa");
}

/// Uses scalar offsets at multibyte boundaries, including the empty end slice.
#[test]
fn slices_use_character_offsets_and_allow_the_end_boundary() {
    assert_eq!(slice_chars("é🚀猫", 1..3), Some("🚀猫"));
    assert_eq!(slice_chars("é🚀猫", 3..3), Some(""));
    assert_eq!(slice_chars("", 0..0), Some(""));
}

/// Checks rejection rather than panicking on reversed or out-of-range slices.
#[test]
fn invalid_ranges_return_none() {
    let start = 2;
    assert_eq!(slice_chars("abc", start..1), None);
    assert_eq!(slice_chars("é", 2..2), None);
    assert_eq!(slice_chars("abc", 1..usize::MAX), None);
}

/// Distinguishes truncation by scalar count from truncation by UTF-8 bytes.
#[test]
fn truncation_stops_at_the_limit_or_end() {
    assert_eq!(truncate_chars("🚀星", 0), "");
    assert_eq!(truncate_chars("🚀星", 1), "🚀");
    assert_eq!(truncate_chars("🚀星", usize::MAX), "🚀星");
}

/// Uses a combining mark to distinguish scalar reversal from grapheme reversal.
#[test]
fn reversal_treats_combining_marks_as_separate_scalars() {
    assert_eq!(reverse_chars("猫e\u{301}"), "\u{301}e猫");
    assert_eq!(reverse_chars(""), "");
}
