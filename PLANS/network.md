# Network: editable infrastructure

Follow the [parallel contract](README.md) in `crates/vonk-network`, using `vonk-math`.

1. Store planar junctions and straight segments with stable identifiers. Expose live endpoints and connectivity for road or utility consumers.
2. Split a segment at an interior position and merge two incident segments through a degree-two junction. Validate all edits before commit.
3. Test split/merge round trips, branching, disconnected islands, stale handles and degenerate segments. Document the mapping to dense graph indices.
4. Reject merges that change the centerline. Verify rejected edits preserve handles and connectivity.
