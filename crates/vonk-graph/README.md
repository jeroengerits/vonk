# vonk-graph

Use `Graph` to represent one-way and two-way roads between a fixed set of
zero-based junctions. Choose one `u64` cost unit for the snapshot, such as
seconds. Every cost from zero through `u64::MAX` is valid.

```rust
use vonk_graph::Graph;

let mut roads = Graph::new(4);
assert!(roads.add_directed(0, 1, 25));
assert!(roads.add_directed(0, 1, 10));
assert!(roads.add_bidirectional(1, 2, 15));

assert_eq!(roads.outgoing(0), &[(1, 25), (1, 10)]);
assert!(roads.reachable(0, 2));
assert!(!roads.reachable(2, 0));
assert_eq!(roads.weak_components(), [vec![0, 1, 2], vec![3]]);
```

Both insertion methods return `false` and leave the graph unchanged if either
index is outside `0..roads.node_count()`. Each insertion keeps duplicates and
adds a self-loop only once. An invalid source has an empty outgoing slice.
Reachability ignores costs and returns `false` for invalid endpoints. Every
valid node can reach itself. Weak components ignore direction and list nodes
in ascending order, with components ordered by their smallest node.

For routing, pass `|source| roads.outgoing(source).iter().copied()` to a
search that consumes outgoing pairs. Identify a directed edge by source and
its zero-based position in that slice. To supply flow edges, visit sources in
ascending order and entries in slice order, assigning capacities separately.
Rebuild the index mapping when junctions change and advance the route cache
revision whenever topology, costs or restrictions change.

Use `reachable` to check a directed trip. Use `weak_components` to group
islands of infrastructure where the direction of travel is irrelevant.

## Integration and checks

For `vonk_core::graph`, enable `graph` on `vonk-core`.

```sh
cargo test --locked -p vonk-graph
```
