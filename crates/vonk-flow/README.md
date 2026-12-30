# vonk-flow

Find the maximum quantity a directed network can deliver in one allocation.
Use the same whole unit for supply, demand and capacity, such as crates per
turn. Each call borrows its inputs and returns an independent result.

```rust
use vonk_flow::{FlowEdge, FlowError, max_flow};

fn main() -> Result<(), FlowError> {
    let roads = [
        FlowEdge { from: 0, to: 1, capacity: 2 },
        FlowEdge { from: 0, to: 1, capacity: 3 },
    ];
    let result = max_flow(&roads, &[8, 0], &[0, 7])?;
    assert_eq!(result.total_delivered, 5);
    assert_eq!(result.edge_flows, [2, 3]);
    assert_eq!(result.delivered, [0, 5]);
    assert_eq!(result.unmet, [0, 2]);
    assert_eq!(result.bottlenecks, [0, 1]);
    Ok(())
}
```

Supply and demand use the same zero-based node indices. Their lengths must
match and each sum must fit in `u64`. The totals may differ. Out-of-range
endpoints return an error even on zero-capacity edges. Empty networks are
valid. Local supply can satisfy local demand without using an edge.

For a graph snapshot, flatten edges by source index then outgoing insertion
ordinal. Assign capacities independently of travel costs. `edge_flows` keeps
that order, including parallel and reverse edges. Self-loops carry zero.
The solver uses breadth-first augmenting paths (Edmonds–Karp), visiting
suppliers in node order and residual arcs in insertion order. Equal inputs
give the same allocation. Competing consumers have no fairness guarantee.

`source_side` marks nodes reachable from the super source after solving.
`bottlenecks` lists positive-capacity input edges leaving that set in input
order. The complete minimum cut also includes supply at nodes outside the
set and demand at nodes inside it. These three contributions sum to
`total_delivered`. If supply runs out, demand can remain unmet even when
the bottleneck list is empty.

Use `max_flow` for the amount a network can deliver. To choose a single least-
cost path for a vehicle, use `vonk-routing` with travel costs instead of
capacities.

## Integration and checks

For `vonk_core::flow`, enable `flow` on `vonk-core`.

```sh
cargo test --locked -p vonk-flow
```
