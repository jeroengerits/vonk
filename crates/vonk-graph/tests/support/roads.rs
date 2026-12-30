use vonk_graph::Graph;

pub fn diamond(nodes: usize) -> Graph {
    let mut roads = Graph::new(nodes);
    assert!(roads.add_directed(0, 3, 9));
    assert!(roads.add_directed(0, 1, 0));
    assert!(roads.add_directed(3, 4, u64::MAX));
    assert!(roads.add_directed(1, 4, u64::MAX));
    roads
}

pub fn with_bridge(from: usize, to: usize) -> Graph {
    let mut roads = diamond(256);
    assert!(roads.add_directed(0, 3, 9));
    assert!(roads.add_directed(from, to, 1));
    for node in 6..256 {
        assert!(roads.add_bidirectional(node - 1, node, 5));
    }
    roads
}
