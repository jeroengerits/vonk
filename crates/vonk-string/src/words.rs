//! Whitespace cleanup keeps punctuation within words. Both label formats
//! treat punctuation as a separator, so `"New-Game"` and `"New Game"` give
//! the same label. Keep the original text if the distinction matters.

/// Trims Unicode whitespace and replaces each internal run with one ASCII space.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::collapse_whitespace("  New\tGame\n"), "New Game");
/// ```
#[must_use]
pub fn collapse_whitespace(text: &str) -> String {
    let mut result = String::new();
    for word in text.split_whitespace() {
        if !result.is_empty() {
            result.push(' ');
        }
        result.push_str(word);
    }
    result
}

/// Lowercases each alphanumeric run and joins the runs with underscores.
///
/// Only non-alphanumeric characters separate words. Case changes stay within a word.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::to_snake_case("Fire Ball + 2"), "fire_ball_2");
/// ```
#[must_use]
pub fn to_snake_case(text: &str) -> String {
    join_label(text, '_')
}

/// Uses the word boundaries of [`to_snake_case`] with hyphens between words.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::to_kebab_case("Fire_Ball + 2"), "fire-ball-2");
/// ```
#[must_use]
pub fn to_kebab_case(text: &str) -> String {
    join_label(text, '-')
}

/// Joins nonempty alphanumeric runs with one separator between consecutive runs.
fn join_label(text: &str, separator: char) -> String {
    let mut result = String::with_capacity(text.len());
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if !result.is_empty() {
            result.push(separator);
        }
        if word.is_ascii() {
            let start = result.len();
            result.push_str(word);
            result[start..].make_ascii_lowercase();
        } else {
            result.push_str(&word.to_lowercase());
        }
    }
    result
}
