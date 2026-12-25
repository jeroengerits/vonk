---
name: vonk-presentation
description: Diagnose Vonk software rendering, camera and sprite clipping, bitmap font layout, animation frames, particle lifetimes and mono audio mixing.
---

# Compare output at a fixed instant

Freeze the scene, tick and destination buffer. Inspect generated pixels or samples before opening a desktop device. Use distinct sentinel values to expose unwritten regions and accidental writes.

- **vonk-render:** Use a small asymmetric RGB24 frame. Check top-left coordinates, camera offset and clipping with a sprite partly outside the frame. Compare exact pixel positions and untouched neighbors. For atlas failures verify the source rectangle separately from the destination transform.
- **vonk-text:** Compare measured bounds with the drawn bitmap. Include a space, a line break and a final glyph to expose trailing gaps. Use the capital A mask in `src/lib.test.rs` to isolate glyph decoding from positioning.
- **vonk-animation / vonk-particle:** Sample immediately before, at and after a frame or lifetime boundary. Compare repeat with one-shot behavior. Sample the same tick again after jumping ahead to check replay independence.
- **vonk-audio:** Fix the sample rate and cue. Inspect the final active sample and the following idle slice. Compare one contiguous mix with adjacent slices and verify writes stay within the requested buffer.

If the buffer is correct but the desktop differs, trace viewport mapping, presentation or focus handling with `vonk-frame-loop`.
