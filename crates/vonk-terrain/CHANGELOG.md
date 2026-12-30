# vonk-terrain changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Tests check dimension, height, brush and erosion validation messages.

- Tests and benchmarks share a rectangular ramp with an off-center peak.
  Tests check the grade after lowering the peak and every sample after
  one erosion step, including the closed borders.

- Guidance on resampling a building site after deformation.

- Query bilinear elevation and slope on validated rectangular height maps.
- Raise or lower terrain with a radial brush and redistribute height with
  simultaneous thermal erosion. Failed edits preserve the original surface.
