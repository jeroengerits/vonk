# vonk-hierarchy

Attach one [ECS entity](../vonk-ecs/README.md) to another and compute an
entity's world transform from its ancestors.

## Attach a lamp to a moving platform

```rust
use vonk_ecs::World;
use vonk_hierarchy::{parent, reparent};

let mut world = World::default();
let platform = world.spawn().unwrap();
let lamp = world.spawn().unwrap();
assert!(reparent(&mut world, lamp, Some(platform)));
assert!(!reparent(&mut world, platform, Some(lamp)));
assert_eq!(parent(&world, lamp), Some(platform));
```

`reparent` preserves the local transform. Pass `None` to detach. A cycle
leaves the previous relationship intact.

`world_transform` composes `parent * local` using `vonk_math::Affine2`.
Missing transforms contribute the identity. A despawned ancestor can leave
a stale link, so handle `None` when resolving the chain.

## Integration and checks

For `vonk_core::hierarchy`, enable `hierarchy` on `vonk-core`.

```sh
cargo test --locked -p vonk-hierarchy
```
