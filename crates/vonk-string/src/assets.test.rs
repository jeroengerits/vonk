//! Padded frame numbers test how natural ordering breaks ties. Unicode keys
//! check that a wildcard can consume a multibyte character in one step.

use std::cmp::Ordering;
use vonk_string::{matches_wildcard, natural_cmp, split_numeric_suffix};

/// Checks which suffix characters are consumed and how frame-number field width is retained.
#[test]
fn frame_suffix_preserves_padding_and_only_consumes_trailing_ascii_digits() {
    let key = "猫２_run007";
    let (prefix, digits) = split_numeric_suffix(key);
    assert_eq!((prefix, digits), ("猫２_run", "007"));
    assert!(std::ptr::eq(prefix, &key[..10]));
    assert!(std::ptr::eq(digits, &key[10..]));
    assert_eq!(split_numeric_suffix("猫２007"), ("猫２", "007"));
    assert_eq!(split_numeric_suffix("猫2_run007"), ("猫2_run", "007"));
    assert_eq!(split_numeric_suffix("123"), ("", "123"));
    assert_eq!(split_numeric_suffix("run2.png"), ("run2.png", ""));
    assert_eq!(split_numeric_suffix("run２"), ("run２", ""));
    assert_eq!(split_numeric_suffix(""), ("", ""));
}

/// Checks ordering consistency across digit padding and multibyte character boundaries.
#[test]
fn natural_order_is_total_across_padding_and_unicode_boundaries() {
    let names = [
        "", "0", "00", "01", "1", "run2", "run10", "猫2", "猫02", "猫10", "猫２",
    ];
    for a in names {
        for b in names {
            let ab = natural_cmp(a, b);
            assert_eq!(ab, natural_cmp(b, a).reverse());
            assert_eq!(ab.is_eq(), a == b);
            for c in names {
                if ab.is_le() && natural_cmp(b, c).is_le() {
                    assert!(natural_cmp(a, c).is_le(), "{a} <= {b} <= {c}");
                }
            }
        }
    }
}

/// Uses multiple numeric runs to distinguish natural ordering from lexical comparison.
#[test]
fn natural_order_compares_each_digit_run_and_breaks_ties_by_width() {
    assert_eq!(natural_cmp("猫2_run9", "猫2_run12"), Ordering::Less);
    assert_eq!(natural_cmp("猫2_run9", "猫2_run09"), Ordering::Less);
    assert_eq!(natural_cmp("猫3_run9", "猫2_run12"), Ordering::Greater);
    let mut names = ["a10", "a2_11", "a02", "a2_3", "a2", "a00", "a0", "a", ""];
    names.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(
        names,
        ["", "a", "a0", "a00", "a2", "a2_3", "a2_11", "a02", "a10"]
    );
}

/// Exercises numeric runs that cannot be parsed into a fixed-width integer.
#[test]
fn natural_order_handles_large_numbers_and_unicode_prefixes() {
    let large = format!("猫1{}", "0".repeat(80));
    let smaller = format!("猫{}", "9".repeat(80));
    assert_eq!(natural_cmp(&large, &smaller), Ordering::Greater);
    assert_eq!(natural_cmp(&smaller, &large), Ordering::Less);
    assert_eq!(natural_cmp(&large, &large), Ordering::Equal);
    assert_eq!(natural_cmp("A", "a"), Ordering::Less);
}

/// Distinguishes whole-key matching from substring and case-insensitive matching.
#[test]
fn wildcard_matches_the_entire_case_sensitive_asset_key() {
    assert!(matches_wildcard("ui/icon/猫.png", "ui/*/?.png"));
    assert!(!matches_wildcard("ui/icon/猫猫.png", "ui/*/?.png"));
    assert!(!matches_wildcard("ui/icon/猫.PNG", "ui/*/?.png"));
    assert!(!matches_wildcard("ui/icon/猫.png.bak", "ui/*/?.png"));
    assert!(matches_wildcard("ui/icon/猫.png", "*.png"));
    assert!(!matches_wildcard("icon.png.bak", "*.png"));
    assert!(!matches_wildcard("icon.PNG", "*.png"));
    assert!(!matches_wildcard("ab", "?"));
    assert!(!matches_wildcard("icon", "con"));
}

/// Checks backtracking after partial matches and the zero-character wildcard case.
#[test]
fn wildcard_retries_partial_matches_and_allows_empty_stars() {
    assert!(matches_wildcard("猫猫猫a", "**猫猫a"));
    assert!(matches_wildcard("abc", "a*b*c*"));
    assert!(matches_wildcard("", "***"));
    assert!(matches_wildcard("", ""));
    assert!(!matches_wildcard("", "*?"));
    assert!(!matches_wildcard("猫猫猫", "*猫a"));
}
