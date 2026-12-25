# Lantern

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
