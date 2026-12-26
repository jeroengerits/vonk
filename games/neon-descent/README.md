# Neon Descent

Run `cargo run --locked --release -p neon-descent` from the workspace root.
See the [desktop prerequisites](../../README.md#games).

Steer around the tunnel with **Left / Right**. From the bottom, Right moves
toward the right wall. Follow the gold crystal through the opening between
the white edges. A clear gate scores 100 points and a crystal adds 50.
Three hits end the run. The gates speed up, rotate and narrow as you go.
The tunnel cycles through Ion, Sol and Echo every six gates.

Collect three crystals and press **Space** for 100 ticks of shielded flight
at extra speed. Each gate is worth 200 points while shielded.

- **Enter** launches or retries. **R** also retries after a crash.
- **P** pauses or resumes. Losing focus pauses the game.
- **Esc** returns to the hangar. **Left / Right** select unlocked ships there.
- **M** toggles sound. **Q** quits.

The Manta unlocks at 600 points and the Viper at 1800. All ships have the
same handling. Best scores are saved on crash, return to hangar or exit in
`~/.vonk/neon-descent/best.nd`. Set `NEON_DESCENT_HOME` to change the directory.

Run `cargo test --locked -p neon-descent` for simulation, input, rendering,
storage and desktop tests. Append `-- --verify` to the launch command to
present an automated run through a crash without accessing your score.
