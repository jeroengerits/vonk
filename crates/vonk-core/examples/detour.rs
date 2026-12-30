use vonk_core::{
    flow::{FlowEdge, max_flow},
    graph::Graph,
    routing::route,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut roads = Graph::new(4);
    let mut pipes = Vec::new();
    for (from, to, minutes, capacity) in [(0, 1, 2, 3), (1, 3, 2, 3), (0, 2, 4, 8), (2, 3, 3, 6)] {
        assert!(roads.add_directed(from, to, minutes));
        pipes.push(FlowEdge { from, to, capacity });
    }

    let costs: Vec<_> = (0..roads.node_count())
        .map(|node| roads.outgoing(node).to_vec())
        .collect();
    let normal = route(&costs, 0, 3, &[])?.ok_or("no route")?;
    assert_eq!(normal.nodes, [0, 1, 3]);
    let supply = [10, 0, 0, 0];
    let demand = [0, 0, 0, 10];
    let before = max_flow(&pipes, &supply, &demand)?;
    assert_eq!(before.total_delivered, 9);

    let (source, ordinal) = (1, 0);
    let destination = costs[source][ordinal].0;
    let detour = route(&costs, 0, 3, &[(source, ordinal)])?.ok_or("no detour")?;
    assert_eq!(detour.nodes, [0, 2, 3]);
    pipes.retain(|edge| (edge.from, edge.to) != (source, destination));
    let after = max_flow(&pipes, &supply, &demand)?;
    assert_eq!(after.total_delivered, 6);
    println!(
        "Detour: {:?}, unmet demand: {}",
        detour.nodes, after.unmet[3]
    );
    Ok(())
}
