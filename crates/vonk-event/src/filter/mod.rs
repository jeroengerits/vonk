//! Select committed records for one reader with [`Iterator::filter`] or [`Iterator::find`].
//!
//! [`EventBus::read`](crate::EventBus::read) reports lag before a predicate can run.
//! Each inspected record advances that subscription, even on a mismatch. Stopping
//! at the first match leaves every later record available on the next read.
//!
//! # Examples
//!
//! ```
//! use vonk_event::{filter, prelude::*};
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! struct Hit { target: (u32, u32), damage: u16 }
//! let player = (7, 2);
//! # let mut bus = EventBus::new();
//! # bus.register::<Hit>(ChannelConfig { max_pending: 1, history: 1 })?;
//! # let mut hud = bus.subscribe::<Hit>(Start::Now)?;
//! # bus.try_publish(Hit { target: player, damage: 4 })?;
//! # bus.commit(Step::new(8, 20))?;
//! let hit = bus.read(&mut hud)?
//!     .filter(filter::steps(Step::new(8, 0)..Step::new(9, 0)))
//!     .filter(filter::target(player, |hit: &Hit| hit.target))
//!     .find(filter::payload(|hit: &Hit| hit.damage > 0));
//! assert_eq!(hit.map(|r| r.event.damage), Some(4));
//! # Ok(())
//! # }
//! ```

use crate::{EventRef, Step};
use std::ops::RangeBounds;

/// Applies a predicate to the borrowed payload, ignoring record metadata.
pub fn payload<E>(mut test: impl FnMut(&E) -> bool) -> impl FnMut(&EventRef<'_, E>) -> bool {
    move |record| test(record.event)
}

/// Matches commit steps by tick, then phase. A full scan also consumes records past the range.
pub fn steps<E>(range: impl RangeBounds<Step>) -> impl Fn(&EventRef<'_, E>) -> bool {
    move |record| range.contains(&record.step)
}

/// Compares the extracted handle for equality. Include its generation to distinguish reused slots.
pub fn target<E, K: Eq>(
    expected: K,
    mut extract: impl FnMut(&E) -> K,
) -> impl FnMut(&EventRef<'_, E>) -> bool {
    payload(move |event| extract(event) == expected)
}
