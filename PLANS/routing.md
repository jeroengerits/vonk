# Routing: weighted trips

Follow the [parallel contract](README.md) in `crates/vonk-routing`.

1. Compute complete least-cost paths from indexed outgoing `(usize, u64)` pairs using Dijkstra, with deterministic ties and checked arithmetic. Preserve the existing unweighted pathfinding API.
2. Allow blocked edges for detours and cache successful or unreachable trips by endpoints and topology revision. Document invalidation for cost and restriction changes.
3. Test a cheaper multi-hop path, equal costs, cycles, overflow, disconnection, start at goal, blocked edges and cache invalidation.
4. Distinguish invalid inputs, unreachable destinations and unrepresentable optimal costs. Ignore overflow on a losing detour. Never cache errors as unreachable. Identify restrictions by source and outgoing ordinal; test restriction-only changes between cached requests.
