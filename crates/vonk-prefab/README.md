# vonk-prefab

Define an entity tree once and spawn a fresh copy for each instance. Each
node holds a recipe for cloning its components into an [ECS world](../vonk-ecs/README.md).

## Spawn two ships with attached lights

```rust
use vonk_ecs::World;
use vonk_prefab::Prefab;

#[derive(Clone)]
struct Hull(u32);

let ship = Prefab::default()
    .with(Hull(100))
    .child(Prefab::default().with("light"));
let mut world = World::default();
let first = ship.spawn(&mut world).unwrap();
let second = ship.spawn(&mut world).unwrap();
assert_ne!(first, second);
assert_eq!(world.get::<Hull>(second).unwrap().0, 100);
```

`spawn` returns the root. Use [`children`](../vonk-hierarchy/README.md) to
find its direct descendants. Adding the same component type twice keeps the
last value. Components that clone shared references still share their data.
