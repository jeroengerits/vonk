# M04 · Drive fixed updates and presentation

**Outcome:** The engine advances gameplay at a predictable rate, renders once per frame and handles pause and shutdown without simulated time jumps.

## Contract and ownership

`crates/vonk-app` depends on `vonk-time`. Reuse `FixedStep` and its checked backlog instead of introducing a second accumulator. Provide a host-neutral application loop with explicit elapsed nanoseconds and callbacks or returned frame decisions. The desktop host supplies a monotonic clock. Tests supply deterministic deltas. Export the engine crates through `vonk-core` without starting devices on import.

## Work and handoff

1. Test zero-update frames, multiple updates, catch-up budget, overflow, pause/resume and close while paused. Use a test application that records the order of update, draw and shutdown.
2. Accumulate elapsed time, apply a finite per-frame budget and carry remaining work. Freeze elapsed time while paused. Expose a way to discard stale backlog for a new session. Close must prevent subsequent updates and drawings.
3. M06 consumes M02 edges on the first eligible tick and updates gravity only in game time. M09 handles menus even when gameplay is paused. Stop remaining game updates immediately if a tick ends the game. Keep frame pacing in the native host.

## Acceptance

Run `cargo test --locked -p vonk-app`. Compare equal elapsed totals in different frame partitions after backlog drains. Verify pause cannot advance simulation, restart resets timing and shutdown happens once. Run `cargo test --locked -p vonk-core` to preserve the existing facade.
