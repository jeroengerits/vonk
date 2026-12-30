//! Multibyte labels check how much space the ellipsis consumes. A label
//! containing `{n}` catches accidental expansion of inserted text.

use vonk_string::{ellipsize, format_named};

/// Checks how a truncated label budgets space for the ellipsis.
#[test]
fn ellipsis_uses_one_character_of_the_budget_only_when_needed() {
    let text = "aé中e\u{301}🚀Z";
    assert_eq!(ellipsize(text, 5), "aé中e…");
    assert_eq!(ellipsize(text, 6), "aé中e\u{301}…");
    assert_eq!(ellipsize(text, 7), text);
    assert_eq!(ellipsize("猫🚀xyz", 3), "猫🚀…");
    assert_eq!(ellipsize("猫🚀", 2), "猫🚀");
    assert_eq!(ellipsize("猫🚀", 1), "…");
    assert_eq!(ellipsize("猫", 0), "");
    assert_eq!(ellipsize("", 0), "");
    assert_eq!(ellipsize("OK", usize::MAX), "OK");
}

/// Combines adjacent fields with malformed input so literal text cannot be lost.
#[test]
fn adjacent_unicode_fields_keep_unknown_and_unclosed_text() {
    let values = [("城", "🏰"), ("", "empty")];
    assert_eq!(
        format_named("{{{城}}}{}{猫}{城}{未", &values),
        "{🏰}empty{猫}🏰{未"
    );
}

/// Checks duplicate bindings and prevents substituted text from being expanded again.
#[test]
fn label_values_are_literal_and_the_first_binding_wins() {
    let values = [("name", "猫{n}"), ("n", "42"), ("n", "0")];
    assert_eq!(
        format_named("{name}: {n}/{max} ({n})", &values),
        "猫{n}: 42/{max} (42)"
    );
}

/// Exercises literal brace handling in user-supplied label templates.
#[test]
fn escaped_braces_and_incomplete_fields_are_safe_for_user_text() {
    assert_eq!(format_named("{{n}} {{{n}}}", &[("n", "7")]), "{n} {7}");
    assert_eq!(format_named("} {} {open", &[]), "} {} {open");
    assert_eq!(format_named("", &[]), "");
}
