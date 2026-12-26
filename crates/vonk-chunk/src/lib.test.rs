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
