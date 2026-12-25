use crate::{Entity, Error, World};
type Change = Box<dyn FnOnce(&mut World) -> Result<(), Error>>;
/// Structural changes queued in submission order.
#[derive(Default)]
pub struct Commands(Vec<Change>);
impl Commands {
    /// Creates an entity with its first component at flush time.
    pub fn spawn<T: 'static>(&mut self, value: T) {
        self.0.push(Box::new(move |w| {
            let e = w.spawn()?;
            w.insert(e, value)?;
            Ok(())
        }));
    }
    /// Releases an entity at the phase boundary.
    pub fn despawn(&mut self, e: Entity) {
        self.0.push(Box::new(move |w| w.despawn(e)));
    }
    /// Defers attachment or replacement until the phase ends.
    pub fn insert<T: 'static>(&mut self, e: Entity, v: T) {
        self.0.push(Box::new(move |w| w.insert(e, v).map(drop)));
    }
    /// Defers removal; a missing component on a live entity is harmless.
    pub fn remove<T: 'static>(&mut self, e: Entity) {
        self.0.push(Box::new(move |w| w.remove::<T>(e).map(drop)));
    }
    /// Drains the queue, collecting failures in order and continuing after stale targets.
    pub fn flush(&mut self, w: &mut World) -> Vec<Error> {
        self.0.drain(..).filter_map(|f| f(w).err()).collect()
    }
}
