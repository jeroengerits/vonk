use vonk_tilemap::{Tile, TileMap};

#[test]
fn sparse_iteration_is_ordered_and_empty_animations_do_not_draw() {
    let mut map = TileMap::new(3, 3, 2).unwrap();
    let rock = map.define(Tile::Static(42));
    let empty = map.define(Tile::Animated {
        frames: vec![],
        period: 1,
    });
    let still = map.define(Tile::Animated {
        frames: vec![5, 7],
        period: 0,
    });
    map.set(1, 0, 0, Some(rock));
    map.set(0, 0, 2, Some(empty));
    map.set(0, 2, 0, Some(still));
    assert_eq!(
        map.cells().collect::<Vec<_>>(),
        [(0, 2, 0, still), (0, 0, 2, empty), (1, 0, 0, rock)]
    );
    assert_eq!(map.frame(0, 0, 2, 0), None);
    assert_eq!(map.frame(0, 2, 0, u64::MAX), Some(5));
    assert_eq!(map.frame(1, 0, 0, 0), Some(42));
}

#[test]
fn masks_update_on_edits_and_never_cross_layers_or_wrap_rows() {
    let mut map = TileMap::new(3, 3, 2).unwrap();
    let id = map.define(Tile::Auto(std::array::from_fn(|i| i)));
    for (x, y) in [(1, 1), (1, 0), (2, 1), (1, 2), (0, 1)] {
        assert!(map.set(0, x, y, Some(id)));
    }
    assert_eq!(map.frame(0, 1, 1, 0), Some(15));
    assert!(map.set(0, 1, 0, None));
    assert!(map.set(1, 1, 0, Some(id)));
    assert_eq!(map.frame(0, 1, 1, 0), Some(14));
    assert_eq!(map.frame(0, 2, 1, 0), Some(8));
    assert_eq!(map.frame(0, 1, 0, 0), None);
}

#[test]
fn animation_loops_and_invalid_edits_leave_tiles_intact() {
    assert!(TileMap::new(0, 2, 1).is_none());
    let mut map = TileMap::new(1, 1, 1).unwrap();
    let id = map.define(Tile::Animated {
        frames: vec![4, 7],
        period: 2,
    });
    assert!(map.set(0, 0, 0, Some(id)));
    assert!(!map.set(0, 0, 0, Some(id + 1)));
    assert!(!map.set(0, 1, 0, None));
    assert_eq!(
        [0, 1, 2, 4].map(|t| map.frame(0, 0, 0, t)),
        [Some(4), Some(4), Some(7), Some(4)]
    );
    assert_eq!(map.frame(1, 0, 0, 0), None);
}
