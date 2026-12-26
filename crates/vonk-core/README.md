# vonk-core

Start here to combine Vonk systems in one game. The default `standard`
feature includes simulation, persistence, rendering, audio, input and game
rules. You can run a simulation without opening a window.

## Choose world building modules

Each feature exposes a module with the same name. For example, a headless
transport simulator under `games/<name>` can enable just the modules it uses:

```toml
[dependencies]
vonk-core = { path = "../../crates/vonk-core", default-features = false, features = ["network", "graph", "routing", "flow"] }
```

Use `vonk_core::network` for editable junctions. Map live junctions to dense
indices when building a `vonk_core::graph` snapshot. Give `vonk_core::routing`
travel costs and `vonk_core::flow` separate capacities. Preserve the order of
parallel edges so a closure can target one road. Rebuild the snapshot and
invalidate cached trips after edits.

For terrain generation combine `noise`, `terrain` and `chunk`. Use `field`
for local influence, `camera` for navigation and `region`, `placement`, `snap`
and `spline` for editing. Use `resource` for physical quantities and `ledger`
for payments. The six modules `camera`, `field`, `network`, `region`, `snap`
and `spline` also enable `math`. All fifteen are included in `full`.

## Drive a simulation clock

```rust
use vonk_core::time::FixedStep;

let mut clock = FixedStep::new(10_000_000, 4).unwrap();
assert_eq!(clock.advance(25_000_000).unwrap(), 2);
assert_eq!(clock.advance(5_000_000).unwrap(), 1);
```

The clock carries five milliseconds into the next frame. Consume one batch
of [input](../vonk-input/README.md) per tick. For deterministic replay,
record each batch with [vonk-session](../vonk-session/README.md).

## Pick a build

- Add `desktop` for a window and follow the [SDL2 setup](../vonk-window/README.md).
- Add `prefab` for entity trees, `render3d` for depth-tested rendering or
  `debug-tools` for [overlays and stepping](../vonk-debug/README.md).
- To trim dependencies, disable default features and select groups from the
  [feature table](../../README.md#reuse-the-game-systems). For example,
  `session` includes simulation and recording. Add `audio` explicitly for
  sound when building a minimal desktop game.

Run the [replay](examples/replay/main.rs), [platform](examples/platform.rs)
and [cube](examples/cube.rs) examples from the workspace root:

```sh
cargo run --locked -p vonk-core --example replay
cargo run --locked -p vonk-core --features prefab --example platform
cargo run --locked -p vonk-core --features render3d --example cube
```
