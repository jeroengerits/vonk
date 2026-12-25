use crate::Error;

/// A bounded little-endian writer. Failed writes leave the previous bytes intact.
#[derive(Debug)]
pub struct Encoder {
    data: Vec<u8>,
    limit: usize,
}

impl Encoder {
    /// Sets the maximum total size without allocating the maximum up front.
    #[must_use]
    pub const fn new(limit: usize) -> Self {
        Self {
            data: Vec::new(),
            limit,
        }
    }

    fn reserve(&mut self, n: usize) -> Result<(), Error> {
        if n > self.limit - self.data.len() {
            return Err(Error::Limit);
        }
        self.data.try_reserve(n).map_err(|_| Error::Limit)
    }

    /// Writes a byte string prefixed with its length as a `u32`.
    ///
    /// # Errors
    /// Returns [`Error::Limit`] if the field cannot fit, including its prefix.
    pub fn bytes(&mut self, value: &[u8]) -> Result<(), Error> {
        let len = u32::try_from(value.len()).map_err(|_| Error::Limit)?;
        self.reserve(value.len().checked_add(4).ok_or(Error::Limit)?)?;
        self.data.extend_from_slice(&len.to_le_bytes());
        self.data.extend_from_slice(value);
        Ok(())
    }

    /// Transfers the encoded bytes without copying.
    #[must_use]
    pub fn finish(self) -> Vec<u8> {
        self.data
    }
}

/// A borrowing cursor. A failed field read leaves the cursor at the field start.
#[derive(Debug)]
pub struct Decoder<'a> {
    rest: &'a [u8],
}

impl<'a> Decoder<'a> {
    /// Starts at the first byte of a complete payload.
    #[must_use]
    pub const fn new(data: &'a [u8]) -> Self {
        Self { rest: data }
    }

    pub(crate) fn take<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (head, rest) = self.rest.split_first_chunk().ok_or(Error::Truncated)?;
        self.rest = rest;
        Ok(*head)
    }

    /// Borrows a length-prefixed field with a caller-provided byte quota.
    ///
    /// # Errors
    /// Returns [`Error::Limit`] for oversized lengths or [`Error::Truncated`] for missing bytes.
    pub fn bytes(&mut self, limit: usize) -> Result<&'a [u8], Error> {
        let mut cursor = Self::new(self.rest);
        let n = usize::try_from(cursor.u32()?).map_err(|_| Error::Limit)?;
        if n > limit {
            return Err(Error::Limit);
        }
        let (value, rest) = cursor.rest.split_at_checked(n).ok_or(Error::Truncated)?;
        self.rest = rest;
        Ok(value)
    }

    /// Requires exact consumption of the payload.
    ///
    /// # Errors
    /// Returns [`Error::Trailing`] if unread bytes remain.
    pub fn finish(self) -> Result<(), Error> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            Err(Error::Trailing)
        }
    }
}

macro_rules! integers {
    ($($t:ident),+) => {$(
        impl Encoder {
            #[doc=concat!("Appends a little-endian `",stringify!($t),"`.")]
            ///
            /// # Errors
            /// Returns [`Error::Limit`] if the field cannot fit.
            pub fn $t(&mut self,value:$t)->Result<(),Error>{
                self.reserve(size_of::<$t>())?;
                self.data.extend_from_slice(&value.to_le_bytes());
                Ok(())
            }
        }
        impl Decoder<'_>{
            #[doc=concat!("Reads a little-endian `",stringify!($t),"`.")]
            ///
            /// # Errors
            /// Returns [`Error::Truncated`] for an incomplete field.
            pub fn $t(&mut self)->Result<$t,Error>{Ok($t::from_le_bytes(self.take()?))}
        }
    )+};
}
integers!(u8, u16, u32, u64);
