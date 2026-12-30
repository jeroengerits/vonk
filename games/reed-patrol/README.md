# Reed Patrol

Lead a three-ranger squad through Salt Marsh, Copper Inlet and Night Ferry. Destroy both gold antenna towers on each island, then board the boat on the east bank. Red patrol drones are optional targets.

```sh
cargo run --locked -p reed-patrol
```

Run from the workspace root with the [desktop prerequisites](../../README.md#build-from-source).

| Input | Order |
|---|---|
| Enter or left click | Deploy, resume, retry after a loss or continue after extraction |
| Left click terrain | Move in single file. Mint dots mark the route to the selected tile. |
| Hold right mouse | Fire at the cursor while moving. Keep it close to a drone or antenna. |
| Space | Detonate a pulse at the cursor, including over rocks. Three per mission. |
| P / R / Esc | Pause or resume / restart this mission / quit |

Rocks block direct fire. Bridges are the only crossings. Each ranger within 210 pixels with a clear shot adds one hit per volley. Pulses have the same range and clear incoming rounds within a 60-pixel radius. Try a pulse on the first drone from behind the rocks, then take the upper bridge. Drones shoot at your current position, so keep moving.

Every three hits cost a ranger and reduce your firepower. Extraction awards 50 points per remaining health segment, plus 500 per relay and 100 per drone. Each island replenishes the squad and charges. Retry preserves points from previous islands. The best score lasts until you quit.

The three maps use fixed patrol patterns at 60 simulation ticks per second. Terrain, characters and sound effects are generated in Rust. Losing focus pauses the mission. The game requires a mouse and keyboard.

## Checks

```sh
bash scripts/verify.sh --package reed-patrol
cargo run --locked -p reed-patrol -- --smoke
cargo run --locked -p reed-patrol --no-default-features -- --preview target/patrol.ppm
```

Smoke plays a short scripted order and presents a frame when desktop support is enabled. Preview writes a new PPM without opening a window. The `game` suite plays through all three islands; `main` checks input, focus and sound; `view` checks repeatable frames.
