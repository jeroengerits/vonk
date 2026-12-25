#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
mod bus;
mod event;
mod pubsub;
pub use bus::{CommitError, EventBus};
pub use pubsub::{Publisher, TopicReader};
mod channel;
pub mod diagnostics;
pub mod dispatcher;
pub mod filter;
pub mod middleware;
mod queue;
pub mod replay;
pub mod scheduler;
pub mod snapshot;
pub mod store;
pub mod stream;
mod subscription;
pub use subscription::{Read, ReadError, Start, Subscription};
pub mod prelude;
pub use channel::{ChannelConfig, PublishError, PublishReason, RegisterError};
pub use event::{Event, EventRef, Producer, Sequence, Step};
