use crate::{EventRef, channel::Channel, event::Record};
use std::{collections::vec_deque, fmt, marker::PhantomData, sync::Arc};

/// Starting point for a new reader or explicit lag recovery.
#[derive(Debug, Clone, Copy)]
pub enum Start {
    /// Skip all committed facts. Pending facts remain eligible.
    Now,
    /// Include the full retained window.
    Oldest,
}
/// A failed read or recovery leaves the cursor unchanged.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The original world has been replaced.
    WrongBus,
    /// No channel exists for this type.
    Unregistered,
    /// Retention passed the reader.
    Lagged {
        /// Exact number of lost records.
        missed: u64,
    },
    /// Recovery requires lag.
    Healthy,
    /// Cursor lies beyond the exclusive tail.
    InvalidCursor,
}
impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lagged { missed } => {
                write!(f, "reader missed {missed} records; recover explicitly")
            }
            Self::WrongBus => f.write_str("subscribe on the current bus"),
            Self::Unregistered => f.write_str("register this topic first"),
            Self::Healthy => f.write_str("reader has no lag to recover"),
            Self::InvalidCursor => f.write_str("cursor beyond topic tail"),
        }
    }
}
impl std::error::Error for ReadError {}

/// Independent progress, retaining only an identity token after world teardown.
pub struct Subscription<E> {
    identity: Arc<()>,
    next: u64,
    marker: PhantomData<fn(E) -> E>,
}
impl<E> Subscription<E> {
    fn position(c: &Channel<E>, start: Start) -> u64 {
        match start {
            Start::Now => c.tail,
            Start::Oldest => c.tail - c.history.len() as u64,
        }
    }
    pub(crate) fn new(identity: Arc<()>, c: &Channel<E>, start: Start) -> Self {
        Self {
            identity,
            next: Self::position(c, start),
            marker: PhantomData,
        }
    }
    pub(crate) fn check(&self, id: &Arc<()>) -> Result<(), ReadError> {
        if Arc::ptr_eq(&self.identity, id) {
            Ok(())
        } else {
            Err(ReadError::WrongBus)
        }
    }
    fn offset(&self, c: &Channel<E>) -> Result<usize, ReadError> {
        let base = Self::position(c, Start::Oldest);
        if self.next > c.tail {
            return Err(ReadError::InvalidCursor);
        }
        if self.next < base {
            return Err(ReadError::Lagged {
                missed: base - self.next,
            });
        }
        Ok((self.next - base) as usize)
    }
    pub(crate) fn read<'a, 's>(
        &'s mut self,
        c: &'a Channel<E>,
    ) -> Result<Read<'a, 's, E>, ReadError> {
        let offset = self.offset(c)?;
        Ok(Read {
            items: c.history.range(offset..),
            next: &mut self.next,
        })
    }
    pub(crate) fn recover(&mut self, c: &Channel<E>, start: Start) -> Result<u64, ReadError> {
        match self.offset(c) {
            Ok(_) => Err(ReadError::Healthy),
            Err(ReadError::Lagged { .. }) => {
                let position = Self::position(c, start);
                let skipped = position - self.next;
                self.next = position;
                Ok(skipped)
            }
            Err(e) => Err(e),
        }
    }
}
/// FIFO scan. Dropping it leaves the uninspected suffix available.
pub struct Read<'a, 's, E> {
    items: vec_deque::Iter<'a, Record<E>>,
    next: &'s mut u64,
}
impl<'a, E> Iterator for Read<'a, '_, E> {
    type Item = EventRef<'a, E>;
    fn next(&mut self) -> Option<Self::Item> {
        let r = self.items.next()?;
        *self.next += 1;
        Some(EventRef {
            step: r.step,
            sequence: r.sequence,
            event: &r.event,
            producer: r.producer,
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.items.size_hint()
    }
}
impl<E> ExactSizeIterator for Read<'_, '_, E> {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impossible_cursor_is_never_rewound() {
        let c = Channel::<u8>::new(ChannelConfig {
            max_pending: 1,
            history: 1,
        })
        .unwrap();
        let mut s = Subscription::new(Arc::new(()), &c, Start::Now);
        s.next = 1;
        assert_eq!(s.read(&c).err(), Some(ReadError::InvalidCursor));
        assert_eq!(s.recover(&c, Start::Now), Err(ReadError::InvalidCursor));
        assert_eq!(s.next, 1);
    }
    use crate::{ChannelConfig, Step};
    #[test]
    fn dropping_a_partial_read_preserves_the_suffix() {
        let mut c = Channel::new(ChannelConfig {
            max_pending: 3,
            history: 3,
        })
        .unwrap();
        let mut s = Subscription::new(Arc::new(()), &c, Start::Now);
        for n in 0..3 {
            c.publish(n).unwrap();
        }
        assert_eq!(s.read(&c).unwrap().count(), 0);
        c.commit(Step::new(1, 1));
        assert_eq!(*s.read(&c).unwrap().next().unwrap().event, 0);
        assert_eq!(
            s.read(&c).unwrap().map(|r| *r.event).collect::<Vec<_>>(),
            [1, 2]
        );
    }
}
