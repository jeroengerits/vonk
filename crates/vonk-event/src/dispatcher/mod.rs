//! Deterministic production and local synchronous listeners.
//!
//! Use a stable input partition for each producer, independent of the worker
//! running it. Supply the complete set of producers to [`crate::EventBus::merge`].
//!
//! ```
//! use vonk_event::{ChannelConfig, EventBus, Step};
//! use vonk_event::dispatcher::{Expected, Outbox, Producer};
//!
//! let mut bus = EventBus::new();
//! bus.register::<u32>(ChannelConfig { max_pending: 8, history: 16 })?;
//! let step = Step::new(1, 0);
//! let producer = Producer { system_order: 2, partition_index: 0 };
//! let mut outbox = Outbox::new(step, producer, 8)?;
//! outbox.push(42_u32)?;
//! bus.merge(step, &[Expected::of::<u32>(producer)], &mut [outbox.batch()])?;
//! bus.commit(step)?;
//! outbox.begin_step(Step::new(2, 0))?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! For a local notification, keep a connection alive for its intended scope.
//!
//! ```
//! use vonk_event::dispatcher::Signal;
//!
//! let selected = Signal::new();
//! let first = selected.connect_once(|id| assert_eq!(*id, 7));
//! selected.emit(&7)?;
//! assert!(!first.disconnect());
//! # Ok::<(), vonk_event::dispatcher::ReentrantEmission>(())
//! ```
mod merge;
mod signal;
pub use crate::{
    Producer,
    queue::{Outbox, OutboxNotEmpty},
};
pub use merge::{Batch, Expected, MergeError};
pub use signal::{Connection, ReentrantEmission, Signal};
