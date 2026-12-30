use vonk_chunk::ChunkMap;

#[test]
fn rejects_nonpositive_sides() {
    for side in [i32::MIN, -1, 0] {
        assert!(ChunkMap::<()>::new(side).is_none());
    }
}

#[test]
fn maps_both_axes_across_chunk_seams_without_loading() {
    let mut chunks = ChunkMap::<()>::new(4).unwrap();
    for (cell, key, local) in [
        ((-5, -4), (-2, -1), (3, 0)),
        ((-4, -5), (-1, -2), (0, 3)),
        ((-3, -1), (-1, -1), (1, 3)),
        ((-1, 0), (-1, 0), (3, 0)),
        ((0, 3), (0, 0), (0, 3)),
        ((4, 8), (1, 2), (0, 0)),
    ] {
        assert_eq!(chunks.locate(cell), (key, local));
        assert_eq!(chunks.get(key), None);
    }
    assert!(chunks.drain_dirty().is_empty());
}

#[test]
fn handles_extreme_cells_and_sides() {
    let cell = (i32::MIN, i32::MAX);
    let unit = ChunkMap::<()>::new(1).unwrap();
    assert_eq!(unit.locate(cell), (cell, (0, 0)));
    let widest = ChunkMap::<()>::new(i32::MAX).unwrap();
    assert_eq!(widest.locate(cell), ((-2, 1), (i32::MAX - 1, 0)));
}

#[test]
fn misses_and_shared_reads_leave_clean_keys_clean() {
    let mut chunks = ChunkMap::new(8).unwrap();
    chunks.load((1, 0), 42);
    assert_eq!(chunks.drain_dirty(), [(1, 0)]);
    assert_eq!(chunks.get((1, 0)), Some(&42));
    assert_eq!(chunks.get((0, 1)), None);
    assert_eq!(chunks.get_mut((0, 1)), None);
    assert_eq!(chunks.unload((0, 1)), None);
    assert!(chunks.drain_dirty().is_empty());
}

#[test]
fn replacement_returns_previous_payload_and_marks_key_again() {
    let mut chunks = ChunkMap::new(8).unwrap();
    let key = (-2, 3);
    assert_eq!(chunks.load(key, String::from("first")), None);
    assert_eq!(chunks.drain_dirty(), [key]);
    assert_eq!(
        chunks.load(key, String::from("next")).as_deref(),
        Some("first")
    );
    assert_eq!(chunks.drain_dirty(), [key]);
    assert_eq!(chunks.unload(key).as_deref(), Some("next"));
    assert_eq!(chunks.get(key), None);
    assert_eq!(chunks.drain_dirty(), [key]);
    assert!(chunks.drain_dirty().is_empty());
}

#[test]
fn repeated_edits_drain_once_in_x_then_y_order() {
    let mut chunks = ChunkMap::new(4).unwrap();
    for key in [(2, -9), (-1, 3), (-1, -2)] {
        chunks.load(key, 0);
    }
    let expected = [(-1, -2), (-1, 3), (2, -9)];
    assert_eq!(chunks.drain_dirty(), expected);
    for key in [(-1, 3), (2, -9), (-1, 3)] {
        *chunks.get_mut(key).unwrap() += 1;
    }
    assert!(chunks.get_mut((-1, -2)).is_some());
    assert_eq!(chunks.drain_dirty(), expected);
    assert_eq!(chunks.get((-1, 3)), Some(&2));
    assert!(chunks.drain_dirty().is_empty());
}

#[test]
fn unload_and_reload_coalesce_to_one_key_with_latest_payload() {
    let mut chunks = ChunkMap::new(8).unwrap();
    let key = (-1, 0);
    chunks.load(key, 1);
    assert_eq!(chunks.drain_dirty(), [key]);
    assert_eq!(chunks.unload(key), Some(1));
    assert_eq!(chunks.load(key, 2), None);
    assert_eq!(chunks.drain_dirty(), [key]);
    assert_eq!(chunks.get(key), Some(&2));
    assert!(chunks.drain_dirty().is_empty());
}

#[path = "../tests/support/chunks.rs"]
mod chunks;

#[test]
fn signed_cells_round_trip_at_sixteen_cell_boundaries_without_dirtying() {
    assert!(ChunkMap::<u32>::new(0).is_none());
    assert!(ChunkMap::<u32>::new(-16).is_none());
    let mut map = ChunkMap::<u32>::new(16).unwrap();
    assert_eq!(map.get(chunks::KEY), None);
    assert!(map.drain_dirty().is_empty());
    map.load(chunks::KEY, 42);
    assert_eq!(map.drain_dirty(), [chunks::KEY]);
    for (cell, key, local) in [
        ((-17, 16), (-2, 1), (15, 0)),
        ((-16, 15), (-1, 0), (0, 15)),
        ((-15, 17), (-1, 1), (1, 1)),
        ((-1, 0), (-1, 0), (15, 0)),
        ((0, -1), (0, -1), (0, 15)),
        ((16, -17), (1, -2), (0, 15)),
    ] {
        let (found, offset) = map.locate(cell);
        assert_eq!((found, offset), (key, local));
        assert_eq!((found.0 * 16 + offset.0, found.1 * 16 + offset.1), cell);
    }
    assert_eq!(map.get((1, -2)), None);
    assert!(map.drain_dirty().is_empty());
}

#[test]
fn insertion_and_replacement_return_distinct_previous_payloads() {
    let mut empty = chunks::empty();
    assert_eq!(empty.load(chunks::KEY, 7), None);
    let mut loaded = chunks::loaded();
    assert_eq!(loaded.load(chunks::KEY, 7), Some(42));
    for mut map in [empty, loaded] {
        assert_eq!(map.get(chunks::KEY), Some(&7));
        assert_eq!(map.drain_dirty(), [chunks::KEY]);
        assert!(map.drain_dirty().is_empty());
    }
}

#[test]
fn mutable_access_alone_marks_a_clean_key_and_unload_invalidates_once() {
    let mut map = chunks::loaded();
    assert_eq!(map.get(chunks::KEY), Some(&42));
    assert_eq!(map.get((1, -2)), None);
    assert_eq!(map.get_mut((1, -2)), None);
    assert!(map.drain_dirty().is_empty());
    assert_eq!(map.get_mut(chunks::KEY).copied(), Some(42));
    assert_eq!(map.drain_dirty(), [chunks::KEY]);
    assert_eq!(map.unload(chunks::KEY), Some(42));
    assert_eq!(map.get(chunks::KEY), None);
    assert_eq!(map.drain_dirty(), [chunks::KEY]);
    assert_eq!(map.unload(chunks::KEY), None);
    assert!(map.drain_dirty().is_empty());
}

#[test]
fn dirty_square_drains_in_column_order_with_replaced_and_removed_keys() {
    let mut map = chunks::dirty();
    let keys = map.drain_dirty();
    assert_eq!(keys.len(), 64);
    for (i, &key) in (0_i32..64).zip(&keys) {
        assert_eq!(key, (i / 8 - 4, i % 8 - 4));
    }
    assert_eq!(map.get(chunks::KEY), Some(&7));
    assert_eq!(map.get((1, -2)), None);
    assert_eq!(map.get((-4, -4)), Some(&42));
    assert!(map.drain_dirty().is_empty());
}
