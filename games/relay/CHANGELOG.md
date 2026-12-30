# Night Relay changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Changed

- Ignore controller axis events to preserve the existing button controls.

- The sound menu and exit commands use the shared application lifecycle.

- Replay playback and restoration now use the shared command tape. Existing `NR01` recordings remain compatible.

## Development history

- 2026-12-26 (`ae1c102`): Added paddle matches against the CPU or a local opponent, with replay verification and desktop startup checks.
