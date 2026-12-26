use crate::{PublishError, Read, ReadError, Subscription, channel::Channel};
use std::sync::Arc;

/// Exclusive staging access without permission to commit.
pub struct Publisher<'a, E>(pub(crate) &'a mut Channel<E>);
impl<E> Publisher<'_, E> {
    /// Stages one fact for the next commit.
    ///
    /// # Errors
    /// A full staging buffer returns the original fact in [`PublishError`].
    pub fn try_publish(&mut self, event: E) -> Result<(), PublishError<E>> {
        self.0.publish(event)
    }
    /// Slots left before this topic rejects additional facts.
    pub fn remaining_pending(&self) -> usize {
        self.0.pending.remaining()
    }
}
/// Borrowed view that checks world identity on every read.
pub struct TopicReader<'a, E>(pub(crate) &'a Channel<E>, pub(crate) &'a Arc<()>);
impl<'a, E> TopicReader<'a, E> {
    /// Borrows the committed records remaining at this cursor.
    ///
    /// # Errors
    /// Returns [`ReadError::WrongBus`] for a foreign subscription,
    /// [`ReadError::Lagged`] for evicted records or [`ReadError::InvalidCursor`]
    /// for a position beyond the committed end.
    pub fn read<'s>(&self, s: &'s mut Subscription<E>) -> Result<Read<'a, 's, E>, ReadError> {
        s.check(self.1)?;
        s.read(self.0)
    }
}
