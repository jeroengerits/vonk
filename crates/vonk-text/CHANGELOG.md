# vonk-text changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Added

- Optional `scalable` provides `OutlineFont`, antialiased reusable `Label`
  masks and the bundled Abel Regular font.

- Tests compare both drawing modes against independent RGB masks for a
  scaled multiline label and distinguish invalid font headers from invalid
  row bits. Benchmarks use the same label and prepared background.

- Benchmark cases for font decoding and label measurement.

- Guidance on aligning a score when its digit count changes.

- [Bitmap text guide](README.md) covering label sizing and custom glyphs.

- Added `draw_centered` to center a measured text block horizontally while keeping its top at the supplied `y` coordinate.

### Changed

- Both drawing cases start with a fresh canvas and prepared ink.

## Development history

- 2026-12-25 (`9deeb92`): Added bitmap font decoding, text measurement and drawing on the software canvas.
