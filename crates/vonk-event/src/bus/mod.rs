use crate::{
    ChannelConfig, Event, PublishError, PublishReason, Publisher, Read, ReadError, RegisterError,
    Start, Step, Subscription, TopicReader, channel::Channel,
};
use std::{
    any::{Any, TypeId},
    collections::HashMap,
    fmt,
    sync::Arc,
};

trait Erased: Any + Send + Sync {
    fn remaining(&self) -> usize;
    fn ready(&self) -> bool;
    fn expose(&mut self, step: Step);
}
impl<E: Event> Erased for Channel<E> {
    fn remaining(&self) -> usize {
        self.pending.remaining()
    }
    fn ready(&self) -> bool {
        self.can_commit()
    }
    fn expose(&mut self, step: Step) {
        self.commit(step)
    }
}

/// A preflight failure preserves every pending batch.
#[derive(Debug, PartialEq, Eq)]
pub enum CommitError {
    /// Advance the previous commit and match the step of any merged outboxes.
    InvalidStep,
    /// Start a fresh timeline before assigning more sequences.
    SequenceExhausted,
}
impl fmt::Display for CommitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidStep => "commit step must advance and match any merged outboxes",
            Self::SequenceExhausted => "topic sequence exhausted",
        })
    }
}
impl std::error::Error for CommitError {}

