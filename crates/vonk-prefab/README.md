# vonk-prefab

## Persist a hierarchy

Enable `document` (`scene-file` through core). Register one stable name per
cloneable component type with `Registry::register`. For a single entity
without its descendants use `Registry::capture_entity`, as in
[ECS replication](../vonk-core/README.md#ecs-replication). Use `Registry::capture`
on a live root, then `SceneDocument::encode` to produce JSON. Only registered
components persist. Keep runtime handles transient. Use finite numbers and
types that round-trip through JSON without changing values or field names.

Version 1 stores a single tree in preorder. The first node has depth zero.
Depth can increase by one per node, up to 64. The file limit is 8 MiB and
the node limit is 65,536. See the [example scene](../vonk-core/examples/village.json).

Use `SceneDocument::decode`, edit `nodes[i].components`, then call
`Registry::compile` before saving edits or spawning. Compilation rejects
unknown component names and lossy typed conversions. Spawn the returned
`Prefab` repeatedly for independent copies. Capture follows ECS slot order,
so sibling order may change when reusing slots.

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

## Integration and checks

For `vonk_core::prefab`, enable `prefab` on `vonk-core`.

```sh
cargo test --locked -p vonk-prefab
```
