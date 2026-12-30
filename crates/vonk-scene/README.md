# vonk-scene

Keep a level loaded while a pause menu occupies the top of a `SceneStack`.
Apply transitions between updates so the active scene can finish its work.

```rust
use vonk_scene::{SceneStack, Transition};

let mut scenes = SceneStack::default();
scenes.apply(Transition::Push("level"), |_, _| {});
scenes.apply(Transition::Push("pause"), |_, _| {});
assert_eq!(scenes.active().copied(), Some("pause"));
scenes.apply(Transition::Pop, |_, _| {});
assert_eq!(scenes.active().copied(), Some("level"));
```

Use the callback passed to `apply` to manage scene resources. Pushing pauses
the previous scene before loading the overlay. Popping unloads the overlay
before resuming the scene underneath. Clearing unloads from the top down.

For a single value with guarded changes, see [vonk-state](../vonk-state/README.md).

## Integration and checks

For `vonk_core::scene`, enable `simulation` or `world` on `vonk-core`.

```sh
cargo test --locked -p vonk-scene
```
