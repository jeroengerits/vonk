# vonk-debug

Inspect a running game with timing samples, debug shapes and fixed-step
controls. Through `vonk-core`, enable `debug-tools` and import `vonk_core::debug`.

## Advance exactly one tick

```rust
use vonk_debug::{Action, Advance, Controls};

let mut controls = Controls::default();
controls.apply(Action::Pause);
controls.apply(Action::Step);
assert_eq!(controls.advance(500_000_000), Advance::Steps(1));
assert_eq!(controls.advance(500_000_000), Advance::Steps(0));
controls.apply(Action::Resume);
assert_eq!(controls.advance(500_000_000), Advance::Elapsed(0));
```

Handle debugger actions before advancing the game clock. The first interval
after resuming is discarded so time spent paused cannot cause a burst of
updates. Keep debug controls out of recorded gameplay commands.

## Try it in Ricochet

```sh
cargo run --locked -p ricochet --features sprites,debug-tools,ecs
```

From the workspace root, run the command and launch the ball. Press **Up**
for timings, **L** for collision shapes and **S** for brick candidates.
Press **R** to pause, **Down** to step and **R** to resume. For saved runs,
see [Lantern's replay instructions](../../games/lantern/README.md).
