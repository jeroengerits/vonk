//! Punctuation and case changes distinguish label boundaries from whitespace
//! boundaries. Repeated separators must leave no empty words in the result.

use vonk_string::{collapse_whitespace, to_kebab_case, to_snake_case};

/// Checks that whitespace normalization leaves non-whitespace content intact.
#[test]
fn whitespace_cleanup_preserves_case_and_punctuation() {
    assert_eq!(collapse_whitespace("\tA-B\n\u{2003}猫!  "), "A-B 猫!");
    assert_eq!(collapse_whitespace("\r\n "), "");
}

/// Combines consecutive delimiters to check that empty label components are omitted.
#[test]
fn labels_use_one_separator_between_alphanumeric_runs() {
    assert_eq!(to_snake_case("...Épée / Level--2!"), "épée_level_2");
    assert_eq!(to_kebab_case("_HP_100  火"), "hp-100-火");
    assert_eq!(to_snake_case("IceBow"), "icebow");
    assert_eq!(to_kebab_case("---"), "");
}
