# Terrain: editable elevation

Follow the [parallel contract](README.md) in `crates/vonk-terrain`.

1. Validate rectangular height samples and dimensions. Expose bilinear elevation and slope queries in documented grid units.
2. Add radial deformation with falloff and a simultaneous thermal erosion step transferring height between neighboring cells.
3. Check a planar ramp, last-row sampling, brush boundaries, uniform surfaces and height conservation. Reject invalid edits without partial writes.
