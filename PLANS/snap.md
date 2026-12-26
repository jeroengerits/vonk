# Snap: precise editing

Follow the [parallel contract](README.md) in `crates/vonk-snap`, using `vonk-math`.

1. Snap planar points to a grid and directions to angle increments. Specify midpoint rounding and units.
2. Find nearest vertices and clamped segment projections within a radius. Accept sampled spline polylines and report the winning segment and parameter.
3. Test negative grid positions, angle wrap, tied candidates, radius equality, degenerate edges, invalid spacing and empty input.
