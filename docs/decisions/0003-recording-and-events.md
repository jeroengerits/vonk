# 3. Recording and events

**Context and decision.** Live delivery and trace comparisons belong to `vonk-event`. [Recording](../../crates/vonk-recording/Cargo.toml) owns streams, snapshots, replay and optional SQLite storage. Session coordinates playback.

**Alternative and consequences.** Combining live events and persistence would expose event-only consumers to storage concerns. Separate owners require testing replay across both recording backends.

**Revisit** if a new event contract requires durable ordering. Check event-only builds and migration of saved streams first.
