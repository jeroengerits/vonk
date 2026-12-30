# vonk-text

## Scalable fonts

Enable `scalable` on `vonk-text` or `vonk-core`. Load trusted TrueType or
OpenType bytes once and reuse each rasterized label across frames:

```rust
use vonk_text::{ABEL, OutlineFont};
use vonk_render::{Canvas, Color};

let font = OutlineFont::decode(ABEL)?;
let label = font.layout("Café A\nVonk", 48)?;
let (width, height) = label.size();
let mut canvas = Canvas::new(width, height)?;
label.draw(&mut canvas, 0, 0, Color::rgb(250, 240, 230));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Sizes specify the baseline interval in pixels (1–512). Layout uses glyph
advances, pair kerning and explicit line breaks. It includes overhanging ink
and trailing spaces. Drawing clips the antialiased mask to the canvas.
Text runs left to right with no automatic wrapping, font fallback or complex
script shaping. The bundled [Abel Regular](Abel-Regular.ttf) by Matthew Desmond
comes from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/abel)
under the [SIL Open Font License](OFL.txt). Include the license when distributing it.

## Bitmap fonts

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

## Integration and checks

For `vonk_core::text`, enable `presentation` on `vonk-core`.

```sh
cargo test --locked -p vonk-text
```
