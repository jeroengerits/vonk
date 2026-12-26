# vonk-core changelog

## Unreleased

- Added a default `standard` feature and smaller feature groups for applications that disable defaults. Enable `session` for recording and playback.
- Enable `hierarchy` or `prefab` explicitly if you previously relied on `ecs` for those exports. Enable `queries` for geometry, spatial and collision APIs previously included with `render3d`.

## Development history

- 2026-12-26 (`9734bad`): Added `render3d` to expose 3D rendering alongside math, geometry, collision and spatial queries.
- 2026-12-26 (`a08dbac`): Integrated physics, scenes and tilemaps, and included hierarchy and prefab support with `ecs`.
- 2026-12-25 (`65c4014`): Added access to the entity system and debugging tools.
- 2026-12-25 (`0ae1ed9`): Exposed shared game systems including boards, pathfinding, sessions, storage and scoring.
- 2026-12-25 (`9deeb92`): Integrated desktop input, presentation and audio.
- 2026-12-25 (`529332d`): Added simulation timing, settings, IDs, serialization and event replay.
- 2026-12-25 (`1b87e4d`): Established the engine entry point alongside the sandbox.
