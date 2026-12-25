#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod codec;
mod frame;
mod migration;

pub use codec::{Decoder, Encoder};
pub use frame::{Frame, decode, encode};
pub use migration::Migration;
pub use vonk_checksum::crc32c;

/// Failure while reading, writing or upgrading a record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A byte count exceeds a configured or representable bound.
    Limit,
    /// The input ended partway through a field.
    Truncated,
    /// Bytes remain after the final expected field.
    Trailing,
    /// The record belongs to a different application or file kind.
    Kind,
    /// The wire format version is unsupported.
    Format(u16),
    /// An invalid, ambiguous or unsupported payload version was encountered.
    Schema(u16),
    /// The record failed its integrity check.
    Checksum,
    /// Application data violates a domain invariant.
    Invalid,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Limit => "record exceeds byte limit",
            Self::Truncated => "incomplete field",
            Self::Trailing => "unexpected trailing data",
            Self::Kind => "incorrect record kind",
            Self::Format(v) => return write!(f, "unsupported format {v}"),
            Self::Schema(v) => return write!(f, "invalid or unsupported schema {v}"),
            Self::Checksum => "record checksum mismatch",
            Self::Invalid => "invalid field value",
        })
    }
}
impl std::error::Error for Error {}
