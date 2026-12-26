# Replay and checkpoint compatibility

## Running and restoring a game

`cargo run --locked -p vonk-core --example replay` runs a self-contained
[game](../crates/vonk-core/examples/replay/session.rs). Time, ID and config each have no runtime
dependencies. Serialization and recording use [vonk-checksum](../crates/vonk-checksum/README.md).
The example uses the `collection` and `string` exports. Add `--features collision,spatial`
to include the collision and spatial index demonstration. The [optional 3D
feature](3d.md) exposes rendering and math independently of these queries.
Spatial keys remain `u64`; the game maps an
`Id<Body>` to its numeric key at the index boundary. Sandbox stays empty.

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

The [compatibility tests](../crates/vonk-core/src/lib.test.rs) pin both
records, put `LIFE` inside an event snapshot and compare a saved replay's
suffix with `HITS`. The outer event archive has its own format. Checksums
detect damage; they do not establish trust. The example verifies the bounded
prefix against the gameplay fields, creates a fresh bus and runs only the
remaining ticks. Rebuilding emits no external effects. At revision 1 the
target has 18 HP. The lethal branch ends at zero with one death and an
alarm on the empty tick 123. A corrected hit of five leaves 13 HP.
