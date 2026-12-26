# vonk-runtime changelog

## Unreleased

### Added

- [Runtime guide](README.md) for headless event dispatch and desktop features.

- `Controls::lifecycle` uses `vonk_app::Lifecycle` for shutdown, pause, restart and mute state. Use `Controls::toggle_mute` to discard pending voices when switching playback.

- Applications can share quit, mute and mixing behavior by exposing `Controls` and its mixer through `Application::controls` and `Application::mixer`.

### Changed

- **Breaking for minimal builds:** With defaults disabled, enable `audio` for `Controls::mixer`, `Application::mixer` and desktop playback. The frame loop and lifecycle controls work without a mixer.

## Development history

- 2026-12-25 (`65c4014`): Added `present_scene` for presenting layered scenes through the runtime.
- 2026-12-25 (`0ae1ed9`): Extracted event dispatch, headless updates and optional desktop presentation and audio into a reusable game runtime.
