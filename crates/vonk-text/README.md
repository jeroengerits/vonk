# vonk-text

Measure and draw fixed-width bitmap text on a
[canvas](../vonk-render/README.md). Decode the embedded printable ASCII
font once and reuse it across frames.

## Size a score label

```rust
use vonk_render::{Canvas, Color};
use vonk_text::{FONT, Font};

let font = Font::decode(FONT).unwrap();
let label = "SCORE 42";
let (width, height) = font.measure(label, 2);
let mut canvas = Canvas::new(width, height).unwrap();
font.draw(&mut canvas, label, 0, 0, 2, Color::rgb(255, 220, 100));
assert!(canvas.pixels().contains(&255));
```

Use the same scale for measurement and drawing. For centered menu labels,
use `draw_centered`.

## Supply a custom face

Start with bytes `[5, 7, 95]`. Store glyphs from space through `~`, seven
rows each, top first. In each row byte, bit 4 is the leftmost pixel and
bit 0 the rightmost. Leave the upper three bits clear.
