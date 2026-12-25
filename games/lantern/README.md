# Lantern

## Inspect a replay

Use the same `LANTERN_HOME` directory for both commands. For a fresh recording,
enter `ddssddp` in the first run, then `q`. This saves six turns.

```sh
cargo run --locked -p lantern --features debug-tools
cargo run --locked -p lantern --features debug-tools -- '--inspect=e<'
```

The inspector shows turn six, then reconstructs turn five from the original seed.
`>` advances one turn, `<` requests the preceding turn, `e` requests the end,
`.` continues a pending seek and `c` cancels it. Each character processes up to
32 turns. Inspection runs on an independent playback and leaves the save unchanged.

With `debug-tools`, saving also writes `mine.vdg` beside `mine.vonkreplay`. Its
56-byte VDG1 header identifies the simulation, rules, rate, seed, turn count and
ordered input batches. Each turn adds eight bytes for positions, key and turn count,
up to 32,824 bytes for 4,096 turns. Missing, truncated or unrelated files disable
comparison. A mismatch stops inspection and reports the first affected turn,
encoded commands and expected and actual digests. Normal replay still works without
the diagnostic file.

## Play

Find the key (`K`) and reach the exit (`E`) before the guardian (`G`) catches
you (`@`). The guardian moves one square along a shortest path every second
turn. Walking into a wall (`#`) costs a turn. Fewer turns win.

```sh
cargo run --locked -p lantern
```

Type one or more actions and press Enter. Use **WASD** to move, **.** to
wait, **P** to save, **L** to load, **R** to replay the save, and **Q** to
quit. For a complete example, enter `ddssddp` and then `rwwdddd`.

`LANTERN_HOME` overrides `~/.lantern`. A save replaces `mine.vonkreplay`;
`best.bin` stores the fewest turns. Replay leaves the live game untouched.

The [game](src/main.rs) uses `runtime::advance` once per action and
`session::Session` to record turns. `board` supplies neighbors, `pathfinding`
routes the guardian around walls, and `animation` samples the light on each
turn. `storage` and `score` maintain a lowest-value record. The
[process test](src/main.test.rs) checks saving, resuming, replay, victory,
capture and record persistence across launches.
