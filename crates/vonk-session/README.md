# vonk-session

Record a seeded game as an ordered batch of commands per tick. A `Session`
owns the live game and its recording. Playback starts from the original seed
and leaves the live game alone.

## Connect a game

1. Implement [`Simulation`](src/lib.rs). Choose a stable `GAME` identifier
   and a `SCHEMA` for the rules and command encoding.
2. Make `start(seed)` reproducible. Assign each command a byte and make
   `decode` reverse `encode`. Reject unknown codes.
3. Call `Session::tick` once per simulation step. Pass `&[]` when the game
   advances without input. A frame with no simulation update needs no tick.
4. Use `save` and `load` for persistence and `replay` to inspect a run.
   Change the schema when old commands would produce different results.

## Try a round trip

Read [Emberfall's adapter](../../games/emberfall/src/session.rs), then run
these commands in order from the workspace root. The second process checks
the recording written by the first.

```sh
cargo run --locked -p emberfall --no-default-features -- --headless
cargo run --locked -p emberfall --no-default-features -- --verify-save
```

For stream formats, snapshots and storage backends, see
[vonk-recording](../vonk-recording/README.md).
