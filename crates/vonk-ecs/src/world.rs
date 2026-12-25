use crate::{
    Entity,
    entity::Kind,
    storage::{Erased, Storage},
};
use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
};
use vonk_id::{Handle, HandlePool, HandlePoolSnapshot, PoolSnapshotError, SlotState};
/// Failures that leave the requested operation unapplied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// No allocatable entity slots remain.
    Exhausted,
    /// The handle was released or belongs to another world.
    Stale,
    /// A query would read and write the same component type.
    Aliased,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Exhausted => "entity slots exhausted",
            Self::Stale => "foreign or stale entity",
            Self::Aliased => "conflicting component access",
        })
    }
}
impl std::error::Error for Error {}
/// Owns entities and their components. Queries always visit lower slots first.
pub struct World {
    domain: u64,
    pool: HandlePool<Kind>,
    pub(crate) live: Vec<Option<Entity>>,
    pub(crate) stores: HashMap<TypeId, Box<dyn Erased>>,
}
impl Default for World {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let domain = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("world identifiers exhausted");
        Self {
            domain,
            pool: HandlePool::default(),
            live: vec![],
            stores: HashMap::new(),
        }
    }
}
impl World {
    /// Allocates a component-free entity.
    /// # Errors
    /// Returns [`Error::Exhausted`] when no slot can be allocated.
    pub fn spawn(&mut self) -> Result<Entity, Error> {
        let e = Entity(self.domain, self.pool.allocate().ok_or(Error::Exhausted)?);
        if e.index() == self.live.len() {
            self.live.push(Some(e));
        } else {
            self.live[e.index()] = Some(e);
        }
        Ok(e)
    }
    /// Checks ownership as well as generation.
    pub fn contains(&self, e: Entity) -> bool {
        e.0 == self.domain && self.pool.contains(e.1)
    }
    /// Drops all attached components before releasing the slot.
    /// # Errors
    /// Returns [`Error::Stale`] for foreign or dead entities.
    pub fn despawn(&mut self, e: Entity) -> Result<(), Error> {
        if !self.contains(e) {
            return Err(Error::Stale);
        }
        for s in self.stores.values_mut() {
            s.erase(e);
        }
        self.live[e.index()] = None;
        let released = self.pool.release(e.1);
        debug_assert!(released);
        Ok(())
    }
    /// Replaces a component, returning its prior value if present.
    /// # Errors
    /// Returns [`Error::Stale`] for foreign or dead entities.
    pub fn insert<T: 'static>(&mut self, e: Entity, v: T) -> Result<Option<T>, Error> {
        if !self.contains(e) {
            return Err(Error::Stale);
        }
        let s = self
            .stores
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(Storage::<T>::new()));
        Ok((s.as_mut() as &mut dyn Any)
            .downcast_mut::<Storage<T>>()
            .expect("store keyed by component type")
            .insert(e, v))
    }
    /// Detaches a component if present.
    /// # Errors
    /// Returns [`Error::Stale`] for foreign or dead entities.
    pub fn remove<T: 'static>(&mut self, e: Entity) -> Result<Option<T>, Error> {
        if !self.contains(e) {
            return Err(Error::Stale);
        }
        Ok(self.store_mut::<T>().and_then(|s| s.remove(e)))
    }
    pub(crate) fn store<T: 'static>(&self) -> Option<&Storage<T>> {
        (self.stores.get(&TypeId::of::<T>())?.as_ref() as &dyn Any).downcast_ref()
    }
    fn store_mut<T: 'static>(&mut self) -> Option<&mut Storage<T>> {
        (self.stores.get_mut(&TypeId::of::<T>())?.as_mut() as &mut dyn Any).downcast_mut()
    }
    /// Returns `None` for missing components, foreign or released entities.
    pub fn get<T: 'static>(&self, e: Entity) -> Option<&T> {
        self.store::<T>()?.get(e)
    }
    /// Borrows an existing component exclusively, or returns `None` for missing or stale data.
    pub fn get_mut<T: 'static>(&mut self, e: Entity) -> Option<&mut T> {
        self.store_mut::<T>()?.get_mut(e)
    }
    /// Captures allocator state only. Save components separately at a completed tick.
    pub fn snapshot(&self) -> HandlePoolSnapshot {
        self.pool.snapshot()
    }
    /// Builds a fresh world with matching live slots and no components.
    /// # Errors
    /// Rejects inconsistent generations and free lists. Bound input lengths before decoding.
    pub fn restore(image: HandlePoolSnapshot) -> Result<Self, PoolSnapshotError> {
        let mut w = Self::default();
        w.live = image
            .slots
            .iter()
            .enumerate()
            .map(|(i, s)| match s {
                SlotState::Occupied(g) => {
                    Handle::from_parts(i as u32, *g).map(|h| Entity(w.domain, h))
                }
                _ => None,
            })
            .collect();
        w.pool = HandlePool::from_snapshot(image)?;
        Ok(w)
    }
    /// Maps saved parts into this world only if that generation is live.
    pub fn resolve(&self, (slot, generation): (u32, u32)) -> Option<Entity> {
        let e = Entity(self.domain, Handle::from_parts(slot, generation)?);
        self.contains(e).then_some(e)
    }
}
