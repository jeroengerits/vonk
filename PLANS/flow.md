# Flow: capacity-limited distribution

Follow the [parallel contract](README.md) in `crates/vonk-flow`.

1. Accept directed indexed edges with integer capacities and node supplies and demands. Validate indices and totals.
2. Use a residual network with super source and sink to maximize delivery. Report per-edge flows in input order, delivered amounts, unmet demand and bottlenecks from the minimum cut.
3. Test competing sinks, parallel and reverse edges, a rerouting case, disconnected demand and overflow. Assert capacity bounds and conservation at every node.
