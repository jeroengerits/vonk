//! Build reusable entity trees from cloneable ECS components.
//!
//! Treat a prefab as a template. Spawn once per instance and keep the returned
//! entity for later edits. Use owned component values for state that instances
//! must change independently.
//!
//! ```
//! use vonk_ecs::World;
//! use vonk_prefab::Prefab;
//! let mut world = World::default();
//! let template = Prefab::default().with(100_u32).child(Prefab::default().with("child"));
//! let root = template.spawn(&mut world)?;
//! assert_eq!(world.get::<u32>(root), Some(&100));
//! # Ok::<(), vonk_ecs::Error>(())
//! ```
#![forbid(unsafe_code)]
#[cfg(feature = "document")]
mod document;
#[cfg(feature = "document")]
pub use document::{DocumentError, Registry, SceneDocument, SceneNode, Value};
use std::rc::Rc;
use vonk_ecs::{Entity, Error, World};
use vonk_hierarchy::reparent;

type Insert = Rc<dyn Fn(&mut World, Entity) -> Result<(), Error>>;

/// A single root, optionally with descendants. Clones share component recipes.
#[derive(Clone, Default)]
pub struct Prefab {
    components: Vec<Insert>,
    children: Vec<Self>,
}

impl Prefab {
    /// Clones a value onto each new root. Later values of the same type win.
    ///
    /// Values follow their own `Clone` semantics, including any shared references.
    #[must_use]
    pub fn with<T: Clone + 'static>(mut self, value: T) -> Self {
        self.components.push(Rc::new(move |world, e| {
            world.insert(e, value.clone()).map(|_| ())
        }));
        self
    }

    /// Appends a nested template in spawn order.
    #[must_use]
    pub fn child(mut self, template: Self) -> Self {
        self.children.push(template);
        self
    }

    /// Instantiates the tree in depth-first order and returns its root.
    ///
    /// Each child receives its own entity and a link to its immediate parent.
    /// Use [`vonk_hierarchy::children`] to find direct descendants. Their query
    /// order follows ECS slots, which may be reused across spawns.
    ///
    /// # Errors
    /// Propagates ECS allocation or insertion errors after removing all newly
    /// created entities. Allocator generations can still advance.
    ///
    /// # Panics
    /// If a component's [`Clone::clone`] panics, the world may retain a
    /// partially instantiated tree. Cleanup applies only to returned errors.
    pub fn spawn(&self, world: &mut World) -> Result<Entity, Error> {
        let mut spawned = Vec::new();
        let result = self.instantiate(world, &mut spawned);
        if result.is_err() {
            for entity in spawned.into_iter().rev() {
                let _ = world.despawn(entity);
            }
        }
        result
    }

    fn instantiate(&self, world: &mut World, spawned: &mut Vec<Entity>) -> Result<Entity, Error> {
        let root = self.spawn_node(world, spawned)?;
        let mut pending = Vec::new();
        pending.extend(self.children.iter().rev().map(|child| (child, root)));
        while let Some((template, parent)) = pending.pop() {
            let entity = template.spawn_node(world, spawned)?;
            if !reparent(world, entity, Some(parent)) {
                return Err(Error::Stale);
            }
            pending.extend(template.children.iter().rev().map(|child| (child, entity)));
        }
        Ok(root)
    }

    fn spawn_node(&self, world: &mut World, spawned: &mut Vec<Entity>) -> Result<Entity, Error> {
        let entity = world.spawn()?;
        spawned.push(entity);
        for insert in &self.components {
            insert(world, entity)?;
        }
        Ok(entity)
    }
}
