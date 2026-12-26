---
name: vonk-simulation
description: Investigate Vonk recording and replay divergence, snapshot restoration, prediction reconciliation, tick and phase order, event delivery, ECS visibility, stale handles and seeded randomness.
---

# Find the first divergent tick

Separate live delivery (`vonk-event`), confirmed streams and snapshots (`vonk-recording`) and game playback (`vonk-session`). Compare the same seed and ordered commands along three paths: uninterrupted play, full replay and restoration plus the remaining ticks.

- Log stream identity, revision and tick at the checkpoint. Include an empty batch and a checkpoint exactly at the target. Verify that restoration neither repeats nor skips a tick and that a rejected prefix leaves the active world intact.
- For reconciliation, correct one predicted command. Compare with a fresh authoritative run at each subsequent tick, including speculative effects and resource changes. Inspect `corrected_prediction_discards_speculative_depletion` in `crates/vonk-core/src/lib.test.rs`.
- From the root run `cargo test --locked -p vonk-recording --test stream --test snapshot --test replay --test store` and `cargo test --locked -p vonk-core --test lib`. Use `vonk-data` for durable write or migration failures.

At the first mismatch compare the inputs, phase and mutations in that order.

- **vonk-session / vonk-event / vonk-recording:** Preserve empty batches and order within a batch. Check event steps by tick then phase. Compare emitted and delivered events separately using the event crate's `tests/scheduling.rs` and `tests/live_delivery.rs`. For persistence failures, repeat with the same in-memory events. Run `cargo test --locked -p vonk-event --features sqlite --test backend_parity` and `cargo test --locked -p vonk-recording --features sqlite --test sqlite_recovery`.
- **vonk-ecs / vonk-id:** Observe the same query before and after the schedule boundary that applies deferred commands. Despawn and reuse a slot; check both the old and current handles. Distinguish a stable `Id<T>` from a live `Handle<T>` and track the identity domain across restore. Check `src/schedule.test.rs` in ECS and `src/handle.test.rs` in ID.
- **vonk-random:** Compare draw count and order from a fixed seed. A zero bound preserves state; a unit bound consumes a draw. Reproduce shuffles from identical initial ordering. Keep presentation draws on a separate stream.

For restore failures, compare uninterrupted execution with a checkpoint plus the same suffix. Use `vonk-core`'s `src/lib.test.rs` for cross-crate examples. If the decoded input already differs, follow `vonk-data` before changing simulation logic.
