# vonk-pathfinding

Choose the next move on a shortest route when every move costs one step.
Use `next_step` on a rectangular board or `next_step_by` for a finite graph
with custom neighbors.

## Route around a wall

```rust
use vonk_pathfinding::next_step;

let map = [[0, 1, 0],
           [0, 0, 0]];
let step = next_step(&map, (0, 0), (2, 0), |cell| *cell == 0);
assert_eq!(step, Some((0, 1)));
```

The start may be occupied. The result is `None` when the start is the goal
or no route exists. Check for arrival separately if the game distinguishes
those cases.

For equally short paths, the first available [board neighbor](../vonk-board/README.md)
wins in left, right, up, down order. Keep custom neighbor order stable for replay.
