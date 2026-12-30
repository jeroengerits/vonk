# vonk-ecs changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Regression tests distinguish plugin, task queue and world access errors.

- ECS tests and benchmarks share a sparse world with a recycled entity and
  two free slots. Tests check component visit order, allocator restoration
  and continued command delivery after stale writes. Query and join
  benchmarks consume each matching entity and its component values.

- Schedule tests and benchmarks share a dependent plugin and a deferred
  spawn. The task polling case waits for the first result during setup,
  and tests check that collecting it frees exactly one slot.

- The task pool construction benchmark times the one-worker constructor
  directly and leaves pool destruction outside the measurement.

- Register named plugins with prerequisites and discard failed system additions.
- Enable `tasks` for bounded workers that deliver results in submission order.

- Guidance on choosing immediate or deferred component edits. Added a [benchmark
  target](benches/vonk-ecs/main.rs).

### Changed

- World benchmarks prepare entity parts and transfer owned snapshots before timing.

## Development history

- 2026-12-26 (`9f3632e`): Reworked component access for queries that read one component while mutating another.
- 2026-12-25 (`65c4014`): Added entity handles, typed components, queries, scheduled systems and deferred commands.
