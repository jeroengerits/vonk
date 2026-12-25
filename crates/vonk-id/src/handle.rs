//! Recyclable names for runtime objects stored by the caller.

use std::marker::PhantomData;
use std::num::NonZeroU32;

/// A slot and generation scoped to one pool and timeline.
///
/// ```compile_fail,E0308
/// use vonk_id::HandlePool;
/// struct Body;
/// struct Texture;
/// let body = HandlePool::<Body>::default().allocate().unwrap();
/// HandlePool::<Texture>::default().release(body);
/// ```
pub struct Handle<T>(Parts, PhantomData<fn(T) -> T>);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Parts {
    slot: u32,
    generation: NonZeroU32,
}

value_traits!(Handle);

impl<T> Handle<T> {
    /// Rebuilds a handle unless the generation is zero.
    ///
    /// Check [`HandlePool::contains`] in its original domain before use.
    #[must_use]
    pub const fn from_parts(slot: u32, generation: u32) -> Option<Self> {
        match NonZeroU32::new(generation) {
            Some(generation) => Some(Self(Parts { slot, generation }, PhantomData)),
            None => None,
        }
    }

    /// Returns the zero-based slot, which may be reused after release.
    #[must_use]
    pub const fn slot(self) -> u32 {
        self.0.slot
    }

    /// Returns the nonzero generation that distinguishes successive occupants.
    #[must_use]
    pub const fn generation(self) -> u32 {
        self.0.generation.get()
    }
}

/// The saved state of one slot in a [`HandlePoolSnapshot`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotState {
    /// The current occupant's generation, starting at one.
    Occupied(u32),
    /// The next generation to issue, at least two after the first release.
    Free(u32),
    /// The last possible generation was released. This slot cannot be reused.
    Retired,
}

/// An owned, editable pool image for application-defined storage.
///
/// The application must keep its kind, stream and object data alongside it.
/// Bound collection lengths before decoding untrusted input.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HandlePoolSnapshot {
    /// Slot states indexed by the original slot number, including retired slots.
    pub slots: Vec<SlotState>,
    /// Every free slot exactly once, with the next slot to reuse at the end.
    pub free: Vec<u32>,
}

/// A structural error in a saved handle pool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PoolSnapshotError {
    /// At least one slot index exceeds `u32::MAX`.
    TooManySlots,
    /// An occupied generation is zero or a free generation is below two.
    InvalidGeneration,
    /// The reuse list omits, repeats or references an unavailable slot.
    InvalidFreeList,
}

impl std::fmt::Display for PoolSnapshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooManySlots => "slot index exceeds u32::MAX",
            Self::InvalidGeneration => "generation is invalid for the slot state",
            Self::InvalidFreeList => "reuse list must contain each free slot exactly once",
        })
    }
}

impl std::error::Error for PoolSnapshotError {}

impl HandlePoolSnapshot {
    fn validate(&self) -> Result<(), PoolSnapshotError> {
        if u32::try_from(self.slots.len().saturating_sub(1)).is_err() {
            return Err(PoolSnapshotError::TooManySlots);
        }
        let mut free_count = 0;
        for state in &self.slots {
            match state {
                SlotState::Occupied(0) | SlotState::Free(0..=1) => {
                    return Err(PoolSnapshotError::InvalidGeneration);
                }
                SlotState::Free(_) => free_count += 1,
                SlotState::Occupied(_) | SlotState::Retired => {}
            }
        }
        if self.free.len() != free_count {
            return Err(PoolSnapshotError::InvalidFreeList);
        }
        if free_count > 0 {
            let mut seen = vec![false; self.slots.len()];
            for &slot in &self.free {
                let index = slot as usize;
                if !matches!(self.slots.get(index), Some(SlotState::Free(_))) || seen[index] {
                    return Err(PoolSnapshotError::InvalidFreeList);
                }
                seen[index] = true;
            }
        }
        Ok(())
    }
}

/// Allocates handles for one caller-owned domain without storing objects.
///
/// Equal handles can occur in other pools or after rollback. Only pass handles
/// from this pool's current timeline to its operations.
pub struct HandlePool<T> {
    slots: Vec<SlotState>,
    free: Vec<u32>,
    marker: PhantomData<fn(T) -> T>,
}

impl<T> Default for HandlePool<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            marker: PhantomData,
        }
    }
}

impl<T> HandlePool<T> {
    /// Copies slot states and the exact reuse order for deterministic replay.
    #[must_use]
    pub fn snapshot(&self) -> HandlePoolSnapshot {
        HandlePoolSnapshot {
            slots: self.slots.clone(),
            free: self.free.clone(),
        }
    }

    /// Builds a pool from a saved image after checking its internal consistency.
    ///
    /// # Errors
    ///
    /// Returns [`PoolSnapshotError`] for an unaddressable slot, invalid generation
    /// or reuse list that does not enumerate every free slot exactly once.
    pub fn from_snapshot(image: HandlePoolSnapshot) -> Result<Self, PoolSnapshotError> {
        image.validate()?;
        Ok(Self {
            slots: image.slots,
            free: image.free,
            marker: PhantomData,
        })
    }

    /// Replaces this pool only after the entire image passes validation.
    ///
    /// Discard handles from the abandoned timeline. Restoring an earlier image
    /// can cause those same slot and generation pairs to be issued again.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::from_snapshot`], leaving this pool intact.
    pub fn restore(&mut self, image: HandlePoolSnapshot) -> Result<(), PoolSnapshotError> {
        *self = Self::from_snapshot(image)?;
        Ok(())
    }

    /// Reuses the last released slot or appends a new slot at generation one.
    ///
    /// Returns `None` when all `u32` slots are occupied or retired.
    #[must_use]
    pub fn allocate(&mut self) -> Option<Handle<T>> {
        if let Some(slot) = self.free.pop() {
            let state = &mut self.slots[slot as usize];
            let SlotState::Free(generation) = *state else {
                unreachable!("only free slots enter the reuse list");
            };
            *state = SlotState::Occupied(generation);
            return Handle::from_parts(slot, generation);
        }
        let slot = u32::try_from(self.slots.len()).ok()?;
        self.slots.push(SlotState::Occupied(1));
        Handle::from_parts(slot, 1)
    }

    /// Checks that the slot has a live occupant with this generation.
    #[must_use]
    pub fn contains(&self, handle: Handle<T>) -> bool {
        matches!(self.slots.get(handle.slot() as usize),
            Some(SlotState::Occupied(generation)) if *generation == handle.generation())
    }

    /// Invalidates a live handle and returns `false` for stale or unknown handles.
    ///
    /// Releasing generation `u32::MAX` permanently retires the slot.
    #[must_use]
    pub fn release(&mut self, handle: Handle<T>) -> bool {
        if !self.contains(handle) {
            return false;
        }
        self.slots[handle.slot() as usize] = match handle.generation().checked_add(1) {
            Some(next) => {
                self.free.push(handle.slot());
                SlotState::Free(next)
            }
            None => SlotState::Retired,
        };
        true
    }
}
