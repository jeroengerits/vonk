use crate::{Decoder, Encoder, Error};
use vonk_checksum::crc32c;

const FORMAT: u16 = 1;
const OVERHEAD: usize = 16;

/// Returns the wire size including framing, or `None` for an unrepresentable payload.
pub const fn encoded_size(payload: usize) -> Option<usize> {
    if payload > u32::MAX as usize {
        return None;
    }
    payload.checked_add(OVERHEAD)
}

/// A checksum-verified view. Validate the payload against its schema before use.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Frame<'a> {
    /// Application schema, starting at one.
    pub schema: u16,
    /// Original field bytes with framing removed.
    pub payload: &'a [u8],
}

/// Wraps a payload with a four-byte application tag, version and checksum.
///
/// # Errors
/// Returns [`Error::Schema`] for version zero and [`Error::Limit`] if the
/// payload exceeds `limit`, the wire length or memory capacity.
pub fn encode(kind: [u8; 4], schema: u16, payload: &[u8], limit: usize) -> Result<Vec<u8>, Error> {
    if schema == 0 {
        return Err(Error::Schema(0));
    }
    if payload.len() > limit {
        return Err(Error::Limit);
    }
    let size = encoded_size(payload.len()).ok_or(Error::Limit)?;
    let mut out = Encoder::new(size);
    out.u32(u32::from_le_bytes(kind))?;
    out.u16(FORMAT)?;
    out.u16(schema)?;
    out.bytes(payload)?;
    let mut bytes = out.finish();
    bytes.try_reserve(4).map_err(|_| Error::Limit)?;
    bytes.extend_from_slice(&crc32c(0, &bytes).to_le_bytes());
    Ok(bytes)
}

/// Checks a complete record without allocating. `limit` bounds the payload alone.
///
/// # Errors
/// Rejects wrong kinds, unknown formats, schema zero, excess lengths,
/// truncated or trailing bytes and checksum mismatches. Use [`Frame::upgrade`]
/// to enforce the application's supported schema range.
pub fn decode(bytes: &[u8], kind: [u8; 4], limit: usize) -> Result<Frame<'_>, Error> {
    let mut input = Decoder::new(bytes);
    if input.take::<4>()? != kind {
        return Err(Error::Kind);
    }
    let format = input.u16()?;
    if format != FORMAT {
        return Err(Error::Format(format));
    }
    let schema = input.u16()?;
    if schema == 0 {
        return Err(Error::Schema(0));
    }
    let payload = input.bytes(limit)?;
    let checksum = input.u32()?;
    input.finish()?;
    if crc32c(0, &bytes[..bytes.len() - 4]) != checksum {
        return Err(Error::Checksum);
    }
    Ok(Frame { schema, payload })
}
