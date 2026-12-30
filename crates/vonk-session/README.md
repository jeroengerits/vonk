# vonk-session

## World rollback

Implement `Checkpointed` on a `Simulation` with cloneable commands. Capture
independent world images after flushing each tick. Include all state that can
affect the future: allocator generations and free order, components keyed by
stable entity parts, random streams, timers and pending effects. Restore into
a fresh world and resolve handles there. Images must compare exactly after
restoration. Keep tick execution deterministic and free of external side effects.

`Rollback::new(seed, window)` keeps up to `window` command batches and
`window + 1` full images in memory. Zero keeps only the current image.
Batch 1 advances boundary 0 to 1. Empty batches advance time too.

- `restore(t)` discards later history. `replay(t)` rebuilds it from the same inputs.
- `correct(t, commands)` replaces batch `t` and runs it and all later batches again.
- `reconcile(&checkpoint)` installs the authoritative state **after** `t`,
  replays from `t + 1` and drops history before `t`. Check stream identity,
  rules, schema and input bounds before accepting external images. A seed
  alone cannot identify a match.

Replay stages the suffix in memory before committing. Replace speculative
outcomes with the returned sequence and publish irreversible effects only
once confirmed. A rejected operation preserves live handles and history.
Successful restoration can invalidate handles. For corrections older than
the window, obtain a full resync or replay from the original seed. These
in-memory operations leave `Session` recordings and TCP protocols unchanged.

See the [ECS example](../vonk-core/examples/rollback.rs) and
[window and correction tests](src/rollback.test.rs).

## Multiplayer

For [ECS replication](../vonk-core/README.md#ecs-replication), pair
`Server::tick_with_world` and `Client::receive_with_world` throughout the
session. The server sends `VNW1` instead of `VNK1` on snapshot frames,
followed by the same tick, recipient and roster fields, then a big-endian
32-bit length and up to 1 MiB of application data. Hello and input frames
retain their original format. Player-only clients continue to use `tick`
and `receive`. Mixing snapshot modes fails validation.

A partial write keeps its original bytes until completion. A slow client
can miss ticks, so send complete images. The world callback must validate
and apply a frame atomically. An error disconnects the stream and leaves
the last confirmed player roster intact. Reconnect before retrying.

Enable `multiplayer` for `vonk_session::multiplayer`. Use a trusted network
or a secure tunnel. **TCP frames and resume tokens are plaintext.** Keep
the host on loopback for local play. There is no account authentication.

1. Call `Server::bind` and run `tick` on a dedicated fixed-rate loop.
   The callback receives the server-assigned player ID, the previous
   `[i32; 3]` position and one `[i8; 3]` command. Validate movement there.
   No client supplies an authoritative position or chooses its player ID.
2. `Client::connect` starts a handshake. Call `receive` before `send`.
   Keep blocking client I/O off the drawing thread. Each socket operation
   uses a three-second timeout. Server I/O is nonblocking.
3. Pass the same deterministic prediction function to `send` and `receive`.
   Draw the local `predicted()` position immediately. A snapshot confirms
   processed inputs; the client replays later commands over the server pose.
   Use `interpolate(id, fraction)` between the previous and current ticks
   for remote players. New entities appear immediately; missing ones vanish.
4. On transport failure, retain the client, call `reconnect` and `receive`.
   The host reserves the player's position and sequence for 600 ticks after
   removal. The same resume token replaces any older connection. Only pending
   inputs beyond the returned acknowledgement are resent. If the reservation
   expired, create a fresh client. A failed write already queued the command.

`VNK1` uses big-endian fields, a 28-byte hello, 16-byte command and 24-byte
snapshot header plus 28 bytes per connected player. Positions start at zero.
The host processes one command per player per tick, in player ID order.
The 32 slots include disconnected reservations. The client limits prediction
to 64 outstanding commands. The server keeps at most one partially sent
snapshot per connection and can skip ticks under backpressure. Replication
covers one position per player. Gameplay components remain game-owned.

Record a seeded game as an ordered batch of commands per tick. A `Session`
owns the live game and its recording. Playback starts from the original seed
and leaves the live game alone.

## Connect a game

Use `CommandTape` for a cursor over individual bytes. Use `Session` when empty
ticks and multiple commands in one tick must survive playback.

```rust
use vonk_session::CommandTape;

let mut tape = CommandTape::from_bytes(&[4, 8]);
assert_eq!(tape.step(), Some(4));
assert_eq!(tape.remaining(), 1);
tape.rewind();
assert_eq!(tape.remaining(), 2);
```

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

## Integration and checks

See [benchmark fixtures](BENCHMARKS.md) for the cost boundaries between
command playback, session reconstruction and file access.

For `vonk_core::session`, enable `session` on `vonk-core`.

```sh
cargo run --locked -p vonk-session --example branch
cargo test --locked -p vonk-session
```
