# vonk-network

Edit straight roads or utility lines in a 2D world. Use one consistent world
unit for both `Point2` coordinates. Only shared junction IDs connect segments.
Crossings, parallel segments and coincident junctions stay independent.

## Dense graph snapshot

```rust
use std::collections::BTreeMap;
use vonk_math::Point2;
use vonk_network::{Network, NetworkError};

fn main() -> Result<(), NetworkError> {
    let mut roads = Network::new();
    let a = roads.add_junction(Point2::new(0., 0.))?;
    let b = roads.add_junction(Point2::new(8., 0.))?;
    let road = roads.add_segment(a, b)?;
    let (mid, _) = roads.split(road, Point2::new(4., 0.))?;
    assert!(roads.connected(a, b));

    let nodes: BTreeMap<_, usize> = roads.junctions().enumerate()
        .map(|(index, (id, _))| (id, index)).collect();
    let edges: Vec<_> = roads.segments()
        .map(|(_, [u, v])| (nodes[&u], nodes[&v])).collect();
    assert_eq!(edges, [(0, 2), (2, 1)]);

    let restored = roads.merge(mid)?;
    assert_eq!(roads.endpoints(restored), Some([a, b]));
    Ok(())
}
```

Enumerate live junctions in insertion order for zero-based `usize` indices.
For each segment, insert the permitted directions in the destination graph.
Keep parallel edges in insertion order and identify each by source index and
zero-based outgoing ordinal. Supply `u64` costs and capacities separately;
flatten by source then ordinal for flow. Rebuild the mapping and advance the
consumer's snapshot revision after edits.

Keep junction IDs in editor selections. Rebuild dense indices for routing after
a topology edit, then translate the result back through the same snapshot.

## Edit guarantees

IDs belong to a single network history. Successful edits retire replaced
handles permanently and append new ones. Splitting creates a fresh junction;
merging keeps the outer endpoint of the older incident segment first.
Use `incident` to inspect connections in live insertion order.

Coordinates must be finite. Segments must have distinct endpoint positions.
Splits require an exact interior point in the stored `f32` coordinates.
Choose representable points: rounding an interpolated point can move it off
the line. A merge requires exactly two segments with the junction strictly
between their outer endpoints on the same line. Rejected edits, including
stale handles and ID exhaustion, preserve the entire network and its next ID.

## Integration and checks

For `vonk_core::network`, enable `network` on `vonk-core`.

```sh
cargo test --locked -p vonk-network
```
