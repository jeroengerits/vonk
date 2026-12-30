# vonk-chunk changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests check signed cell boundaries at side 16, insertion and replacement
  results, and dirty tracking after a mutable borrow without a write.
- The dirty-drain benchmark and test share 64 keys loaded in reverse row
  order, including a replacement and an unload before draining.

- Guidance on invalidating mesh caches after unloading chunks.

- Map signed world cells to square chunks and local offsets, store generic
  payloads, and drain changed keys in deterministic order for incremental rebuilds.
