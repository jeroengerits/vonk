# Field: influence and heatmaps

Follow the [parallel contract](README.md) in `crates/vonk-field`, using `vonk-math`.

1. Store rectangular scalar and Vector2 samples with checked spatial access. Provide continuous sampling.
2. Propagate influence with simultaneous four-neighbor diffusion and explicit boundary behavior. Map scalar ranges to normalized heatmap values.
3. Test a central impulse, no leakage at edges, vector interpolation, a constant field and invalid dimensions or diffusion rate. Verify mass conservation within tolerance.
