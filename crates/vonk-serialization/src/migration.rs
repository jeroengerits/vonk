use crate::{Decoder, Encoder, Error, Frame};
use std::borrow::Cow;

/// A deterministic conversion from one application schema to its immediate successor.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// Schema consumed by this step.
    pub from: u16,
    /// Read all old fields, validate them and write the new fields in canonical order.
    /// Keep external state unchanged, since a later step can still fail.
    pub apply: fn(&mut Decoder<'_>, &mut Encoder) -> Result<(), Error>,
}

impl<'a> Frame<'a> {
    /// Upgrades through consecutive schemas, borrowing unchanged payloads.
    ///
    /// `limit` applies to the source and each intermediate payload. The caller
    /// decodes and validates the final domain object before publishing it.
    ///
    /// # Errors
    /// Returns [`Error::Schema`] for a downgrade, missing or duplicate step,
    /// [`Error::Limit`] for excess bytes, or the first conversion or read error.
    pub fn upgrade(
        &self,
        target: u16,
        steps: &[Migration],
        limit: usize,
    ) -> Result<Cow<'a, [u8]>, Error> {
        if self.schema > target {
            return Err(Error::Schema(self.schema));
        }
        if self.payload.len() > limit {
            return Err(Error::Limit);
        }
        let mut data = Cow::Borrowed(self.payload);
        for version in self.schema..target {
            let mut candidates = steps.iter().filter(|step| step.from == version);
            let step = candidates.next().ok_or(Error::Schema(version))?;
            if candidates.next().is_some() {
                return Err(Error::Schema(version));
            }
            let mut input = Decoder::new(&data);
            let mut output = Encoder::new(limit);
            (step.apply)(&mut input, &mut output)?;
            input.finish()?;
            data = Cow::Owned(output.finish());
        }
        Ok(data)
    }
}
