# vonk-render

Draw into a reusable RGB24 `Canvas`. The origin is at the top left, with
x increasing rightward and y increasing downward. `pixels()` returns the
frame in red, green, blue order.

## Draw the world and HUD

```rust
use vonk_render::{Canvas, Color, Rect};

let mut canvas = Canvas::new(2, 1).unwrap();
let object = Rect::new(10, 0, 1, 1);
canvas.fill_translated(object, -9, 0, Color::rgb(20, 40, 60));
canvas.fill(Rect::new(0, 0, 1, 1), Color::rgb(255, 255, 255));
assert_eq!(canvas.pixels(), &[255, 255, 255, 20, 40, 60]);
```

Only the world object receives the camera offset. For sprites, give
`Texture::new` straight-alpha RGBA8 pixels, group frame regions in an `Atlas`
and submit items to a `Scene`. Lower layers draw first. Items on one layer
keep submission order.

Run the [sprite example](examples/sprites.rs) from the workspace root:

```sh
cargo run --locked -p vonk-render --example sprites
```

Enable `render3d` for `Canvas3` and depth-tested triangles. The
[3D guide](../../docs/3d.md) covers projection, textures and overlays.
