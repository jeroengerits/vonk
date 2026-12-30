# vonk-routing

Find complete least-cost trips over a borrowed directed graph. Use `route` for
one trip or `RouteCache` for repeated requests. Both leave the graph unchanged.

```rust
use vonk_routing::{RouteCache, RouteError, route};

fn main() -> Result<(), RouteError> {
    let roads = [vec![(1, 2), (1, 6), (2, 5)], vec![(2, 1)], vec![]];
    let mut cache = RouteCache::default();
    let trip = cache.route(&roads, 7, 0, 2, &[])?.expect("connected");
    assert_eq!(trip.nodes, [0, 1, 2]);
    assert_eq!(trip.ordinals, [0, 0]);
    assert_eq!(trip.cost, 3);

    let closed = [(0, 0)];
    let detour = cache.route(&roads, 7, 0, 2, &closed)?.expect("direct road");
    assert_eq!(detour.ordinals, [2]);
    assert_eq!(detour.cost, 5);
    assert_eq!(route(&roads, 2, 0, &[])?, None);
    Ok(())
}
```

Rows use zero-based `usize` node indices. Each `(destination, u64 cost)` uses
the same caller-defined unit, such as ticks. A restriction `(source, ordinal)`
blocks one directed edge by its zero-based position in the original row.
Dijkstra settles equal-cost candidates by smaller node index. The first path
to reach a node at its best cost wins, so equal parallel edges use row order.

An identical start and goal yields one node, no hops and zero cost. Invalid
endpoints, edge destinations (even on unused rows) and restrictions return
errors. An unreachable goal yields `Ok(None)`. Only a least cost above
`u64::MAX` yields `CostOverflow`; an overflowing detour cannot spoil a cheaper trip.

Use one cache per graph. Change the `u64` revision after any cost, topology,
index or row order edit. Hits trust that revision. Changing the restriction
list alone automatically invalidates cached trips, even when reordering it.
The cache keeps one owned result per ordered endpoint pair for the current
snapshot. Errors leave existing entries intact.

A closure identifies an edge by `(source, ordinal)`. For example, `(0, 1)`
blocks only the second road out of node zero, even when both roads lead to
the same destination.

## Integration and checks

For `vonk_core::routing`, enable `routing` on `vonk-core`.

```sh
cargo test --locked -p vonk-routing
```
