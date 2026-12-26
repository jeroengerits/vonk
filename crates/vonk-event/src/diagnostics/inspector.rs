use crate::{Event, EventBus, Producer, ReadError, Sequence, Start, Step, Subscription, filter};
use std::{collections::VecDeque, fmt, ops::RangeBounds};

/// Owned diagnostic data that can outlive the corresponding record in the bus.
#[derive(Debug, PartialEq, Eq)]
pub struct Observation {
    /// Boundary that made the event visible.
    pub step: Step,
    /// Position in the inspected topic.
    pub sequence: Sequence,
    /// Explicit logical producer, or `None` when the origin is unknown.
    pub producer: Option<Producer>,
    /// Optional output from a caller-supplied formatter.
    pub preview: Option<Preview>,
}

/// A byte-limited UTF-8 prefix of a formatted payload.
#[derive(Debug, PartialEq, Eq)]
pub struct Preview {
    /// Complete characters that fit the byte limit.
    pub text: String,
    /// Whether the limit excluded any output.
    pub truncated: bool,
}

struct PreviewWriter {
    preview: Preview,
    limit: usize,
}

impl fmt::Write for PreviewWriter {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if self.preview.truncated {
            return Err(fmt::Error);
        }
        let remaining = self.limit - self.preview.text.len();
        let end = text.floor_char_boundary(remaining);
        self.preview.text.push_str(&text[..end]);
        if end < text.len() {
            self.preview.truncated = true;
            return Err(fmt::Error);
        }
        Ok(())
    }
}

/// Saturating totals for one inspector, independent of the topic's counters.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InspectorStats {
    /// Records scanned, including nonmatches.
    pub inspected: u64,
    /// Matches, including those subsequently lost to overflow.
    pub selected: u64,
    /// Matches displaced or discarded because the inspector was full.
    pub overflow: u64,
    /// Records lost to bus eviction, counted once on successful recovery.
    pub missed: u64,
    /// Preview formatters that failed before reaching their byte limit.
    pub format_errors: u64,
}

/// An independent subscription that retains the most recent matching observations.
pub struct Inspector<E> {
    cursor: Subscription<E>,
    entries: VecDeque<Observation>,
    capacity: usize,
    stats: InspectorStats,
}

impl<E: Event> Inspector<E> {
    /// Subscribes to topic `E`, retaining at most `capacity` observations.
    ///
    /// Zero capacity counts every match as overflow and stores no records.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError::Unregistered`] if the topic is absent.
    pub fn new(bus: &EventBus, start: Start, capacity: usize) -> Result<Self, ReadError> {
        Ok(Self {
            cursor: bus.subscribe(start)?,
            entries: VecDeque::new(),
            capacity,
            stats: InspectorStats::default(),
        })
    }

