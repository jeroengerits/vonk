---
name: vonk-presentation
description: Diagnose Vonk 2D rendering, tilemaps, autotiling, sprite atlases, layered scenes, camera clipping, bitmap text, animation, particles, mono synthesis and spatial stereo mixing. Route depth-tested triangles to vonk-3d.
---

# Compare output at a fixed instant

For a wrong tile or layer, trace the first mismatch from cell to pixel:

1. In `vonk-tilemap`, fix `(layer, x, y, tick)` and compare `TileMap::frame` before and after editing one orthogonal neighbor. Include a row boundary and a matching tile on another layer. Check animation wrap and empty frames. Run `cargo test --locked -p vonk-tilemap --test lib`.
2. In `vonk-render`, give adjacent atlas frames contrasting edge colors to expose bleed. Draw two translucent sprites with equal layers, then change one layer. Move the camera and verify that the HUD stays fixed. Run `cargo test --locked -p vonk-render --test atlas --test scene` from the root. Scene stack callbacks belong to `vonk-world`.

Freeze the scene, tick and destination buffer. Inspect generated pixels or samples before opening a desktop device. Use distinct sentinel values to expose unwritten regions and accidental writes.

- **vonk-render:** Use a small asymmetric RGB24 frame. Check top-left coordinates, camera offset and clipping with a sprite partly outside the frame. Compare exact pixel positions and untouched neighbors. For atlas failures verify the source rectangle separately from the destination transform.
- **vonk-text:** Compare measured bounds with the drawn bitmap. Include a space, a line break and a final glyph to expose trailing gaps. Use the capital A mask in `src/lib.test.rs` to isolate glyph decoding from positioning.
- For outline fonts, run `bash scripts/verify.sh --package vonk-text --features scalable --test scalable`. Check the font bytes, pixel size, baseline spacing and clipped mask before comparing the editor header.
- **vonk-animation / vonk-particle:** Sample immediately before, at and after a frame or lifetime boundary. Compare repeat with one-shot behavior. Sample the same tick again after jumping ahead to check replay independence.
- **vonk-audio:** Fix the sample rate and cue. Inspect the final active sample and the following idle slice. Compare one contiguous mix with adjacent slices and verify writes stay within the requested buffer.
- For [stereo playback](../../../crates/vonk-audio/README.md#spatial-stereo), compare resident and streamed WAV output across irregular blocks. Reverse the listener's right axis, double the distance and mute just one bus. Run `bash scripts/verify.sh --package vonk-audio --test stereo` and the `spatial_audio` example.

If the buffer is correct but the desktop differs, trace viewport mapping, presentation or focus handling with `vonk-frame-loop`.
