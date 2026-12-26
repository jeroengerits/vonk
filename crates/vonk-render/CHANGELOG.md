# vonk-render changelog

## Unreleased

### Added

- [Rendering guide](README.md) with a camera offset and fixed HUD.

- `Canvas::disk` and `Canvas::oval` draw filled, clipped shapes from center coordinates and radii. Zero radii produce a point or line.

- Added `Canvas::rect` to fill a clipped rectangle from its top-left coordinates, width and height.

## Development history

- 2026-12-26 (`9734bad`): Added the optional `render3d` feature for depth-tested textured triangles and 2D overlays.
- 2026-12-25 (`65c4014`): Added RGBA textures, sprite atlases, cameras and ordered scene layers.
- 2026-12-25 (`0ae1ed9`): Added diamond drawing and `cut_rect` to the canvas.
- 2026-12-25 (`9deeb92`): Introduced the RGB24 software canvas for drawing game frames.
