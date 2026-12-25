//! A cleaned label supplies both borrowed slices and owned identifiers.
//! Composing the root exports checks that both forms work as text inputs.

use vonk_string::{
    collapse_whitespace, reverse_chars, slice_chars, to_kebab_case, to_snake_case, truncate_chars,
};

/// Combines root-level string helpers as an external caller would.
#[test]
fn root_exports_work_together() {
    let label = collapse_whitespace("  Ice   Bow ");
    assert_eq!(to_snake_case(&label), "ice_bow");
    assert_eq!(to_kebab_case(&label), "ice-bow");
    assert_eq!(slice_chars(&label, 4..7), Some("Bow"));
    assert_eq!(reverse_chars(truncate_chars(&label, 3)), "ecI");
}
