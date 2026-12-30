//! Parent ECS entities and compose their local [`Affine2`] components on demand.
//!
//! Keep local transforms on entities. Resolve the world transform after
//! reparenting, and handle a missing ancestor before placing a child in the
//! render list.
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

/// Composes local [`Affine2`] components from the entity up to the root.
///
/// Each level applies `parent * local`, preserving shear. A missing component
/// contributes the identity; a stale or foreign handle anywhere in the chain
/// returns `None`. Despawning a parent leaves its children alive.
///
/// # Examples
///
/// Detach a surviving child to make its local transform its world transform.
///
/// ```
/// use vonk_ecs::World;
/// use vonk_hierarchy::{reparent, world_transform};
/// use vonk_math::{Affine2, Vector2};
///
/// let mut world = World::default();
/// let ship = world.spawn()?;
/// let light = world.spawn()?;
/// let local = Affine2 { translation: Vector2::new(0.0, 2.0), ..Affine2::IDENTITY };
/// world.insert(light, local)?;
/// assert!(reparent(&mut world, light, Some(ship)));
/// world.despawn(ship)?;
/// assert_eq!(world_transform(&world, light), None);
/// assert!(reparent(&mut world, light, None));
/// assert_eq!(world_transform(&world, light), Some(local));
/// # Ok::<(), vonk_ecs::Error>(())
/// ```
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
