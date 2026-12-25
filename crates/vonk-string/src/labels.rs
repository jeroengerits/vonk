//! Format a label before shortening it so the character budget applies to
//! the displayed values. A replacement can contain literal braces.

/// Fits a label into a Unicode scalar budget, reserving `…` only when shortened.
///
/// A zero budget yields an empty string. This does not measure rendered width.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::ellipsize("Player One", 7), "Player…");
/// ```
#[must_use]
pub fn ellipsize(text: &str, limit: usize) -> String {
    if limit == 0 {
        return String::new();
    }
    let mut chars = text.char_indices();
    match chars.nth(limit - 1) {
        Some((end, _)) if chars.next().is_some() => format!("{}…", &text[..end]),
        _ => text.to_owned(),
    }
}

/// Replaces `{name}` fields with the first matching value in `bindings`.
///
/// Names are case-sensitive. Unknown fields and unmatched braces remain
/// visible. Double braces (`{{` and `}}`) produce literal braces.
/// Inserted values are never interpreted as fields.
///
/// # Examples
/// ```
/// assert_eq!(vonk_string::format_named("Ammo: {n}", &[("n", "12")]), "Ammo: 12");
/// ```
#[must_use]
pub fn format_named(template: &str, bindings: &[(&str, &str)]) -> String {
    let mut result = String::with_capacity(template.len());
    let mut chars = template.chars();
    while let Some(c) = chars.next() {
        if matches!(c, '{' | '}') && chars.as_str().starts_with(c) {
            chars.next();
            result.push(c);
        } else if c == '{' {
            let Some((name, rest)) = chars.as_str().split_once('}') else {
                result.push('{');
                result.push_str(chars.as_str());
                break;
            };
            if let Some((_, value)) = bindings.iter().find(|(key, _)| *key == name) {
                result.push_str(value);
            } else {
                result.push('{');
                result.push_str(name);
                result.push('}');
            }
            chars = rest.chars();
        } else {
            result.push(c);
        }
    }
    result
}
