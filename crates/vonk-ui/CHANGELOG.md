# vonk-ui changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Menu tests and benchmarks cover wrapping past disabled items, moving
  focus when the selected item is disabled and resolving overlapping hits.

- `widgets::Ui` lays out responsive forms, tracks focus and pointer capture,
  edits text and integer sliders, and emits themed, clipped draw commands.

- Guidance on avoiding accidental activation after a rejected click. Added a
  [benchmark target](benches/vonk-ui/main.rs).

- [Menu guide](README.md) for keyboard navigation and pointer selection.

### Fixed

- `vertical` clips each row edge after applying the origin and stride.
  Large strides no longer shift visible rows, and rows entirely below
  `i32::MIN` no longer produce pointer hits.

## Development history

- 2026-12-25 (`0ae1ed9`): Added vertical menu layouts for positioning and hit testing items.
- 2026-12-25 (`9deeb92`): Introduced menu selection, navigation and pointer hit testing.
