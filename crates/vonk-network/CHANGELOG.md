# vonk-network changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests distinguish missing handles from invalid geometry in edit diagnostics.

- Tests and benchmarks split a reversed segment at a crossing with a
  coincident isolated junction. Tests check endpoint order, parallel
  segments, distant handles and rejected edits.

- Guidance on mapping junction IDs to routing indices.

- Build planar networks with stable junction and segment IDs, parallel links,
  ordered live endpoints and undirected connectivity queries.
- Split and merge straight segments with atomic validation that preserves
  the centerline and unrelated handles.
