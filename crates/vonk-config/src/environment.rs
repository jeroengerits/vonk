use crate::settings::is_identifier;
use crate::{ConfigError, Settings, resolve};
use std::ffi::OsStr;

/// Resolves supplied settings and overrides from an injected environment.
///
/// The prefix and stripped keys match `[A-Za-z_][A-Za-z0-9_]*`. Matching
/// is case-sensitive. Unrelated names and values need not be Unicode.
///
/// # Errors
///
/// Returns [`ConfigError::InvalidPrefix`] for invalid prefixes,
/// [`ConfigError::NonUnicode`] for undecodable matching entries, or any
/// error from [`resolve`].
pub fn from_env<T: Settings>(
    supplied: &[(&str, &str)],
    prefix: &str,
    pairs: impl IntoIterator<Item = (impl AsRef<OsStr>, impl AsRef<OsStr>)>,
) -> Result<T, ConfigError> {
    if !is_identifier(prefix) {
        return Err(ConfigError::InvalidPrefix);
    }

    let matching: Vec<_> = pairs
        .into_iter()
        .filter(|(name, _)| {
            name.as_ref()
                .as_encoded_bytes()
                .starts_with(prefix.as_bytes())
        })
        .collect();
    let mut overrides = Vec::with_capacity(matching.len());
    for (name, value) in &matching {
        let name = name.as_ref().to_str().ok_or(ConfigError::NonUnicode)?;
        if let Some(key) = name.strip_prefix(prefix) {
            let value = value.as_ref().to_str().ok_or(ConfigError::NonUnicode)?;
            overrides.push((key, value));
        }
    }
    resolve(supplied, &overrides)
}

/// Resolves settings against a snapshot of the current process environment.
///
/// This reads the environment once per call. Save the resolved gameplay
/// fields with the session so replay can use them on a different host.
///
/// # Errors
///
/// Returns the same prefix, Unicode and configuration errors as [`from_env`].
pub fn from_process<T: Settings>(
    supplied: &[(&str, &str)],
    prefix: &str,
) -> Result<T, ConfigError> {
    from_env(supplied, prefix, std::env::vars_os())
}
