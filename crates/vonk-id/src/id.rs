//! Stable names within one caller-owned stream.

use std::marker::PhantomData;
use std::num::{NonZeroU64, TryFromIntError};

/// A nonzero name for an object of kind `T`.
///
/// ```compile_fail,E0308
/// use vonk_id::Id;
/// struct Body;
/// struct Texture;
/// let body = Id::<Body>::new(1).unwrap();
/// let texture: Id<Texture> = body;
/// ```
pub struct Id<T>(NonZeroU64, PhantomData<fn(T) -> T>);

value_traits!(Id);

impl<T> Id<T> {
    /// Accepts any nonzero raw name, regardless of whether a generator issued it.
    #[must_use]
    pub const fn new(raw: u64) -> Option<Self> {
        match NonZeroU64::new(raw) {
            Some(value) => Some(Self(value, PhantomData)),
            None => None,
        }
    }

    /// Returns the raw name for storage or use as a spatial key.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// Issues increasing names starting at one in a single domain.
///
/// Keep one generator per kind and stream. Independent generators can issue
/// equal names. Restoring an older cursor forks the stream.
pub struct IdGenerator<T> {
    next: Option<Id<T>>,
}

impl<T> Default for IdGenerator<T> {
    fn default() -> Self {
        Self { next: Id::new(1) }
    }
}

impl<T> IdGenerator<T> {
    /// Issues `u64::MAX` once, then returns `None` permanently.
    #[must_use]
    pub fn issue(&mut self) -> Option<Id<T>> {
        let current = self.next?;
        self.next = current.0.checked_add(1).map(|next| Id(next, PhantomData));
        Some(current)
    }

    /// Saves the next raw name, or `None` for an exhausted stream.
    #[must_use]
    pub fn snapshot(&self) -> Option<u64> {
        self.next.map(Id::get)
    }

    /// Resumes issuance from a saved cursor.
    ///
    /// The caller must verify that the cursor belongs to the saved objects.
    ///
    /// # Errors
    ///
    /// Returns [`TryFromIntError`] for `Some(0)`.
    pub fn from_snapshot(next: Option<u64>) -> Result<Self, TryFromIntError> {
        let next = next.map(NonZeroU64::try_from).transpose()?;
        Ok(Self {
            next: next.map(|value| Id(value, PhantomData)),
        })
    }
}
