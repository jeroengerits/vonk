use vonk_board::*;

#[path = "../tests/support/boards.rs"]
mod boards;

#[test]
fn moving_the_same_footprint_distinguishes_a_blocked_tip_from_each_edge() {
    let board = boards::blocked();
    assert!(fits(&board, boards::footprint(0, 0), &0));
    assert!(!fits(&board, boards::footprint(1, 0), &0));
    assert!(fits(&board, boards::footprint(1, 1), &0));
    assert!(fits(&board, boards::footprint(2, 5), &0));
    for (x, y) in [(-1, 2), (1, -1), (3, 5), (2, 6)] {
        assert!(!fits(&board, boards::footprint(x, y), &0));
    }
}

#[test]
fn three_consecutive_removals_and_one_isolated_row_count_two_original_pairs() {
    let mut rows = boards::ROWS;
    let result = compact_rows(&mut rows, [0; 5], |row| !row.contains(&0));
    assert_eq!((result.removed, result.adjacent), (4, 2));
    let expected = [
        [0; 5],
        [0; 5],
        [0; 5],
        [0; 5],
        [1, 0, 0, 0, 0],
        [0, 0, 5, 0, 0],
        [0, 0, 0, 0, 7],
    ];
    assert_eq!(rows, expected);
    let again = compact_rows(&mut rows, [0; 5], |row| !row.contains(&0));
    assert_eq!((again.removed, again.adjacent), (0, 0));
    assert_eq!(rows, expected);
}

#[test]
fn neighbors_keep_horizontal_priority_and_reject_outside_origins() {
    assert_eq!(
        neighbors((3, 5), 5, 7).collect::<Vec<_>>(),
        [(2, 5), (4, 5), (3, 4), (3, 6)]
    );
    assert_eq!(
        neighbors((4, 6), 5, 7).collect::<Vec<_>>(),
        [(3, 6), (4, 5)]
    );
    for origin in [(5, 6), (4, 7), (usize::MAX, 0)] {
        assert_eq!(neighbors(origin, 5, 7).next(), None);
    }
}

#[test]
fn rejected_footprints_and_ordered_survivors() {
    let mut grid = [[1, 0], [1, 1], [2, 2], [0, 2], [3, 3]];
    assert!(fits(&grid, [(1, 0), (0, 3)], &0));
    for p in [(-1, 0), (0, 5), (0, 0)] {
        assert!(!fits(&grid, [p], &0));
    }
    let c = compact_rows(&mut grid, [0; 2], |r| !r.contains(&0));
    assert_eq!((c.removed, c.adjacent), (3, 1));
    assert_eq!(grid, [[0; 2], [0; 2], [0; 2], [1, 0], [0, 2]]);
    assert_eq!(
        neighbors((0, 0), 2, 3).collect::<Vec<_>>(),
        [(1, 0), (0, 1)]
    );
}