    /// Borrows retained observations in ascending sequence order.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = &Observation> {
        self.entries.iter()
    }

    /// Copies cumulative counters without scanning the topic.
    pub fn stats(&self) -> InspectorStats {
        self.stats
    }

    /// Skips lost records and resumes at the oldest retained sequence.
    ///
    /// # Errors
    ///
    /// Returns [`ReadError::Healthy`] without lag or [`ReadError::WrongBus`] for another world.
    pub fn recover(&mut self, bus: &EventBus) -> Result<u64, ReadError> {
        let missed = bus.recover(&mut self.cursor, Start::Oldest)?;
        self.stats.missed = self.stats.missed.saturating_add(missed);
        Ok(missed)
    }

    /// Scans all unread records and returns the number of matches, storing metadata only.
    ///
    /// `None` includes all origins. `Some` requires an exact, explicit producer.
    /// The scan consumes nonmatches, including steps past the upper bound.
    ///
    /// # Errors
    ///
    /// [`ReadError::WrongBus`] or [`ReadError::Lagged`] leaves the inspector unchanged.
    /// Call [`Self::recover`] after lag to resume inspection.
    pub fn poll(
        &mut self,
        bus: &EventBus,
        steps: impl RangeBounds<Step>,
        producer: Option<Producer>,
    ) -> Result<usize, ReadError> {
        self.scan(bus, steps, producer, |_| Ok(None))
    }

    /// Scans like [`Self::poll`] and formats matching payloads for this call only.
    ///
    /// Write directly to `out` and propagate write errors. The writer stops at
    /// `max_bytes`, keeping the longest complete UTF-8 prefix. A formatter error
    /// before truncation drops just that preview and increments
    /// [`InspectorStats::format_errors`]. Zero-capacity inspectors skip formatting.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_event::{diagnostics::Inspector, prelude::*};
    /// # let mut bus = EventBus::new();
    /// # bus.register::<u16>(ChannelConfig { max_pending: 1, history: 16 })?;
    /// # bus.try_publish(7_u16)?;
    /// # bus.commit(Step::new(1, 0))?;
    /// let mut updates = Inspector::<u16>::new(&bus, Start::Oldest, 8)?;
    /// updates.poll_with_preview(&bus, .., None, 32, |delta, out| {
    ///     write!(out, "delta: {delta}")
    /// })?;
    /// let preview = updates.entries().next().and_then(|r| r.preview.as_ref());
    /// assert_eq!(preview.map(|p| p.text.as_str()), Some("delta: 7"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ReadError::WrongBus`] or [`ReadError::Lagged`] before calling the formatter.
    pub fn poll_with_preview(
        &mut self,
        bus: &EventBus,
        steps: impl RangeBounds<Step>,
        producer: Option<Producer>,
        max_bytes: usize,
        mut format: impl FnMut(&E, &mut dyn fmt::Write) -> fmt::Result,
    ) -> Result<usize, ReadError> {
        self.scan(bus, steps, producer, |event| {
            let mut out = PreviewWriter {
                preview: Preview {
                    text: String::new(),
                    truncated: false,
                },
                limit: max_bytes,
            };
            let result = format(event, &mut out);
            if !out.preview.truncated {
                result?;
            }
            Ok(Some(out.preview))
        })
    }

    fn scan(
        &mut self,
        bus: &EventBus,
        steps: impl RangeBounds<Step>,
        producer: Option<Producer>,
        mut preview: impl FnMut(&E) -> Result<Option<Preview>, fmt::Error>,
    ) -> Result<usize, ReadError> {
        let in_range = filter::steps(steps);
        let mut selected = 0;
        for record in bus.read(&mut self.cursor)? {
            self.stats.inspected = self.stats.inspected.saturating_add(1);
            if !in_range(&record) || (producer.is_some() && producer != record.producer) {
                continue;
            }
            selected += 1;
            self.stats.selected = self.stats.selected.saturating_add(1);
            if self.capacity == 0 {
                self.stats.overflow = self.stats.overflow.saturating_add(1);
                continue;
            }
            let preview = preview(record.event).unwrap_or_else(|_| {
                self.stats.format_errors = self.stats.format_errors.saturating_add(1);
                None
            });
            if self.entries.len() == self.capacity {
                self.stats.overflow = self.stats.overflow.saturating_add(1);
                self.entries.pop_front();
            }
            self.entries.push_back(Observation {
                step: record.step,
                sequence: record.sequence,
                producer: record.producer,
                preview,
            });
        }
        Ok(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ChannelConfig;

    #[test]
    fn saturated_counters_preserve_poll_and_recovery_results() {
        let mut bus = EventBus::new();
        bus.register::<u8>(ChannelConfig {
            max_pending: 1,
            history: 2,
        })
        .unwrap();
        let mut inspector = Inspector::<u8>::new(&bus, Start::Now, 1).unwrap();
        let saturated = InspectorStats {
            inspected: u64::MAX,
            selected: u64::MAX,
            overflow: u64::MAX,
            missed: u64::MAX,
            format_errors: u64::MAX,
        };
        inspector.stats = saturated;
        for tick in 1..=3 {
            bus.try_publish(1_u8).unwrap();
            bus.commit(Step::new(tick, 0)).unwrap();
        }
        assert_eq!(inspector.recover(&bus), Ok(1));
        assert_eq!(
            inspector.poll_with_preview(&bus, .., None, 4, |_, _| Err(fmt::Error)),
            Ok(2)
        );
        assert_eq!(inspector.stats(), saturated);
        assert_eq!(inspector.entries().next().unwrap().sequence, Sequence(2));
    }
}
