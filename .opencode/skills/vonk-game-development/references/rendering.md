# Compose a frame

1. Pick a logical viewport. [Camera conventions](../../../../README.md#sprites-developer-tools-and-entities) use right/down coordinates, clockwise positive rotation and pixels per world unit. Choose an origin per sprite. Map once. Keep the HUD in screen space.
2. Use `Canvas::fill` and `Rect` for procedural forms or the [sprite example](../../../../crates/vonk-render/examples/sprites.rs) for Texture, Atlas and Scene. Check region and clip boundaries. Layer sky, distant detail, terrain, items, enemies, player, effects, foreground, HUD, menus and transitions. Preserve submission order for ties.
3. Choose frames from simulation ticks. Test the final frame and expiry independently. [Abyss Screen](../../../../games/abyss/src/render.rs) builds light pools and bubbles from shapes and tick offsets. Treat shake as a camera offset only.
4. Decode the bitmap font once. Measure each label with `Font::measure` at draw scale, then center or wrap. Check longest values, empty/full bars, viewport edges and clipping. Compare repeated RGB frames and verify drawing can be skipped. Use a simple supported fallback for unavailable effects.
