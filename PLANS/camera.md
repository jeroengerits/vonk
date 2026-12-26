# Camera: map navigation

Follow the [parallel contract](README.md) in `crates/vonk-camera`, using `vonk-math`.

1. Model an orbit camera around a Point3 target with pan, pitch limits and bounded zoom. Keep input bindings external.
2. Produce view and orthographic or perspective projection matrices using Vonk conventions. Validate clipping planes, aspect and finite parameters.
3. Test target centering, transformed points at known depths, zoom bounds, pan, pitch singularities and invalid projections. Document handedness and multiplication order.
