# vonk-debug

## Capture a profile

```sh
cargo run --locked -p vonk-core --no-default-features --features debug-tools,gltf --example profile -- target/profile.json
```

Open the file in a Chrome Trace Event viewer such as Perfetto. The example
uses a native graphics adapter, compares the first frame with an ordinary
draw, then writes a trace of twelve animated frames. The output path is
overwritten. The example needs no window.

Use one `Profile` per capture on a single thread. `scope` records elapsed
host time including nested calls and waits. `gpu` records a device duration
in nanoseconds when the result arrives. Timing the host readback includes
queueing and synchronization. `memory` takes a live byte count from the
caller. Supply consistent resource names and sample after release as well
as allocation. These counters only cover instrumented resources.

The ring retains the last N completed events. The top-level `dropped`
field counts discarded events. `trace_json` sorts by start time and
allocates the export separately. Keep export outside measured work.
The [renderer](../vonk-render/README.md#gpu-pass-timing) can omit a device
sample even when host spans and memory samples are available.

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

## Integration and checks

For `vonk_core::debug`, enable `debug-tools` on `vonk-core`.

```sh
cargo test --locked -p vonk-debug
```
