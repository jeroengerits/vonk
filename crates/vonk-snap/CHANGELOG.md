# vonk-snap changelog

## Unreleased

### Added

- Tests and benchmarks distinguish tied vertices from interior segment
  projections on an open path. Reversing the path changes the winning
  side, and closing it explicitly adds a hit at zero distance.

- Guidance on prioritizing vertices or segments in editor tools.

- Snap points to a square grid and headings or direction vectors to angular increments.
- Find nearby vertices and clamped polyline projections with stable ties, sample indices and segment fractions.
