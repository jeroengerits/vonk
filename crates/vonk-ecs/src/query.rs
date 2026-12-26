use crate::{Entity, Error, World};
use std::any::TypeId;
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
    ///
    /// Only entities with both components reach `visit`. A missing component
    /// store is an empty match. Changes are visible to the next query.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_ecs::World;
    /// struct Position(i32);
    /// struct Speed(i32);
    ///
    /// let mut world = World::default();
    /// let ship = world.spawn()?;
    /// world.insert(ship, Position(10))?;
    /// world.insert(ship, Speed(-3))?;
    /// world.each_mut::<Position, Speed>(|_, pos, speed| pos.0 += speed.0)?;
    /// assert_eq!(world.get::<Position>(ship).map(|pos| pos.0), Some(7));
    /// # Ok::<(), vonk_ecs::Error>(())
    /// ```
    ///
    /// # Errors
    /// Returns [`Error::Aliased`] before iteration if the types coincide.
    ///
    /// # Panics
    /// If `visit` panics, mutations already made by the callback remain in the world.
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
        let a = a.typed_mut::<A>();
        let b = b.typed::<B>();
        for &e in self.live.iter().flatten() {
            if let (Some(x), Some(y)) = (a.get_mut(e), b.get(e)) {
                visit(e, x, y);
            }
        }
        Ok(())
    }
}
