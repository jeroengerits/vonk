# vonk-core changelog

## Unreleased

### Added

- Select `camera`, `chunk`, `field`, `flow`, `graph`, `ledger`, `network`,
  `noise`, `placement`, `region`, `resource`, `routing`, `snap`, `spline`
  and `terrain` individually for world building and infrastructure simulations.
  `full` includes all fifteen modules. The default feature set is unchanged.

- [Getting started guide](README.md) for fixed updates, feature selection and examples.

- Select `foundation` for basic utilities, `world` for scene and entity systems with physics and tilemaps, or `full` for every engine group including desktop, GPU and debug tools.
- `audio` works on its own for mixing and enables playback when combined with `desktop`.

- Enable `geometry`, `collision` or `spatial` independently.
- `standard` exposes `collection` and `string`, also available separately. `data` exports `checksum`.

- Added a default `standard` feature and smaller feature groups for applications that disable defaults. Enable `session` for recording and playback.
- `rules` alone keeps rankings in memory. Add `data` to load and save scores.

### Changed

- **Breaking for minimal builds:** Add `audio` explicitly to `presentation`, `platform` or `desktop` if you use the mixer or playback device. Default builds still include audio.

- With defaults disabled, run `replay` with `--features session,data,collection,string`. Add `collision,spatial` for the collision demonstration.

- **Breaking:** Enable `hierarchy` or `prefab` explicitly if you previously relied on `ecs` for those exports. Select `collision` and `spatial` explicitly for both query engines. Each includes `geometry`.
- **Breaking:** Import stores, streams, snapshots and replay through `vonk_core::recording` with `session`. Import `crc32c` through `vonk_core::checksum` with `data`.

## Development history

- 2026-12-26 (`9734bad`): Added `render3d` to expose 3D rendering alongside math, geometry, collision and spatial queries.
- 2026-12-26 (`a08dbac`): Integrated physics, scenes and tilemaps, and included hierarchy and prefab support with `ecs`.
- 2026-12-25 (`65c4014`): Added access to the entity system and debugging tools.
- 2026-12-25 (`0ae1ed9`): Exposed shared game systems including boards, pathfinding, sessions, storage and scoring.
- 2026-12-25 (`9deeb92`): Integrated desktop input, presentation and audio.
- 2026-12-25 (`529332d`): Added simulation timing, settings, IDs, serialization and event replay.
- 2026-12-25 (`1b87e4d`): Established the engine entry point alongside the sandbox.
