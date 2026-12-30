# vonk-random changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests pin the seed-42 deck order and preview across draw 52. Separate
  benchmark cases cover the first draw and the draw that refills the bag.

- Guidance on previewing rewards across shuffle bag refills. Added a [benchmark
  target](benches/vonk-random/main.rs). See the [preview
  example](examples/preview.rs).

- [Checkpoint guide](README.md) for resuming a seeded stream after shuffling.

## Development history

- 2026-12-25 (`0ae1ed9`): Added `ShuffleBag` so games can preview upcoming items without consuming them.
- 2026-12-25 (`9deeb92`): Added seeded draws, shuffling and generator state restoration for repeatable games.
