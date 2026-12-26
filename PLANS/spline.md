# Spline: curved road centerlines

Follow the [parallel contract](README.md) in `crates/vonk-spline`, using `vonk-math`.

1. Represent planar cubic Bézier and uniform Catmull–Rom segments with Point2 controls. Evaluate positions and tangents.
2. Approximate arc length by bounded subdivision. Sample by traveled distance and offset along the local normal for lane previews.
3. Test endpoints, a straight segment with known length, a curved midpoint, offset orientation, invalid subdivisions and coincident controls. Document approximation and degenerate tangents.
