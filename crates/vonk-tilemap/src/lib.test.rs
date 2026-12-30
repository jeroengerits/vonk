use vonk_tilemap::{Tile, TileMap};

#[path = "../tests/support/layers.rs"]
mod layers;

#[test]
fn rectangular_bounds_and_layer_count_are_independent() {
    for dimensions in [(0, 3, 2), (5, 0, 2), (5, 3, 0)] {
        let (width, height, layers) = dimensions;
        assert!(TileMap::new(width, height, layers).is_none());
    }
    let mut map = TileMap::new(5, 3, 2).unwrap();
    assert_eq!(map.cells().next(), None);
    let id = map.define(Tile::Static(87));
    assert_eq!(id, 0);
    assert!(map.set(1, 4, 2, Some(id)));
    for (layer, x, y) in [(2, 4, 2), (1, 5, 2), (1, 4, 3)] {
        assert!(!map.set(layer, x, y, Some(id)));
    }
    assert_eq!(map.cells().collect::<Vec<_>>(), [(1, 4, 2, id)]);
}

#[test]
fn appending_a_definition_preserves_sparse_order_and_shared_animation_time() {
    let (mut map, road) = layers::road_edge();
    assert_eq!(road, 0);
    let expected = [
        (0, 2, 0, 2),
        (0, 4, 2, 0),
        (1, 4, 0, 0),
        (1, 3, 1, 0),
        (1, 4, 1, 0),
        (1, 0, 2, 0),
        (1, 4, 2, 1),
    ];
    assert_eq!(map.cells().collect::<Vec<_>>(), expected);
    let rock = map.define(Tile::Static(87));
    assert_eq!(rock, 3);
    assert_eq!(map.cells().collect::<Vec<_>>(), expected);
    assert!(map.set(0, 0, 0, Some(rock)));
    assert_eq!(map.frame(0, 0, 0, 5), Some(87));
    assert_eq!(map.frame(0, 2, 0, 5), Some(52));
    assert!(map.set(1, 2, 0, Some(2)));
    for (tick, index) in [(1, 40), (2, 73), (5, 52), (6, 40)] {
        assert_eq!(map.frame(0, 2, 0, tick), Some(index));
        assert_eq!(map.frame(1, 2, 0, tick), Some(index));
    }
}

#[test]
fn replacing_a_lookalike_tile_connects_only_the_same_layer_at_the_row_edge() {
    let (mut map, road) = layers::road_edge();
    assert_eq!(map.frame(1, 4, 1, 5), Some(109));
    assert_eq!(map.frame(1, 4, 2, 5), Some(100));
    let before = map.cells().collect::<Vec<_>>();
    assert!(!map.set(1, 4, 2, Some(3)));
    assert_eq!(map.cells().collect::<Vec<_>>(), before);
    assert!(map.set(1, 4, 2, Some(road)));
    assert_eq!(map.frame(1, 4, 1, 5), Some(113));
    assert_eq!(map.frame(1, 4, 2, 5), Some(101));
    assert_eq!(map.frame(0, 4, 2, 5), Some(100));
    assert_eq!(map.frame(1, 0, 2, 5), Some(100));
    assert!(map.set(1, 4, 2, None));
    assert_eq!(map.frame(1, 4, 1, 5), Some(109));
    assert_eq!(map.frame(1, 4, 2, 5), None);
    assert_eq!(map.cells().collect::<Vec<_>>(), before[..6]);
}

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
