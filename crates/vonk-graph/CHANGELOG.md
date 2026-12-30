# vonk-graph changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks cover parallel insertions on a diamond and a
  one-way bridge to a chain. Reversing the bridge changes directed paths
  while preserving weak components and the isolated node.

- Guidance on distinguishing directed reachability from weak connectivity.

- Build weighted directed and bidirectional graphs with stable outgoing edge
  ordinals, check directed reachability and list ordered weak components.
