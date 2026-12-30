# vonk-pathfinding changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Enable `ai` for 3D triangle routes, radius-aware steering, sight checks
  and reactive behavior trees. Board search keeps its existing tie order.

- A `next_step` benchmark for a grid with a single opening in a wall.

- Guidance on distinguishing arrival from an unreachable destination.

- [Routing guide](README.md) showing how to navigate obstacles and resolve ties.

- Added `next_step_by` for finite unweighted graphs. Supply neighbors in priority order to break ties between shortest routes.

## Development history

- 2026-12-25 (`0ae1ed9`): Added `next_step` to find the first move on a shortest passable board route using four-way neighbor order.
