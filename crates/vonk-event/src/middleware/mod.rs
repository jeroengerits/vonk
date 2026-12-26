//! Opt-in checks before staging through a typed [`Publisher`].
//!
//! The pipeline runs outside the bus, with access only to the selected publisher.
//! To enforce a rule, give systems a guarded publishing function and keep direct
//! access to the bus and publisher private.
//!
//! # Examples
//!
//! ```
//! use vonk_event::{middleware::PublishPipeline, prelude::*};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! struct Update { delta: u16 }
//! # let mut bus = EventBus::new();
//! # bus.register::<Update>(ChannelConfig { max_pending: 1, history: 1 })?;
//! let mut updates = PublishPipeline::<Update>::new();
//! updates.add_rule("delta", |update| {
//!     if update.delta == 0 { Err("zero delta") } else { Ok(()) }
//! });
//! updates.try_publish(&mut bus.publisher()?, Update { delta: 4 })?;
//! assert_eq!(bus.stats::<Update>()?.pending, 1);
//! # Ok(())
//! # }
//! ```

use crate::{PublishError, Publisher};
use std::{error::Error, fmt};

/// A failed admission retains ownership of the original event for the producer.
pub enum PipelineError<E> {
    /// The first failing check stopped admission before staging.
    Denied {
        /// Owned value available for retry or discard.
        event: E,
        /// Identifier supplied when registering the check.
        rule: &'static str,
        /// Explanation supplied by that check.
        reason: &'static str,
    },
    /// The publisher rejected an approved event.
    Publish(PublishError<E>),
}

impl<E> fmt::Display for PipelineError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Denied { rule, reason, .. } => {
                write!(f, "rule {rule} denied publication: {reason}")
            }
            Self::Publish(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl<E> fmt::Debug for PipelineError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl<E: 'static> Error for PipelineError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Denied { .. } => None,
            Self::Publish(error) => Some(error),
        }
    }
}

type Check<E> = dyn FnMut(&E) -> Result<(), &'static str>;

struct Rule<E> {
    id: &'static str,
    check: Box<Check<E>>,
    rejected: u64,
}

/// Ordered admission checks that borrow each payload before publication.
pub struct PublishPipeline<E> {
    rules: Vec<Rule<E>>,
}

impl<E> Default for PublishPipeline<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> PublishPipeline<E> {
    /// Creates an empty pipeline that forwards every event to the publisher.
    pub const fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Appends a check. Use a public diagnostic label and reason, since errors display both.
    pub fn add_rule(
        &mut self,
        id: &'static str,
        check: impl FnMut(&E) -> Result<(), &'static str> + 'static,
    ) {
        self.rules.push(Rule {
            id,
            check: Box::new(check),
            rejected: 0,
        });
    }

    /// Sums rule denials across this pipeline, saturating at [`u64::MAX`].
    ///
    /// Full channels count separately in [`Stats::rejected`](crate::diagnostics::Stats::rejected).
    pub fn rejected(&self) -> u64 {
        self.rules
            .iter()
            .map(|rule| rule.rejected)
            .fold(0, u64::saturating_add)
    }

    /// Yields each rule's label and saturating denial count in registration order.
    ///
    /// Rules with the same label retain separate counters.
    pub fn rule_rejections(&self) -> impl Iterator<Item = (&'static str, u64)> {
        self.rules.iter().map(|rule| (rule.id, rule.rejected))
    }

    /// Runs checks in order and stages the value once if all checks approve.
    ///
    /// # Errors
    ///
    /// Returns [`PipelineError::Denied`] on the first failure, skipping later checks.
    /// [`PipelineError::Publish`] carries the original publisher error when staging fails.
    pub fn try_publish(
        &mut self,
        publisher: &mut Publisher<'_, E>,
        event: E,
    ) -> Result<(), PipelineError<E>> {
        for rule in &mut self.rules {
            if let Err(reason) = (rule.check)(&event) {
                rule.rejected = rule.rejected.saturating_add(1);
                return Err(PipelineError::Denied {
                    event,
                    rule: rule.id,
                    reason,
                });
            }
        }
        publisher.try_publish(event).map_err(PipelineError::Publish)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ChannelConfig, EventBus};

    #[test]
    fn individual_and_total_denials_saturate_independently() {
        let mut bus = EventBus::new();
        bus.register::<u16>(ChannelConfig {
            max_pending: 1,
            history: 1,
        })
        .unwrap();
        let mut pipeline = PublishPipeline::<u16>::new();
        pipeline.add_rule(
            "limit",
            |value| if *value == 0 { Err("zero") } else { Ok(()) },
        );
        pipeline.add_rule("limit", |_| Err("over cap"));
        pipeline.rules[0].rejected = u64::MAX;
        let mut publisher = bus.publisher().unwrap();
        assert!(matches!(
            pipeline.try_publish(&mut publisher, 0),
            Err(PipelineError::Denied { reason: "zero", .. })
        ));
        assert!(matches!(
            pipeline.try_publish(&mut publisher, 1),
            Err(PipelineError::Denied {
                reason: "over cap",
                ..
            })
        ));
        assert_eq!(
            pipeline.rule_rejections().collect::<Vec<_>>(),
            [("limit", u64::MAX), ("limit", 1)]
        );
        assert_eq!(pipeline.rejected(), u64::MAX);
    }
}
