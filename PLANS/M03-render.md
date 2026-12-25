# M03 · Draw the playing field

**Outcome:** One logical RGB frame can be displayed by M01 or inspected byte for byte in a headless test. Game rules have no rendering dependency.

## Contract and ownership

`crates/vonk-render` owns `Canvas`, `Color` and integer `Rect`. A canvas stores row-major RGB24, with the origin at top left and positive Y downward. Signed rectangle origins allow clipping. Width and height are unsigned. The viewport in M01 handles final scaling.

## Work and handoff

1. Specify exact pixels for a clear, overlapping fills, a one-pixel edge and a rectangle crossing each boundary. Test zero-size rectangles, invalid canvas sizes and extreme coordinates before adding the rasterizer.
2. Allocate a checked, bounded frame once. Clip using wide intermediates, accept empty intersections, and expose immutable bytes for upload. Add basic 2D translation for world coordinates while keeping HUD coordinates fixed.
3. Let M07 draw bitmap glyphs through rectangle fills. M06 composes the board, settled tiles, landing guide and active cluster in explicit order. Draw a distinct border or pattern so shape and placement remain readable without relying on color.

## Acceptance

Run `cargo test --locked -p vonk-render`. Compare clipped and translated pixels against a small reference image. Verify frame length `width × height × 3` and storage reuse across clears. The integrated smoke run must submit a nonuniform image using this buffer.
