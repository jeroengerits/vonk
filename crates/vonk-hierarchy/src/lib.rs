//! Parent ECS entities and compose their local [`Affine2`] components on demand.
//!
//! ```
//! use vonk_ecs::World;
//! use vonk_hierarchy::{parent, reparent};
//! let mut world = World::default();
//! let root = world.spawn()?;
//! let child = world.spawn()?;
//! assert!(reparent(&mut world, child, Some(root)));
//! assert_eq!(parent(&world, child), Some(root));
//! # Ok::<(), vonk_ecs::Error>(())
//! ```
#![forbid(unsafe_code)]
use vonk_ecs::{Entity, World};
use vonk_math::Affine2;

struct Parent(Entity);

/// Returns the stored parent, including a stale handle if it was despawned.
pub fn parent(world: &World, entity: Entity) -> Option<Entity> {
    world.get::<Parent>(entity).map(|p| p.0)
}

/// Iterates direct children in ECS query order. Dead parents yield no children.
pub fn children(world: &World, entity: Entity) -> impl Iterator<Item = Entity> {
    let live = world.contains(entity);
    world
        .query::<Parent>()
        .filter_map(move |(child, p)| (live && p.0 == entity).then_some(child))
}

/// Changes the parent while keeping the local transform. `None` detaches the child.
///
/// Cycles, foreign handles and stale proposed ancestry return `false` without mutation.
pub fn reparent(world: &mut World, child: Entity, new_parent: Option<Entity>) -> bool {
    let mut cursor = new_parent;
    while let Some(node) = cursor {
        if node == child || !world.contains(node) {
            return false;
        }
        cursor = parent(world, node);
    }
    match new_parent {
        Some(p) => world.insert(child, Parent(p)).is_ok(),
        None => world.remove::<Parent>(child).is_ok(),
    }
}

/// Composes ancestors over local transforms, treating missing components as identity.
///
/// Returns `None` for a stale or foreign entity anywhere along the chain.
/// Detach surviving children with [`reparent`] after despawning their parent.
pub fn world_transform(world: &World, entity: Entity) -> Option<Affine2> {
    let mut cursor = Some(entity);
    let mut transform = Affine2::IDENTITY;
    while let Some(node) = cursor {
        if !world.contains(node) {
            return None;
        }
        if let Some(local) = world.get::<Affine2>(node) {
            transform = *local * transform;
        }
        cursor = parent(world, node);
    }
    Some(transform)
}
