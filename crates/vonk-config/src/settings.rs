use std::{error::Error, fmt};

/// A game-defined configuration with independent defaults for each resolution.
///
/// Keep all changes local to the candidate so failed resolution has no side effects.
pub trait Settings: Default {
    /// Parses one case-sensitive key and updates its field.
    ///
    /// # Errors
    ///
    /// Return [`SettingError::UnknownKey`] or [`SettingError::InvalidValue`]
    /// for unrecognized keys or values that cannot be parsed.
    fn apply(&mut self, key: &str, value: &str) -> Result<(), SettingError>;

    /// Checks the complete configuration after both layers have been applied.
    ///
    /// # Errors
    ///
    /// Return [`SettingError::InvalidValue`] or [`SettingError::InvalidCombination`]
    /// when a field or combination of fields violates a game rule.
    fn validate(&self) -> Result<(), SettingError>;
}

/// A schema rejection that carries no input text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingError {
    /// The schema has no field for this key.
    UnknownKey,
    /// A field cannot accept the supplied value.
    InvalidValue,
    /// Multiple fields together violate a game rule.
    InvalidCombination,
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownKey => "unknown key",
            Self::InvalidValue => "invalid value",
            Self::InvalidCombination => "incompatible settings",
        })
    }
}

impl Error for SettingError {}

/// The source of a configuration entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layer {
    /// Entries applied directly over defaults.
    Supplied,
    /// Higher-priority entries, including environment variables.
    Overrides,
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Supplied => "supplied",
            Self::Overrides => "override",
        })
    }
}

/// A resolution failure that omits values and malformed key text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfigError {
    /// The environment prefix is empty or fails the identifier rules.
    InvalidPrefix,
    /// A matching environment name or value cannot be decoded as Unicode.
    NonUnicode,
    /// A key is empty or fails the identifier rules.
    InvalidKey(Layer),
    /// A layer supplies a key more than once.
    DuplicateKey {
        /// Source containing the duplicate.
        layer: Layer,
        /// Case-sensitive field name.
        key: String,
    },
    /// The schema rejected a single entry.
    Entry {
        /// Source of the rejected entry.
        layer: Layer,
        /// Case-sensitive field name.
        key: String,
        /// Schema rejection without the original value.
        reason: SettingError,
    },
    /// The complete candidate failed validation.
    Validation(SettingError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPrefix => f.write_str("invalid environment prefix"),
            Self::NonUnicode => f.write_str("non-Unicode environment override"),
            Self::InvalidKey(layer) => write!(f, "invalid {layer} key"),
            Self::DuplicateKey { layer, key } => write!(f, "duplicate {layer} key {key}"),
            Self::Entry { layer, key, reason } => write!(f, "{layer} {key}: {reason}"),
            Self::Validation(reason) => write!(f, "configuration validation failed: {reason}"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Entry { reason, .. } | Self::Validation(reason) => Some(reason),
            _ => None,
        }
    }
}

/// Resolves defaults, supplied entries and overrides into a fresh, validated value.
///
/// Keys match `[A-Za-z_][A-Za-z0-9_]*`. Each layer applies in ascending key
/// order. A later override can replace a parsed field before final validation.
///
/// # Errors
///
/// Returns [`ConfigError`] for malformed or duplicate keys within a layer,
/// unknown keys, parse failures in either layer, or failed final validation.
pub fn resolve<T: Settings>(
    supplied: &[(&str, &str)],
    overrides: &[(&str, &str)],
) -> Result<T, ConfigError> {
    let supplied = prepare(Layer::Supplied, supplied)?;
    let overrides = prepare(Layer::Overrides, overrides)?;
    let mut candidate = T::default();
    for (layer, entries) in [(Layer::Supplied, supplied), (Layer::Overrides, overrides)] {
        for (key, value) in entries {
            candidate
                .apply(key, value)
                .map_err(|reason| ConfigError::Entry {
                    layer,
                    key: key.to_owned(),
                    reason,
                })?;
        }
    }
    candidate.validate().map_err(ConfigError::Validation)?;
    Ok(candidate)
}

pub(crate) fn is_identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn prepare<'a>(
    layer: Layer,
    entries: &[(&'a str, &'a str)],
) -> Result<Vec<(&'a str, &'a str)>, ConfigError> {
    if entries.iter().any(|(key, _)| !is_identifier(key)) {
        return Err(ConfigError::InvalidKey(layer));
    }
    let mut sorted = entries.to_vec();
    sorted.sort_unstable_by_key(|&(key, _)| key);
    for pair in sorted.windows(2) {
        if pair[0].0 == pair[1].0 {
            return Err(ConfigError::DuplicateKey {
                layer,
                key: pair[0].0.to_owned(),
            });
        }
    }
    Ok(sorted)
}
