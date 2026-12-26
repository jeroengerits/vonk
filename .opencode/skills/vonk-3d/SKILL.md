---
name: vonk-3d
description: Diagnose Vonk 3D software rendering, camera and projection setup, homogeneous clipping, textured triangles, depth ties and missing pixels on Canvas3. Route 3D ray casts and spatial queries to vonk-query-contracts.
---

# Isolate a missing fragment

Use the [3D guide](../../../docs/3d.md) for the camera example and [rasterizer](../../../crates/vonk-render/src/raster.rs) for draw semantics. Verify features in the current manifest: `render3d` exposes drawing; select `geometry`, `collision` and `spatial` independently as needed.

1. Start with one opaque, untextured, two-sided triangle on a cleared `Canvas3`. Record a covered pixel and a background pixel. Trace `projection * view * model` on column vectors; visible points lie along camera negative Z. Send incorrect matrix products to `vonk-foundations`.
2. Inspect homogeneous coordinates before dividing by W. Clip depth spans zero to W. Compare a near-plane crossing with a fully outside face. Degenerate and nonfinite input must leave the frame unchanged.
3. Draw overlapping colored faces in both orders. Nearer fragments win; equal depths keep the first draw. Clear color and depth between frames and apply the 2D overlay last.
4. Add a tiny asymmetric texture with different vertex depths. Check downward V, nearest sampling and perspective-correct UVs. Compare alpha 127 and 128 over a farther face: a discarded fragment writes neither color nor depth.

From the root run `cargo test --locked -p vonk-render --features render3d --test raster` and `cargo check --locked -p vonk-core --no-default-features --features render3d --example cube`. Report the first failing stage and pixel. For a correct buffer shown incorrectly on desktop, follow `vonk-integration`.
