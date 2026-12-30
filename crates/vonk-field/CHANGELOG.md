# vonk-field changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests and benchmarks use a rectangular grid with an off-diagonal impulse
  to distinguish row order, scalar and vector interpolation, and the four
  neighbors reached by one diffusion step.

- Guidance on sampling between cells and scheduling diffusion.

- Store and sample scalar and vector fields with checked access and bilinear interpolation.
- Spread scalar influence across four neighbors with closed boundaries and normalize values for heatmaps.
