/// An owned fact suitable for sharing between game systems.
pub trait Event: Send + Sync + 'static {}
impl<E: Send + Sync + 'static> Event for E {}

/// Lexicographic position in a world's simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Step {
    /// Simulation tick, independent of presentation.
    pub tick: u64,
    /// Game-defined visibility boundary within the tick.
    pub phase: u16,
}
impl Step {
    /// All tick and phase combinations are valid, including zero.
    pub const fn new(tick: u64, phase: u16) -> Self {
        Self { tick, phase }
    }
}

/// Zero-based position within a single live topic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sequence(pub u64);

/// Logical origin, independent of which worker completed the job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Producer {
    /// Scheduling priority assigned by the engine.
    pub system_order: u32,
    /// Stable input partition within the system.
    pub partition_index: u32,
}

pub(crate) struct Record<E> {
    pub step: Step,
    pub sequence: Sequence,
    pub event: E,
    pub producer: Option<Producer>,
}

/// A committed fact borrowed directly from retained history.
pub struct EventRef<'a, E> {
    /// Boundary that made this fact visible.
    pub step: Step,
    /// Position within this topic.
    pub sequence: Sequence,
    /// Shared payload, valid until the bus is next mutated.
    pub event: &'a E,
    /// Logical origin when explicitly supplied.
    pub producer: Option<Producer>,
}
