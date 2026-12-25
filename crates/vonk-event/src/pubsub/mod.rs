use crate::{PublishError, Read, ReadError, Subscription, channel::Channel};
use std::sync::Arc;

/// Exclusive staging access without permission to commit.
pub struct Publisher<'a, E>(pub(crate) &'a mut Channel<E>);
impl<E> Publisher<'_, E> {
    /// Stages once or returns the original fact when full.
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
    /// Scans a local cursor, failing on lag or world mismatch.
    pub fn read<'s>(&self, s: &'s mut Subscription<E>) -> Result<Read<'a, 's, E>, ReadError> {
        s.check(self.1)?;
        s.read(self.0)
    }
}
