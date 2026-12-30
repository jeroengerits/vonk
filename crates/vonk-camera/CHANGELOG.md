# vonk-camera changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks follow an orbit, world-space pan and zoom. Tests
  compare a fixed map point and both depth limits in orthographic and
  perspective projections.

- Guidance on choosing an orbit projection for an editor.

- Navigate around a 3D target with world-space pan, limited pitch and bounded zoom. Generate right-handed view, orthographic and perspective matrices.

### Changed

- Camera pan benchmarks prepare displacement before timing.
