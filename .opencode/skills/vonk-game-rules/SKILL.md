---
name: vonk-game-rules
description: Check Vonk discrete board footprints, row compaction, pathfinding around obstacles and guarded game state transitions such as pause and resume.
---

# Separate the game rule from its caller

For 3D agents run `bash scripts/verify.sh --package vonk-pathfinding --features ai --test navigation`.
Compare portal clearance and obstacle bounds before diagnosing a blocked
route. Check peer yielding separately. Run the `navigation` target on
`vonk-core` with `ai` to verify scheduled movement and visibility.

Capture one board or prior state and the exact requested move or transition. Exercise the public operation directly in the owner's `src/lib.test.rs`.

- **vonk-board:** Use a rectangular board with a single off-axis occupied cell. Coordinates start at the top left; index rows by `y` and columns by `x`. Move the same footprint across an edge and onto the blocker. For row removal give surviving rows distinct contents and check their relative order.
- **vonk-pathfinding:** Try a corridor with one forced first step, then close it. The start may be occupied. `next_step` breaks shortest-path ties in `vonk_board::neighbors` order (left, right, up, down). On an open 2×2 board, expect `(1, 0)` from `(0, 0)` toward `(1, 1)`. Check `None` for both an unreachable goal and a start already at the goal.
- **vonk-state:** Record both ends seen by the guard. Test an accepted request, a denied request and a repeated request. Verify denial preserves the owned prior state and that the guard decides repeated requests.

For example, if movement fails only after pausing, replay the same move on the same board with the guard enabled and denied. If the request never reaches the guard, trace input delivery with `vonk-frame-loop`.
