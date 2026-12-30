# Emberfall 2 · The Three Forges

Light the mountain forges by completing rows in a 9 × 16 kiln. Install the
[desktop prerequisites](../../README.md#games) and run from the workspace:

```sh
cargo run --locked --release -p emberfall2
```

Press **Enter** to play. Move with **Left/Right**, rotate with **Up**, and
descend with **Down**. **Space** locks at the gold outline. The next shape
appears on the right. A blocked spawn ends the campaign.

| Forge | Total rows | Starting kiln |
|---|---:|---|
| Sun Vale | 5 | Empty |
| Rain Spire | 10 | One slotted row |
| Mist Crown | 15 | Two staggered rows |

Each threshold opens a fresh kiln with faster gravity. Extra rows count
toward the next goal. Each lock earns five points per cell, 100 per row
and 75 per adjacent pair, multiplied by the current forge number.

You begin with three heat. Earn one per lock and one per row, up to six.
**W** spends three to suspend automatic descent for four seconds. You can
still move, rotate and drop. **Enter** spends six to purge the bottom row.
Venting earns no points or progress. A vent that would drop an overhang onto
the falling shape is rejected without spending heat.

**Esc** pauses or resumes. **S/L** save and load, **P** watches a replay,
**R** restarts from pause or the result screen, **M** mutes, **F11** toggles
fullscreen and **Q** quits. Menu items also accept mouse clicks. The default
`.emberfall2` directory can be overridden with `EMBERFALL2_HOME`. The game
uses separate recording and high-score identifiers from Emberfall.

## Rendering and verification

The board stays front-facing for precise placement. Vonk's `FilmRenderer`
draws indexed beveled meshes with animated lighting, an HDR glow pass and
the shared fullscreen shader. The software fallback draws flat gems.
The sky and seeded particle emitters follow recorded simulation time.
Heat costs use Vonk abilities; the session records ordered actions and idle
ticks at 60 Hz. The desktop mixer synthesizes movement, ability and result cues.

```sh
EMBERFALL2_SOFTWARE=1 cargo run --locked --release -p emberfall2
cargo run --locked -p emberfall2 --no-default-features -- --headless
EMBERFALL2_CAPTURE=target/ef2 cargo run --locked --release -p emberfall2 -- --headless
cargo test --locked -p emberfall2
cargo test --locked --release -p emberfall2 --test view -- --include-ignored
```

Headless mode saves a short replay to `smoke.vonkreplay`. Capture writes
`title.ppm` and `kiln.ppm`. The ignored test requires a graphics adapter.
The `session` suite plays through all three forges and checks the final
state after saving, loading and replaying the win.
