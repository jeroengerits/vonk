use crate::RegisterError;
mod outbox;
pub use outbox::{Outbox, OutboxNotEmpty};

pub(crate) struct Queue<E> {
    items: Vec<E>,
    limit: usize,
}
impl<E> Queue<E> {
    pub fn new(limit: usize) -> Result<Self, RegisterError> {
        if limit == 0 {
            return Err(RegisterError::InvalidLimits);
        }
        let mut items = Vec::new();
        items
            .try_reserve_exact(limit)
            .map_err(|_| RegisterError::Reservation)?;
        Ok(Self { items, limit })
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn remaining(&self) -> usize {
        self.limit - self.len()
    }
    pub fn push(&mut self, event: E) -> Result<(), E> {
        if self.remaining() == 0 {
            return Err(event);
        }
        self.items.push(event);
        Ok(())
    }
    pub fn drain(&mut self) -> std::vec::Drain<'_, E> {
        self.items.drain(..)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_queue_returns_original_non_clone_value() {
        struct Payload(u8);
        let mut q = Queue::new(2).unwrap();
        assert!(q.push(Payload(1)).is_ok());
        assert!(q.push(Payload(2)).is_ok());
        assert_eq!(q.push(Payload(3)).unwrap_err().0, 3);
        assert_eq!(q.drain().map(|p| p.0).collect::<Vec<_>>(), [1, 2]);
    }
}
