# Replay and checkpoint compatibility

The [replay example](../crates/vonk-core/examples/replay/session.rs) restores
a checkpoint and replays the remaining inputs on a fresh event bus.

```sh
cargo run --locked -p vonk-core --example replay
```

Add `--features collision,spatial` to run the collision and index queries.
The game converts each `Id<Body>` to a `u64` when it accesses the index.

## What the checkpoint covers

The game owns two version-one records. Each has a 1,024-byte payload limit
and uses the [frame layout](../crates/vonk-serialization/README.md).

* `HITS`: stream ID (`u64`), length-prefixed canonical event header, count
  (`u8`) and that many length-prefixed `TickBatch` values. Header settings
  freeze the 10 ns step and starting health. Phase zero admits one damage
  byte (schema 1, version 1) or an empty tick.
* `LIFE`: stream ID (`u64`), exclusive revision (`u8`), last tick (`u64`),
  event prefix CRC-32C (`u32`), health, deaths and alarms (`u8` each), trace
  count and deadline (`u64` each). A single target exists at generation one;
  zero health implies it was released. Games with dynamic allocation must
  persist generator and pool snapshots, including free-list order.

The [compatibility tests](../crates/vonk-core/src/lib.test.rs) check both
records byte for byte, wrap `LIFE` in a snapshot and compare the saved
replay suffix with `HITS`. The [recording archive](../crates/vonk-recording/FORMAT.md)
has its own version. CRC-32C detects accidental damage. Authenticate
untrusted input separately.

Before resuming, the game checks the recorded prefix against the saved
game state. Reconstruction emits no external effects. At revision 1 the
target has 18 HP. A lethal hit causes one death and an alarm on empty
tick 123. Replacing that hit with five damage leaves 13 HP.
