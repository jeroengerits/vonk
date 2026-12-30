# vonk-runtime changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks exercise focus loss before update, muting twelve
  active voices, a bounded desktop frame and a two-pixel scene. Tests
  check the quit path and exact fallback pixels with dummy drivers.

- Tests check default application callbacks and a bounded frame after
  renderer reset using the dummy desktop driver.
- Tests and benchmarks share application and view implementations. Cases
  exercise focus changes, live controls, shutdown, an active mixer voice
  and a packed RGB frame. Tests also check unchanged frames and split audio buffers.

- Benchmark cases for application callbacks, headless frame updates,
  desktop views and single-frame presentation.

- Guidance on ending a headless replay on shutdown.

- [Runtime guide](README.md) for headless event dispatch and desktop features.

- `Controls::lifecycle` uses `vonk_app::Lifecycle` for shutdown, pause, restart and mute state. Use `Controls::toggle_mute` to discard pending voices when switching playback.

- Applications can share quit, mute and mixing behavior by exposing `Controls` and its mixer through `Application::controls` and `Application::mixer`.

### Changed

- Desktop pacing uses successive deadlines to limit drift from late wakeups.
  Set `VONK_FRAME_STATS` to log frame intervals, work, presentation, polling,
  update, audio and drawing times.

- View updates now start from a blank frame, and presentation prepares the scene and buffer before timing.
- **Breaking for minimal builds:** With defaults disabled, enable `audio` for `Controls::mixer`, `Application::mixer` and desktop playback. The frame loop and lifecycle controls work without a mixer.

## Development history

- 2026-12-25 (`65c4014`): Added `present_scene` for presenting layered scenes through the runtime.
- 2026-12-25 (`0ae1ed9`): Extracted event dispatch, headless updates and optional desktop presentation and audio into a reusable game runtime.
