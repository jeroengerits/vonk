use vonk_board::*;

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
