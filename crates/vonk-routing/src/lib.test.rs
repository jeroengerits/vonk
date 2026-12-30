use vonk_routing::{Route, RouteCache, RouteError, route};

#[test]
fn route_errors_preserve_source_and_ordinal() {
    assert_eq!(
        RouteError::InvalidRestriction((7, 3)).to_string(),
        "cannot block missing edge 3 from node 7"
    );
    assert_eq!(
        RouteError::InvalidNode(6).to_string(),
        "node 6 has no adjacency row"
    );
    assert_eq!(
        RouteError::CostOverflow.to_string(),
        "least route cost exceeds u64::MAX"
    );
}

#[test]
fn cheaper_trip_replaces_direct_edge_despite_zero_cost_cycle() {
    let graph = [
        vec![(2, 8), (1, 2)],
        vec![(1, 0), (3, 0)],
        vec![],
        vec![(1, 0), (2, 3)],
    ];
    assert_eq!(
        route(&graph, 0, 2, &[]),
        Ok(Some(Route {
            nodes: vec![0, 1, 3, 2],
            ordinals: vec![1, 1, 1],
            cost: 5,
        }))
    );
}

#[test]
fn equal_costs_prefer_lower_frontier_index_then_first_parallel_edge() {
    let graph = [
        vec![(2, 1), (1, 1), (1, 1)],
        vec![(3, 1)],
        vec![(3, 1)],
        vec![],
    ];
    assert_eq!(
        route(&graph, 0, 3, &[]),
        Ok(Some(Route {
            nodes: vec![0, 1, 3],
            ordinals: vec![1, 0],
            cost: 2,
        }))
    );
}

#[test]
fn same_node_has_an_empty_trip() {
    assert_eq!(
        route(&[vec![]], 0, 0, &[]),
        Ok(Some(Route {
            nodes: vec![0],
            ordinals: vec![],
            cost: 0,
        }))
    );
}

#[test]
fn overflow_loses_to_exact_max_even_when_discovered_first() {
    let graph = [
        vec![(1, 1), (2, u64::MAX)],
        vec![(3, u64::MAX)],
        vec![(3, 0)],
        vec![],
    ];
    assert_eq!(route(&graph, 0, 3, &[]).unwrap().unwrap().cost, u64::MAX);
    assert_eq!(
        route(&graph, 0, 3, &[(2, 0)]),
        Err(RouteError::CostOverflow)
    );
}

#[test]
fn overflowing_prefix_distinguishes_reachable_from_disconnected() {
    let graph = [
        vec![(1, u64::MAX)],
        vec![(2, 1)],
        vec![(3, 4)],
        vec![],
        vec![],
    ];
    let mut cache = RouteCache::default();
    for _ in 0..2 {
        assert_eq!(
            cache.route(&graph, 5, 0, 3, &[]),
            Err(RouteError::CostOverflow)
        );
        assert_eq!(cache.route(&graph, 5, 0, 4, &[]), Ok(None));
    }
}

#[test]
fn validates_endpoints_unvisited_edges_and_restrictions() {
    assert_eq!(route(&[], 0, 0, &[]), Err(RouteError::InvalidNode(0)));
    assert_eq!(route(&[vec![]], 0, 1, &[]), Err(RouteError::InvalidNode(1)));
    assert_eq!(
        route(&[vec![], vec![(2, 1)]], 0, 0, &[(1, 0)]),
        Err(RouteError::InvalidNode(2))
    );
    for edge in [(0, 0), (1, 0)] {
        assert_eq!(
            route(&[vec![]], 0, 0, &[edge]),
            Err(RouteError::InvalidRestriction(edge))
        );
    }
}

#[test]
fn restrictions_alone_change_parallel_edge_detour_and_reachability() {
    let graph = [vec![(2, 1), (2, 3), (1, 2)], vec![(2, 2)], vec![]];
    let mut cache = RouteCache::default();
    let mut trip = |blocked: &[(usize, usize)]| cache.route(&graph, 7, 0, 2, blocked).unwrap();
    assert_eq!(trip(&[]).unwrap().cost, 1);
    assert_eq!(trip(&[(0, 0)]).unwrap().ordinals, [1]);
    assert_eq!(trip(&[(0, 0), (0, 1)]).unwrap().nodes, [0, 1, 2]);
    assert_eq!(trip(&[(0, 0), (0, 1), (1, 0)]), None);
    assert_eq!(trip(&[]).unwrap().cost, 1);
}

#[test]
fn revision_refreshes_both_directions_and_owned_results_are_independent() {
    let mut graph = [vec![(1, 4)], vec![]];
    let mut cache = RouteCache::default();
    cache
        .route(&graph, 1, 0, 1, &[])
        .unwrap()
        .unwrap()
        .nodes
        .clear();
    assert_eq!(cache.route(&graph, 1, 1, 0, &[]), Ok(None));
    assert_eq!(
        cache.route(&graph, 1, 0, 1, &[]).unwrap().unwrap().nodes,
        [0, 1]
    );
    graph[0][0].1 = 8;
    graph[1].push((0, 3));
    assert_eq!(cache.route(&graph, 2, 0, 1, &[]).unwrap().unwrap().cost, 8);
    assert_eq!(cache.route(&graph, 2, 1, 0, &[]).unwrap().unwrap().cost, 3);
}
