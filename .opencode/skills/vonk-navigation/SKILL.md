---
name: vonk-navigation
description: Diagnose Vonk weighted graph reachability, restricted trips, stale route caches and directed capacity flow.
---
Read `crates/vonk-{graph,routing,flow}/README.md` for the relevant stage and confirm the contract in tests. Use a diamond plus an isolated vertex. Record directed edges, costs, restrictions and capacities separately.

1. In `vonk-graph`, compare reachability before and after reversing one edge. Check the component definition.
2. In `vonk-routing`, block the cheapest branch and compare cached and fresh trips after the documented invalidation step. Verify cost and endpoints; assert tie order only when guaranteed.
3. In `vonk-flow`, constrain the shared exit. Reconcile delivered quantities, capacity, demand and reported shortage.

Keep the packages independent. Test interchange through core. Use vonk-networking for junction edits and vonk-game-rules for board pathfinding.
