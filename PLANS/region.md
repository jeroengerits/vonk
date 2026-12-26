# Region: district boundaries

Follow the [parallel contract](README.md) in `crates/vonk-region`, using `vonk-math`.

1. Validate simple convex Point2 polygons. Expose ordered boundaries, area and boundary-aware containment.
2. Split by a straight line into two valid polygons. Detect adjacency by shared boundary length, excluding corner-only contact and overlapping interiors.
3. Test both windings, invalid rings, a cut through vertices, tangent cuts, area conservation and partial shared edges. Document convex scope and precision.
4. Report no split for tangency and vertex-only contact.
