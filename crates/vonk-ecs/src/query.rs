use crate::{Entity, Error, World, storage::Storage};
use std::any::{Any, TypeId};
impl World {
    /// Visits all entities with `T` in ascending slot order.
    pub fn query<T: 'static>(&self) -> impl Iterator<Item = (Entity, &T)> {
        let s = self.store::<T>();
        self.live
            .iter()
            .flatten()
            .filter_map(move |&e| Some((e, s?.get(e)?)))
    }
    /// Visits the intersection in ascending slot order.
    pub fn join<A: 'static, B: 'static>(&self) -> impl Iterator<Item = (Entity, &A, &B)> {
        let b = self.store::<B>();
        self.query::<A>()
            .filter_map(move |(e, a)| Some((e, a, b?.get(e)?)))
    }
    /// Mutates `A` while reading `B` in ascending slot order.
    /// # Errors
    /// Returns [`Error::Aliased`] before iteration if the types coincide.
    pub fn each_mut<A: 'static, B: 'static>(
        &mut self,
        mut visit: impl FnMut(Entity, &mut A, &B),
    ) -> Result<(), Error> {
        let (a, b) = (TypeId::of::<A>(), TypeId::of::<B>());
        if a == b {
            return Err(Error::Aliased);
        }
        let [Some(a), Some(b)] = self.stores.get_disjoint_mut([&a, &b]) else {
            return Ok(());
        };
        let a = (a.as_mut() as &mut dyn Any)
            .downcast_mut::<Storage<A>>()
            .expect("store keyed by A");
        let b = (b.as_ref() as &dyn Any)
            .downcast_ref::<Storage<B>>()
            .expect("store keyed by B");
        for &e in self.live.iter().flatten() {
            if let (Some(x), Some(y)) = (a.get_mut(e), b.get(e)) {
                visit(e, x, y);
            }
        }
        Ok(())
    }
}
