# vonk-prefab changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- `Registry::capture_entity` captures registered components without descendants.

- The optional `document` feature supports versioned JSON scenes, component
  inspection, editing and capture of registered components from live hierarchies.

- Guidance on keeping mutable state independent across instances.

- [Prefab guide](README.md) showing how to spawn multiple entity trees.

## Development history

- 2026-12-26 (`9f3632e`): Made failed spawns remove entities already created for the prefab.
- 2026-12-26 (`a08dbac`): Added reusable trees of typed components that spawn as linked entities.
