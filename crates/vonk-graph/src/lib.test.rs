use vonk_graph::Graph;

#[path = "../tests/support/roads.rs"]
mod roads;

#[test]
fn fixed_node_count_includes_isolated_nodes_before_and_after_insertion() {
    let empty = Graph::new(256);
    assert_eq!(empty.node_count(), 256);
    for node in 0..256 {
        assert!(empty.outgoing(node).is_empty());
        assert!(empty.reachable(node, node));
    }
    assert!(!empty.reachable(256, 256));
    let connected = roads::with_bridge(4, 5);
    assert_eq!(connected.node_count(), 256);
    assert!(connected.reachable(2, 2));
    assert!(!connected.reachable(0, 2));
    assert!(!connected.reachable(2, 255));
}

#[test]
fn parallel_insertions_preserve_ordinals_and_only_two_way_roads_add_a_return() {
    let mut directed = roads::diamond(5);
    assert!(directed.add_directed(0, 3, 9));
    assert_eq!(directed.outgoing(0), &[(3, 9), (1, 0), (3, 9)]);
    assert_eq!(directed.outgoing(3), &[(4, u64::MAX)]);
    assert!(!directed.reachable(3, 0));

    let mut paired = roads::diamond(5);
    assert!(paired.add_bidirectional(0, 3, 5));
    assert_eq!(paired.outgoing(0), &[(3, 9), (1, 0), (3, 5)]);
    assert_eq!(paired.outgoing(3), &[(4, u64::MAX), (0, 5)]);
    assert!(paired.reachable(3, 0));
}

#[test]
fn reversing_the_bridge_changes_reachability_but_preserves_weak_components() {
    let forward = roads::with_bridge(4, 5);
    let backward = roads::with_bridge(5, 4);
    assert_eq!(forward.outgoing(0), &[(3, 9), (1, 0), (3, 9)]);
    assert_eq!(forward.outgoing(4), &[(5, 1)]);
    assert_eq!(backward.outgoing(5), &[(4, 1), (6, 5)]);
    assert!(forward.reachable(0, 255));
    assert!(!backward.reachable(0, 255));
    assert!(!forward.reachable(255, 4));
    assert!(backward.reachable(255, 4));
    assert!(!backward.reachable(255, 0));

    let mut mainland: Vec<_> = (0..256).collect();
    mainland.remove(2);
    let expected = [mainland, vec![2]];
    assert_eq!(forward.weak_components(), expected);
    assert_eq!(backward.weak_components(), expected);
}

#[test]
fn empty_graph_has_no_valid_endpoints() {
    let mut graph = Graph::new(0);
    assert_eq!(graph.node_count(), 0);
    assert!(graph.outgoing(0).is_empty());
    assert!(!graph.reachable(0, 0));
    assert!(!graph.add_bidirectional(0, 0, 1));
    assert!(graph.weak_components().is_empty());
}

#[test]
fn one_way_exit_from_cycle_cannot_be_used_in_reverse() {
    let mut graph = Graph::new(5);
    assert!(graph.add_directed(0, 1, u64::MAX));
    assert!(graph.add_bidirectional(1, 2, 1));
    assert!(graph.add_directed(2, 3, 0));
    assert!(graph.reachable(0, 3));
    assert!(graph.reachable(2, 1));
    assert!(!graph.reachable(3, 0));
    assert!(!graph.reachable(2, 0));
    assert!(!graph.reachable(0, 4));
    assert!(graph.reachable(4, 4));
}

#[test]
fn parallel_edges_keep_source_local_ordinals_and_costs() {
    let mut graph = Graph::new(3);
    assert!(graph.add_directed(0, 2, 9));
    assert!(graph.add_directed(2, 1, 0));
    assert!(graph.add_bidirectional(0, 2, 3));
    assert!(graph.add_directed(0, 1, u64::MAX));
    assert!(graph.add_directed(0, 2, 9));
    assert_eq!(graph.outgoing(0), &[(2, 9), (2, 3), (1, u64::MAX), (2, 9)]);
    assert_eq!(graph.outgoing(2), &[(1, 0), (0, 3)]);
    assert!(graph.outgoing(1).is_empty());
}

#[test]
fn each_self_loop_insertion_appends_one_edge() {
    let mut graph = Graph::new(2);
    assert!(graph.add_directed(1, 1, 4));
    assert!(graph.add_bidirectional(1, 1, 5));
    assert_eq!(graph.outgoing(1), &[(1, 4), (1, 5)]);
    assert_eq!(graph.weak_components(), [vec![0], vec![1]]);
}

#[test]
fn invalid_endpoints_leave_all_edges_unchanged() {
    let mut graph = Graph::new(2);
    assert!(graph.add_directed(1, 0, 7));
    let before = graph.clone();
    for (from, to) in [(0, 2), (usize::MAX, 1), (2, 2)] {
        assert!(!graph.add_directed(from, to, 8));
        assert!(!graph.add_bidirectional(from, to, 8));
        assert_eq!(graph, before);
        assert!(!graph.reachable(from, to));
    }
    assert!(graph.outgoing(usize::MAX).is_empty());
}

#[test]
fn one_way_bridge_merges_islands_in_ascending_node_order() {
    let mut graph = Graph::new(7);
    assert!(graph.add_directed(5, 1, 1));
    assert!(graph.add_directed(6, 0, 1));
    assert!(graph.add_directed(3, 6, 1));
    assert_eq!(
        graph.weak_components(),
        [vec![0, 3, 6], vec![1, 5], vec![2], vec![4]]
    );

    assert!(graph.add_directed(5, 3, 1));
    assert_eq!(
        graph.weak_components(),
        [vec![0, 1, 3, 5, 6], vec![2], vec![4]]
    );
    assert!(!graph.reachable(0, 1));
    assert_eq!(graph.node_count(), 7);
}
