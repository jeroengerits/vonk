---
name: vonk-simulation
description: Investigate Vonk replay divergence, tick and phase ordering, event delivery, ECS visibility, stale handles and seeded random draws.
---

# Find the first divergent tick

Freeze the seed, starting state and ordered commands. Compare live and replayed state after each tick, including ticks without commands. At the first mismatch compare the inputs, phase and mutations in that order.

- **vonk-session / vonk-event:** Preserve empty batches and order within a batch. Check event steps by tick then phase. Compare emitted and delivered events separately using the event crate's `tests/scheduling.rs` and `tests/live_delivery.rs`. For persistence failures, repeat with the same in-memory events. Exercise both optional backend targets with `cargo test --locked -p vonk-event --features sqlite --test backend_parity --test sqlite_recovery`.
- **vonk-ecs / vonk-id:** Observe the same query before and after the schedule boundary that applies deferred commands. Despawn and reuse a slot; check both the old and current handles. Distinguish a stable `Id<T>` from a live `Handle<T>` and track the identity domain across restore. Check `src/schedule.test.rs` in ECS and `src/handle.test.rs` in ID.
- **vonk-random:** Compare draw count and order from a fixed seed. A zero bound preserves state; a unit bound consumes a draw. Reproduce shuffles from identical initial ordering. Keep presentation draws on a separate stream.

For restore failures, compare uninterrupted execution with a checkpoint plus the same suffix. Use `vonk-core`'s `src/lib.test.rs` for cross-crate examples. If the decoded input already differs, follow `vonk-data` before changing simulation logic.
