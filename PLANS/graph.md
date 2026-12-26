# Graph: transport topology

Follow the [parallel contract](README.md) in `crates/vonk-graph`.

1. Build an indexed adjacency list for a fixed node count with weighted directed and bidirectional insertion. Define duplicate and self-loop behavior.
2. Expose deterministic outgoing `(usize, u64)` pairs for route search, directed reachability and weakly connected components including isolated nodes.
3. Test one-way streets, cycles, parallel costs, isolated nodes and invalid endpoints. Reject invalid insertions before mutation. Verify component order after connecting two islands.
