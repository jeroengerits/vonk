use vonk_flow::{FlowEdge, FlowError, FlowResult, max_flow};

#[test]
fn allocation_errors_identify_the_invalid_input() {
    assert_eq!(
        FlowError::InvalidNode { edge: 4, node: 9 }.to_string(),
        "edge 4 references invalid node 9"
    );
    assert_eq!(
        FlowError::LengthMismatch.to_string(),
        "supply and demand lengths differ"
    );
    assert_eq!(
        FlowError::SupplyOverflow.to_string(),
        "total supply exceeds u64::MAX"
    );
    assert_eq!(
        FlowError::DemandOverflow.to_string(),
        "total demand exceeds u64::MAX"
    );
}

fn edge(from: usize, to: usize, capacity: u64) -> FlowEdge {
    FlowEdge { from, to, capacity }
}

fn solve(edges: &[FlowEdge], supply: &[u64], demand: &[u64]) -> FlowResult {
    let result = max_flow(edges, supply, demand).unwrap();
    assert_eq!(result.edge_flows.len(), edges.len());
    for len in [
        result.used_supply.len(),
        result.delivered.len(),
        result.unmet.len(),
        result.source_side.len(),
    ] {
        assert_eq!(len, supply.len());
    }

    let mut balance = vec![0_i128; supply.len()];
    let mut cut = 0_u128;
    let mut bottlenecks = Vec::new();
    for (i, e) in edges.iter().enumerate() {
        let flow = result.edge_flows[i];
        assert!(flow <= e.capacity);
        balance[e.from] -= i128::from(flow);
        balance[e.to] += i128::from(flow);
        if result.source_side[e.from] && !result.source_side[e.to] && e.capacity > 0 {
            assert_eq!(flow, e.capacity);
            bottlenecks.push(i);
            cut += u128::from(e.capacity);
        }
    }
    for (i, net) in balance.into_iter().enumerate() {
        assert!(result.used_supply[i] <= supply[i]);
        assert!(result.delivered[i] <= demand[i]);
        assert_eq!(result.unmet[i], demand[i] - result.delivered[i]);
        assert_eq!(
            net + i128::from(result.used_supply[i]),
            i128::from(result.delivered[i])
        );
        cut += u128::from(if result.source_side[i] {
            demand[i]
        } else {
            supply[i]
        });
    }
    assert_eq!(result.bottlenecks, bottlenecks);
    assert_eq!(result.total_delivered, result.delivered.iter().sum::<u64>());
    assert_eq!(cut, u128::from(result.total_delivered));
    result
}

#[test]
fn competing_sinks_follow_edge_order_for_equal_length_paths() {
    let result = solve(&[edge(0, 2, 4), edge(0, 1, 4)], &[5, 0, 0], &[0, 4, 4]);
    assert_eq!(result.delivered, [0, 1, 4]);
    assert_eq!(result.unmet, [0, 3, 0]);
    assert!(result.bottlenecks.is_empty());
}

#[test]
fn parallel_cut_edges_keep_their_indices_among_reverse_and_inert_edges() {
    let edges = [
        edge(0, 1, 2),
        edge(1, 0, u64::MAX),
        edge(0, 0, 9),
        edge(0, 1, 3),
        edge(0, 1, 0),
    ];
    let result = solve(&edges, &[8, 0], &[0, 7]);
    assert_eq!(result.edge_flows, [2, 0, 0, 3, 0]);
    assert_eq!(result.bottlenecks, [0, 3]);
    assert_eq!(result.source_side, [true, false]);
}

#[test]
fn reroutes_first_delivery_to_free_the_only_sink_for_another_supplier() {
    let edges = [edge(0, 2, 1), edge(0, 3, 1), edge(1, 2, 1)];
    let result = solve(&edges, &[1, 1, 0, 0], &[0, 0, 1, 1]);
    assert_eq!(result.edge_flows, [0, 1, 1]);
    assert_eq!(result.total_delivered, 2);
}

#[test]
fn local_delivery_leaves_disconnected_demand_unmet() {
    let result = solve(&[edge(1, 0, 5)], &[5, 0], &[2, 3]);
    assert_eq!(result.used_supply, [2, 0]);
    assert_eq!(result.unmet, [0, 3]);
    assert_eq!(result.source_side, [true, false]);
}

#[test]
fn cut_includes_supply_and_demand_limits_alongside_transport() {
    let edges = [edge(0, 1, 2), edge(1, 2, 8), edge(3, 2, 3)];
    let result = solve(&edges, &[6, 0, 0, 3], &[1, 0, 9, 0]);
    assert_eq!(result.source_side, [true, false, false, false]);
    assert_eq!(result.bottlenecks, [0]);
    assert_eq!(result.total_delivered, 6);
}

#[test]
fn empty_network_delivers_nothing() {
    assert_eq!(solve(&[], &[], &[]).total_delivered, 0);
}

#[test]
fn maximum_quantity_can_cross_multiple_edges() {
    let m = u64::MAX;
    let result = solve(&[edge(0, 1, m), edge(1, 2, m)], &[m, 0, 0], &[0, 0, m]);
    assert_eq!(result.edge_flows, [m, m]);
    assert_eq!(result.total_delivered, m);
}

#[test]
fn rejects_overflow_even_without_a_path() {
    assert_eq!(
        max_flow(&[], &[u64::MAX, 1], &[0, 0]),
        Err(FlowError::SupplyOverflow)
    );
    assert_eq!(
        max_flow(&[], &[0, 0], &[1, u64::MAX]),
        Err(FlowError::DemandOverflow)
    );
}

#[test]
fn validates_node_count_and_both_endpoints_even_at_zero_capacity() {
    assert_eq!(max_flow(&[], &[0], &[]), Err(FlowError::LengthMismatch));
    for invalid in [edge(1, 0, 0), edge(0, 1, 0)] {
        assert_eq!(
            max_flow(&[edge(0, 0, 1), invalid], &[0], &[0]),
            Err(FlowError::InvalidNode { edge: 1, node: 1 })
        );
    }
}
