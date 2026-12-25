use std::fmt;

/// Explains why an iterator failed a cardinality requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionError {
    /// No item matched.
    Empty,
    /// A second item matched.
    Multiple,
}

impl fmt::Display for SelectionError {
    /// Describes whether the selector matched no items or more than one item.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "no matching items",
            Self::Multiple => "more than one matching item",
        })
    }
}

impl std::error::Error for SelectionError {}
