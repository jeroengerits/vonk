use vonk_tilemap::{Tile, TileMap};

pub fn road_edge() -> (TileMap, usize) {
    let mut map = TileMap::new(5, 3, 2).unwrap();
    let frames = std::array::from_fn(|mask| 100 + mask);
    let road = map.define(Tile::Auto(frames));
    let trail = map.define(Tile::Auto(frames));
    let water = map.define(Tile::Animated {
        frames: vec![40, 73, 52],
        period: 2,
    });
    for (layer, x, y, id) in [
        (1, 4, 2, trail),
        (1, 4, 1, road),
        (0, 4, 2, road),
        (1, 0, 2, road),
        (1, 3, 1, road),
        (0, 2, 0, water),
        (1, 4, 0, road),
    ] {
        assert!(map.set(layer, x, y, Some(id)));
    }
    (map, road)
}
