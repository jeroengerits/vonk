//! Punctuation and case changes distinguish label boundaries from whitespace
//! boundaries. Repeated separators must leave no empty words in the result.

use vonk_string::{collapse_whitespace, to_kebab_case, to_snake_case};

#[test]
fn whitespace_and_identifier_boundaries_differ_on_the_same_label() {
    let label = "\tÉté--TopBar \u{2003}\n猫２ / 12!  ";
    assert_eq!(collapse_whitespace(label), "Été--TopBar 猫２ / 12!");
    assert_eq!(to_snake_case(label), "été_topbar_猫２_12");
    assert_eq!(to_kebab_case(label), "été-topbar-猫２-12");
}

/// Checks that whitespace normalization leaves non-whitespace content intact.
#[test]
fn whitespace_cleanup_preserves_case_and_punctuation() {
    assert_eq!(collapse_whitespace("\tA-B\n\u{2003}猫!  "), "A-B 猫!");
    assert_eq!(collapse_whitespace("\r\n "), "");
}

/// Combines consecutive delimiters to check that empty label components are omitted.
#[test]
fn labels_use_one_separator_between_alphanumeric_runs() {
    assert_eq!(to_snake_case("...Été / Page--2!"), "été_page_2");
    assert_eq!(to_kebab_case("_ID_100  火"), "id-100-火");
    assert_eq!(to_snake_case("TopBar"), "topbar");
    assert_eq!(to_kebab_case("---"), "");
}
