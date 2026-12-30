# Measuring command playback

`Checkpointed` and `Rollback` cases use the score simulation with 16
retained batches. Replays start after boundary eight; correction replaces
batch nine with empty input. Each mutating case starts from fresh history.

The `multiplayer` feature also compiles loopback transport and prediction
benchmarks. Connection cases require local sockets and available ephemeral ports.

The [benchmark target](benches/vonk-session/main.rs) separates a byte
cursor from the cost of recording and reconstructing a simulation.

The [score simulation](tests/support/score.rs) is shared with the
[contract tests](src/lib.test.rs). Starting at 7, adding one then doubling
produces 16. Reversing the commands produces 15. An idle tick advances the
tick count while preserving the score. The simulation finishes at tick 64.

| Case | Fixture and scope |
|---|---|
| `CommandTape` | Read access and restoration start after one of 128 bytes has been consumed. The remaining count is 127; restoration still sums all 128 bytes. Push and step start at zero. Rewind starts at one. |
| `Simulation` | Encode and decode the double command, apply the ordered pair to a fresh score, and check completion on the final state. |
| `Session/tick` | Append a two-command batch to a fresh session. |
| `Session/replay` | Build playback for 64 ticks alternating two commands and an empty batch. |
| `Playback/step` | Advance once, with playback construction outside the measurement. |
| `Playback/game`, `Playback/progress`, `Playback/pending` | Inspect the cursor after one step: score 16, progress 1 of 64, next batch empty. |
| `Playback/recording` | Visit all 64 batches after one step and sum their command counts. The tests compare the full slices, including idle ticks. |
| `Session/save`, `Session/load` | Replace or reconstruct a replay in a temporary directory. These include file I/O and depend on the filesystem cache. |

Compile from the workspace root with `cargo check --locked -p vonk-session --benches`.
For an explicitly requested measurement of playback alone, use
`cargo bench --locked -p vonk-session --bench vonk-session -- Playback/step`.
