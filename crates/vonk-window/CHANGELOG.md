# vonk-window changelog

## Unreleased

### Added

- [Window guide](README.md) covering focus changes and desktop setup.

- `Window::audio` provides a desktop `AudioOutput` for managing the sample queue independently of drawing.

### Changed

- **Breaking:** Call `queue_audio`, `clear_audio` and `queued_samples` on `window.audio()` instead of `window`.

- **Breaking for minimal builds:** When disabling defaults, use `desktop,audio` for the playback queue. `desktop` alone now skips audio device initialization.

## Development history

- 2026-12-26 (`9b213b6`): Tied frame and atlas texture lifetimes to their creator for SDL2 0.39.
- 2026-12-26 (`55ade6a`): Mapped the desktop W key to `Key::W`.
- 2026-12-25 (`65c4014`): Added scene presentation and renderer invalidation.
- 2026-12-25 (`9deeb92`): Added optional SDL2 windows, platform events, RGB frame presentation and audio output.
