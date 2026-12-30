# vonk-pathfinding

Choose the next move on a shortest route when every move costs one step.
Use `next_step` on a rectangular board or `next_step_by` for a finite graph
with custom neighbors.

## 3D navigation

Enable `ai` on this crate or on `vonk-core`. Build `NavMesh::new` from
walkable `Triangle3` faces in world space. Faces connect through exactly
matching edges, including reversed edges. Supply ramps as sloping triangles
and exclude unwalkable faces. A route crosses the fewest midpoint portals
it can reach. It can miss paths through a partially obstructed portal.
Keep outer edges inset for the agent radius. Only portals and obstacle
boxes receive automatic clearance checks.

Call `Agent::plan` with a goal and world-space `Aabb3` obstacles. Each fixed
tick, call `advance(seconds, obstacles, peers)` with other agents' centers
and radii. A blocked segment clears the route: plan again with updated
obstacles. Peer checks sweep each step against stationary spheres and yield
until clear. Head-on traffic in a single lane needs a game priority rule.

`visible` checks range, a forward cone and box occlusion. Use it in a
`Behavior::Leaf` to interrupt a low-priority action in a `Selector`.
Trees reevaluate from the root each tick. Store ongoing actions on the entity.
The [ECS example](../vonk-core/examples/navigation/simulation.rs) runs
the behavior tree and movement in `Phase::Simulation`.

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

## Integration and checks

For `vonk_core::pathfinding`, enable `rules` on `vonk-core`.

```sh
cargo test --locked -p vonk-pathfinding
```
