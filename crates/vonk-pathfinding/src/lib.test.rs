use vonk_pathfinding::next_step;
#[test]
fn routes_around_walls_and_rejects_unreachable_targets() {
    let grid = [[0, 1, 0], [0, 0, 0]];
    assert_eq!(next_step(&grid, (0, 0), (2, 0), |v| *v == 0), Some((0, 1)));
    assert_eq!(next_step(&grid, (0, 0), (1, 0), |v| *v == 0), None);
    assert_eq!(next_step(&grid, (0, 0), (3, 0), |_| true), None);
}
