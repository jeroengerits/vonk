# M06 · Play Emberfall

**Outcome:** Play an original falling-block puzzle from spawn through game over. Guide ember clusters into full rows in a nine-column kiln. Clearing adjacent rows together earns a heat bonus. Use a mix of two-, three- and five-cell clusters, a distinct charcoal and copper palette, and original artwork.

## Contract and ownership

- `games/emberfall` is a separate workspace package. `src/lib.rs` contains deterministic rules; a thin `src/main.rs` launches the host. Keep game rules out of the engine, and leave the sandbox unchanged.
- Use a 9 × 16 integer board, a seeded shuffled supply from M05, a next preview and checked movement and rotation. An action tick accepts an ordered slice of `Command` values. Domain results report locks, clears and game over. Expose read-only board, active cells, projected landing, score, level and next shape.
- M01–M04 connect through the game host. M07–M09 supply typography, effects and screen transitions. M10 can reconstruct the entire simulation from a seed and tick batches.

## Work and handoff

1. Write rule tests before the host: collision on every edge, blocked rotation with unchanged state, gravity and soft drop, hard drop, simultaneous compacting clears, scoring, faster levels and blocked spawn. Stop processing the current tick after lock so extra commands cannot move a new cluster.
2. Implement integer simulation with a bounded tick rate, saturating score and deterministic command order. Run repeated simulation with the same seed and compare complete state. Keep the model independently testable while the other packages are built.
3. Compose a logical RGB frame with the board, patterned tiles, landing outline, preview and HUD. Bind left/right, down, up to rotate and Space to drop. Connect the native window, input, fixed loop and frame presentation. Keep a finite `--headless` script and `--smoke` desktop path alongside normal interactive play.

## Acceptance

The frame order is poll events, route menus, advance eligible ticks, draw and present. Pass the same ordered batch to simulation and recording, even on empty ticks. Enable `desktop` by default for this game only. Run `cargo run --locked -p emberfall --no-default-features -- --headless` to prove the native adapter is optional.

`cargo test --locked -p emberfall` exercises the rules. `cargo run --locked -p emberfall -- --headless` must execute real game ticks, lock pieces, draw a frame and exit. `cargo run --locked -p emberfall -- --smoke` presents a finite native session. `cargo run --locked -p emberfall` starts interactive play. Record desktop prerequisites and controls in the game README.
