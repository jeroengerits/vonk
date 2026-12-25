# Emberfall

Arrange falling clusters in a 9 × 16 kiln. Fill a row to clear it. Clear
neighboring rows together for a heat bonus. The run ends when the next
cluster has no room to enter.

## Play

Use Rust 1.101 or newer. Run these commands from the workspace root.
On macOS, install system SDL2 and pkg-config with `brew install sdl2 pkgconf`.
Other desktop builds compile bundled SDL2 and require CMake and a C compiler.
The desktop build uses the [SDL licenses](../../crates/vonk-window/NOTICES.md).

```sh
cargo run --locked -p emberfall
```

| Key | Action |
|---|---|
| Up / Down, Enter | Select and activate a menu item |
| Left / Right | Move the falling cluster |
| Up | Rotate clockwise if there is room |
| Down | Descend one row; hold to repeat |
| Space | Drop to the outlined landing position and lock |
| Esc | Pause, resume or leave playback |
| S / L | Save the current run / load the saved run |
| P | Watch the current run from its start, or leave playback |
| R | Restart from pause or game over |
| M / F11 / Q | Toggle sound / toggle fullscreen / quit |

The next cluster comes from a shuffled supply of six shapes, each made of
two, three or five cells. Locking earns five points per cell, 100 per cleared
row and 75 per adjacent pair of cleared rows. Multiply the total by the level
before the clear. Every five rows the level rises. Gravity starts at one row
every 36 ticks and speeds up by three ticks per level down to six ticks.
The simulation runs at 60 ticks per second. Losing focus pauses live play.
Sound is optional.

## Save and resume

Press **S** during play or choose **Save** while paused. Press **L** to
replace the current run with the saved one. Save before quitting if you want
to continue. Playback runs separately, leaving the live game suspended.
Loading an earlier save and continuing creates a new history from that point.

Files live in `~/.emberfall` by default. Set `EMBERFALL_HOME` to use another
writable directory. On Windows the default uses `USERPROFILE` if `HOME` is unset.

- `run.vonkreplay` stores the seed, rules and ordered commands for every tick,
  including idle ticks. The recording holds up to two hours of simulation and
  64 commands per tick. Loading validates the [portable replay](../../crates/vonk-event/FORMAT.md)
  and reconstructs the game before replacing the current session.
- `best.bin` holds the highest score separately. `best.bin.lock` coordinates
  writers; the operating system releases the lock when a writer exits.
  A damaged score file is preserved. Move it aside to start a new score record.
- `smoke.vonkreplay` belongs to the headless check and can be deleted.

## Verify

```sh
cargo test --locked -p emberfall
cargo run --locked -p emberfall --no-default-features -- --headless
cargo run --locked -p emberfall --no-default-features -- --verify-save
cargo run --locked -p emberfall -- --smoke
```

The headless check drops two clusters, draws a 640 × 480 RGB frame, writes
the test recording and compares playback with the live state. `--verify-save`
opens that recording in a separate process. `--smoke` presents the title and
gameplay frames, then exits. For a desktop check on a machine without a display
or speakers, set `SDL_VIDEODRIVER=dummy` and `SDL_AUDIODRIVER=dummy`.
