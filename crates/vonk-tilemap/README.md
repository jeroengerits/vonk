# vonk-tilemap

Store sparse layers of tile IDs and resolve each occupied cell to an atlas
frame at a simulation tick. Layers share a tileset.

```rust
use vonk_tilemap::{Tile, TileMap};

let mut map = TileMap::new(10, 5, 2).unwrap();
let grass = map.define(Tile::Static(42));
assert!(map.set(0, 3, 2, Some(grass)));
assert_eq!(map.frame(0, 3, 2, 100), Some(42));
assert_eq!(map.frame(1, 3, 2, 100), None);
```

## Choose frames

- Static tiles keep one atlas index. Animated tiles loop by tick; a zero
  period holds the first frame and an empty sequence draws nothing.
- For autotiling, add north `1`, east `2`, south `4` and west `8` for
  matching neighbors on the same layer. A tile connected only east and
  south uses entry `6`. Reuse the same tile ID for connected terrain.

Pass resolved indices to an atlas in [vonk-render](../vonk-render/README.md).

## Integration and checks

For `vonk_core::tilemap`, enable `tilemap` on `vonk-core`.

```sh
cargo test --locked -p vonk-tilemap
```
