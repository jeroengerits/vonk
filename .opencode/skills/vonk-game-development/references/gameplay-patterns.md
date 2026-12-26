# Choose one primary loop

| Genre | Player decision and first playable challenge | System to verify | Failure fixture |
|---|---|---|---|
| Arcade | Dodge or detour for a bonus; survive one wave | runtime, contact queries | One overlap pays twice |
| Platformer | Time a jump across one gap | input edges, geometry | Holding jump launches again |
| Top-down shooter | Fire or reposition against one pursuer | spatial candidates, collision | Spent shot hits twice |
| Puzzle | Commit a move to clear one line | board | Rejected move changes cells |
| Roguelike | Spend a key or take a detour | random, pathfinding | Required key behind its lock |
| Survival | Gather or return before air expires | app, session | Paused air drains |
| Racing | Brake or take a risky shortcut | transforms, swept contact | Skipped gate counts |
| Turn-based | Move or wait for a guard | action-driven session | Idle frame spends a turn |
| Resource management | Buy capacity or stock | event, score | Rejected purchase debits funds |
| Exploration | Choose a fork and return | render camera, pathfinding | One-way trap blocks home |
| Tower defense | Place one tower before a wave | board, schedule | Last route sealed |
| Physics-based | Aim an impulse at a target | fixed steps, contact normal | Render rate changes hit |

Treat direct geometry, collision and spatial packages as explicit dependency decisions. Check the [access guide](engine-capabilities.md) before selecting them.
