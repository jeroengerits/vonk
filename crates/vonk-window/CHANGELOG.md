# vonk-window changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- The desktop input regression checks wheel direction using a single native scroll step across SDL platforms.

- Desktop polling emits `Button::Axis` transitions with separate press
  and release thresholds and releases held directions on disconnect.

- Desktop tests and benchmarks share a focus-loss sequence and overlapping
  scene layers. Queue reads and clears start with an oversized audio batch.
  Device benchmarks skip unavailable playback or unsupported scene submission.

- `Window::poll_ui` delivers committed text, wheel movement and editing
  keys alongside platform events, preserving the existing `poll` interface.

- Desktop benchmark cases for window creation, event polling and frame
  presentation, including renderer invalidation with `gpu`.

- Guidance on processing focus loss in event order.

- [Window guide](README.md) covering focus changes and desktop setup.

- `Window::audio` provides a desktop `AudioOutput` for managing the sample queue independently of drawing.

### Changed

- Scene presentation starts with a fresh scene and prepared clear color.
- **Breaking:** Call `queue_audio`, `clear_audio` and `queued_samples` on `window.audio()` instead of `window`.

- **Breaking for minimal builds:** When disabling defaults, use `desktop,audio` for the playback queue. `desktop` alone now skips audio device initialization.

## Development history

- 2026-12-26 (`9b213b6`): Tied frame and atlas texture lifetimes to their creator for SDL2 0.39.
- 2026-12-26 (`55ade6a`): Mapped the desktop W key to `Key::W`.
- 2026-12-25 (`65c4014`): Added scene presentation and renderer invalidation.
- 2026-12-25 (`9deeb92`): Added optional SDL2 windows, platform events, RGB frame presentation and audio output.
