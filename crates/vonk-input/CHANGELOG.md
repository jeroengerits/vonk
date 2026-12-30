# vonk-input changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Changed

- **Breaking:** exhaustive `Button` matches must handle `Axis(id, axis,
  positive)` for stick directions and triggers. Existing button encodings
  remain readable.

### Added

- `Input::resolve` and `Input::rebind` for inspecting effective mappings,
  moving bindings and confirming swaps. Optional `serde` support for keys
  and buttons lets applications persist their mappings.

- Overlay button bindings for menus, combine opposing holds and filter analog
  samples with a rescaled dead zone. Clearing input resets axis samples.

- The zero-capacity test now constructs and binds the input directly.
- Guidance on preserving a tap between simulation updates. Added a [benchmark
  target](benches/vonk-input/main.rs). See the [tap example](examples/tap.rs).

- [Input guide](README.md) for short taps, repeats and focus loss.

### Changed

- Tests and benchmarks share a held menu action, an analog sample and a
  released tap. Tick timing includes a due repeat, and clearing starts with
  pending, held, repeat and axis state.

## Development history

- 2026-12-26 (`55ade6a`): Added `Key::W` for keyboard bindings.
- 2026-12-25 (`9deeb92`): Added button bindings, ordered press delivery and repeats driven by simulation ticks.
