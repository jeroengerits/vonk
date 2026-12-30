# 6. Deterministic simulation

**Context and decision.** Replaying a game requires stable inputs and update order. Keep seeded simulation and ordered tick input separate from drawing, desktop timing and sound. Check [session behavior](../../crates/vonk-session/README.md).

**Alternative and consequences.** Letting frame timing or rendering advance game randomness can diverge under headless playback. Compare the first differing tick, event order and restored state.

**Revisit** when changing scheduling, seed consumption or recorded inputs. Provide a compatibility fixture or an explicit migration.
