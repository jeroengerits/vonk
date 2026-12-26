use vonk_pathfinding::next_step;
#[test]
fn routes_around_walls_and_rejects_unreachable_targets() {
    let grid = [[0, 1, 0], [0, 0, 0]];
    assert_eq!(next_step(&grid, (0, 0), (2, 0), |v| *v == 0), Some((0, 1)));
    assert_eq!(next_step(&grid, (0, 0), (1, 0), |v| *v == 0), None);
    assert_eq!(next_step(&grid, (0, 0), (3, 0), |_| true), None);
}
#[test]
fn graph_search_handles_cycles_and_preserves_edge_order() {
    let edges = |n| match n {
        'a' => vec!['c', 'b'],
        'b' | 'c' => vec!['a', 'd'],
        _ => vec![],
    };
    assert_eq!(vonk_pathfinding::next_step_by('a', 'd', edges), Some('c'));
    assert_eq!(vonk_pathfinding::next_step_by('a', 'z', edges), None);
    assert_eq!(vonk_pathfinding::next_step_by('a', 'a', edges), None);
}
