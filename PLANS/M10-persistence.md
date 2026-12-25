# M10 · Continue a saved run and replay it

**Outcome:** A player can save a live session, quit, reopen it, continue deterministically and watch the recorded commands. The best score persists across sessions.

## Contract and ownership

Use the existing `vonk-event` journal and portable replay format plus `vonk-serialization` for a versioned high-score record. Keep the adapter in `games/emberfall`. Save one input batch per simulated tick, including empty ticks. Store a stable game ID, rules version, seed, tick rate and command schema. Menu delays, raw OS events and audio are excluded.

## Work and handoff

1. Test a known seed and command trace with empty ticks. Compare uninterrupted play with reconstruction at an intermediate save and continuation through the same suffix. Assert equality of board, active and next clusters, gravity, random state, level and score.
2. Validate every command, tick sequence, version, header and length before replacing the active session. Use bounded reads and private reconstruction, retaining the prior game on corruption or unsupported rules. Keep the recording and live model consistent if an append fails. Use atomic save replacement and a separate high-score file. Never lower a previous best on restart or load.
3. Add save, load and replay controls. Play recorded batches at game speed into a separate view, suppressing device effects and score writes. Allow return to the original session. Show user-facing errors for missing or damaged files. Test with temporary paths and without SQLite.

## Acceptance and integration

Load a mid-supply save after advancing further, choose a different path, save again and verify replay through the next reshuffle. Compare the entire remaining supply and draw cursor. Replace the recording and model together. At both replay boundaries reset the input queue and clock backlog so the suspended session resumes on a fresh tick.

Run `cargo test --locked -p emberfall` and the M06 headless script. Exercise missing, truncated, corrupt and incompatible data, a failed write and a second process reading a saved game. Check that the old save survives pre-replacement failure. Run workspace formatting, target registration, strict Clippy and rustdoc, workspace tests and `cargo check --locked --workspace --benches`. Benchmark execution requires separate authorization. Preserve the completed event implementation and its existing format.