/// World-local registry. Topics commit in registration order.
#[derive(Default)]
pub struct EventBus {
    id: Arc<()>,
    index: HashMap<TypeId, usize>,
    channels: Vec<Box<dyn Erased>>,
    pub(crate) step: Option<Step>,
    pub(crate) merged_step: Option<Step>,
    unregistered: u64,
}
impl EventBus {
    /// Starts a fresh time domain with no committed step.
    pub fn new() -> Self {
        Self::default()
    }
    /// Reserves both buffers. Invalid limits, duplicates and reservation failures leave the registry unchanged.
    pub fn register<E: Event>(&mut self, config: ChannelConfig) -> Result<(), RegisterError> {
        let key = TypeId::of::<E>();
        if self.index.contains_key(&key) {
            return Err(RegisterError::Duplicate);
        }
        let c = Channel::<E>::new(config)?;
        self.index
            .try_reserve(1)
            .map_err(|_| RegisterError::Reservation)?;
        self.channels
            .try_reserve(1)
            .map_err(|_| RegisterError::Reservation)?;
        self.index.insert(key, self.channels.len());
        self.channels.push(Box::new(c));
        Ok(())
    }
    pub(crate) fn channel<E: Event>(&self) -> Result<&Channel<E>, ReadError> {
        let i = self
            .index
            .get(&TypeId::of::<E>())
            .ok_or(ReadError::Unregistered)?;
        (&*self.channels[*i] as &dyn Any)
            .downcast_ref()
            .ok_or(ReadError::Unregistered)
    }
    pub(crate) fn channel_mut<E: Event>(&mut self) -> Result<&mut Channel<E>, ReadError> {
        let i = self
            .index
            .get(&TypeId::of::<E>())
            .ok_or(ReadError::Unregistered)?;
        (&mut *self.channels[*i] as &mut dyn Any)
            .downcast_mut()
            .ok_or(ReadError::Unregistered)
    }
    /// Stages in amortized constant time. Full and unknown topics return the owned fact.
    pub fn try_publish<E: Event>(&mut self, event: E) -> Result<(), PublishError<E>> {
        match self.channel_mut::<E>() {
            Ok(c) => c.publish(event),
            Err(_) => {
                self.unregistered = self.unregistered.saturating_add(1);
                Err(PublishError {
                    event,
                    reason: PublishReason::Unregistered,
                })
            }
        }
    }
    /// Explicitly abandons a rejected cosmetic fact and counts the discard on its registered topic.
    pub fn discard<E: Event>(&mut self, error: PublishError<E>) {
        if let Ok(c) = self.channel_mut::<E>() {
            c.discarded = c.discarded.saturating_add(1);
        }
        drop(error)
    }
    /// Saturating count of publication attempts without a registered topic.
    pub fn unregistered_attempts(&self) -> u64 {
        self.unregistered
    }
    /// Copies counters and bounds in constant time or reports an unregistered topic.
    pub fn stats<E: Event>(&self) -> Result<crate::diagnostics::Stats, ReadError> {
        let c = self.channel::<E>()?;
        let retained = c.history.len();
        let evicted = c.tail - retained as u64;
        Ok(crate::diagnostics::Stats {
            step: self.step,
            accepted: c.tail.saturating_add(c.pending.len() as u64),
            rejected: c.rejected,
            discarded: c.discarded,
            pending: c.pending.len(),
            high_water: c.high_water,
            committed: c.tail,
            retained,
            evicted,
            base: crate::Sequence(evicted),
            end: crate::Sequence(c.tail),
        })
    }
    /// Reports free staging slots or an unregistered topic.
    pub fn remaining_pending<E: Event>(&self) -> Result<usize, ReadError> {
        self.index
            .get(&TypeId::of::<E>())
            .map(|&i| self.channels[i].remaining())
            .ok_or(ReadError::Unregistered)
    }
    /// Exclusively exposes all pending records in O(topics + pending) time.
    ///
    /// # Errors
    /// Repeated, reversed or mismatched merge steps and sequence overflow preserve all topics.
    /// # Panics
    /// A panicking destructor during eviction can leave partial changes. Discard that world.
    pub fn commit(&mut self, step: Step) -> Result<(), CommitError> {
        if self.step.is_some_and(|s| step <= s) || self.merged_step.is_some_and(|s| step != s) {
            return Err(CommitError::InvalidStep);
        }
        if !self.channels.iter().all(|c| c.ready()) {
            return Err(CommitError::SequenceExhausted);
        }
        for c in &mut self.channels {
            c.expose(step)
        }
        self.step = Some(step);
        self.merged_step = None;
        Ok(())
    }
    /// Creates an independent cursor or reports an unregistered topic.
    pub fn subscribe<E: Event>(&self, start: Start) -> Result<Subscription<E>, ReadError> {
        Ok(Subscription::new(self.id.clone(), self.channel()?, start))
    }
    /// Borrows unread records. A foreign or lagged cursor fails before scanning.
    pub fn read<'a, 's, E: Event>(
        &'a self,
        s: &'s mut Subscription<E>,
    ) -> Result<Read<'a, 's, E>, ReadError> {
        s.check(&self.id)?;
        s.read(self.channel()?)
    }
    /// Skips to the selected boundary and returns the total skipped. Only lagged local cursors qualify.
    pub fn recover<E: Event>(
        &self,
        s: &mut Subscription<E>,
        start: Start,
    ) -> Result<u64, ReadError> {
        s.check(&self.id)?;
        s.recover(self.channel()?, start)
    }
    /// Grants staging access to a registered topic only.
    pub fn publisher<E: Event>(&mut self) -> Result<Publisher<'_, E>, ReadError> {
        Ok(Publisher(self.channel_mut()?))
    }
    /// Grants observation access to a registered topic only.
    pub fn reader<E: Event>(&self) -> Result<TopicReader<'_, E>, ReadError> {
        Ok(TopicReader(self.channel()?, &self.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhausted_second_channel_preserves_first() {
        let mut b = EventBus::new();
        let cfg = ChannelConfig {
            max_pending: 1,
            history: 1,
        };
        b.register::<bool>(cfg).unwrap();
        b.register::<u8>(cfg).unwrap();
        b.try_publish(true).unwrap();
        b.try_publish(2u8).unwrap();
        b.channel_mut::<u8>().unwrap().tail = u64::MAX;
        assert_eq!(
            b.commit(Step::new(0, 0)),
            Err(CommitError::SequenceExhausted)
        );
        assert_eq!(b.remaining_pending::<bool>(), Ok(0));
        assert_eq!(b.remaining_pending::<u8>(), Ok(0));
        b.channel_mut::<u8>().unwrap().tail = 0;
        b.commit(Step::new(0, 0)).unwrap();
    }
}
