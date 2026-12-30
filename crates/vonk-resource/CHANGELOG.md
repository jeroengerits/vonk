# vonk-resource changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests cover default storage and resource identifiers in stock errors.

- Tests and benchmarks share a two-bin inventory and conversion cases
  for five, ten and twelve bars at a capacity of ten. Tests check both
  balances after a late failure and distinguish overflow from excess stock.
- Tests distinguish missing units, capacity and stock from a declared empty bin.
- Guidance on handling competing withdrawals in one tick.

- Track available quantities and capacities in declared base units. Produce,
  consume and convert multiple resources with checked arithmetic and rollback
  on failure.
