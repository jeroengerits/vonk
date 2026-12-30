---
name: vonk-3d
description: Diagnose Vonk 3D software rendering, camera and projection setup, homogeneous clipping, textured triangles, depth ties and missing pixels on Canvas3. Route 3D ray casts and spatial queries to vonk-query-contracts.
---

# Isolate a missing fragment

For [shared WGSL](../../../crates/vonk-shader/README.md), validate entry points
with `bash scripts/verify.sh --package vonk-shader --test lib`. Check the
matching pipeline in `vonk-render` and the Col d'Or film pass for `vs_full`.

For [world particles](../../../crates/vonk-render/README.md#world-space-particles)
run `cargo test --locked -p vonk-render --features gpu3d --test gpu world_particles -- --ignored`.
Compare the edge mask before and after a camera shift. Equal depths keep
the scene; blended particles leave depth unchanged.

For [hierarchical object LOD](../../../docs/3d.md#hierarchical-object-lod)
run `cargo test --locked -p vonk-render --features gpu3d --test hlod -- --include-ignored`.
Compare the foreground mask throughout the fade, then check `HlodStats`
for new uploads at a stationary eye and evictions after moving away.
After `Hlod::replace`, compare the edited hierarchy with a fresh build at
each fade position. Resolve objects by original input index across splits.

For [HDR lighting](../../../docs/3d.md#hdr-lighting), run the `hdr` example
with `gpu3d`. Check that above-white emission remains distinguishable, bloom
crosses the silhouette and occlusion darkens only the ambient contribution.

Use the [3D guide](../../../docs/3d.md) for the camera example and [rasterizer](../../../crates/vonk-render/src/raster.rs) for draw semantics. Verify features in the current manifest: `render3d` exposes drawing; select `geometry`, `collision` and `spatial` independently as needed.

1. Start with one opaque, untextured, two-sided triangle on a cleared `Canvas3`. Record a covered pixel and a background pixel. Trace `projection * view * model` on column vectors; visible points lie along camera negative Z. Send incorrect matrix products to `vonk-foundations`.
2. Inspect homogeneous coordinates before dividing by W. Clip depth spans zero to W. Compare a near-plane crossing with a fully outside face. Degenerate and nonfinite input must leave the frame unchanged.
3. Draw overlapping colored faces in both orders. Nearer fragments win; equal depths keep the first draw. Clear color and depth between frames and apply the 2D overlay last.
4. Add a tiny asymmetric texture with different vertex depths. Check downward V, nearest sampling and perspective-correct UVs. Compare alpha 127 and 128 over a farther face: a discarded fragment writes neither color nor depth.

From the root run `cargo test --locked -p vonk-render --features render3d --test raster` and `cargo check --locked -p vonk-core --no-default-features --features render3d --example cube`. Report the first failing stage and pixel. For a correct buffer shown incorrectly on desktop, follow `vonk-integration`.

For GPU materials check `gpu3d` in isolation, then `gltf` with the
[canopy example](../../../docs/3d.md#import-a-lit-model). On a graphics host run
`cargo test --locked -p vonk-render --features gltf --test gpu --test model -- --include-ignored`.
Compare the two texture regions with the light facing toward and away from
the normals. Record the adapter and whether hardware tests actually ran.

For [PBR shadows](../../../docs/3d.md#metallic-roughness-and-shadows), compare
the occluded receiver with a directional-light-off draw. Ambient and
emission must survive. Check the packed texture's green and blue channels
separately and compare a zero normal scale with an absent normal map.

For [instanced scenes](../../../docs/3d.md#instanced-scenes), reuse the same
resource handles across frames. Move the casters, check both old and new
shadow pixels on a separate receiver and verify a sheared model's normal.

For [two-bone IK](../../../docs/3d.md#two-bone-inverse-kinematics), compare
the animated shoulder and local tip at weights zero and one, then flip the pole.
For [skeletal animation](../../../docs/3d.md#skeletal-animation), run
`cargo test --locked -p vonk-render --features gltf --test skin --test model -- --include-ignored`
on a graphics host. Check the bind pose and the two clip endpoints before
the local-space blend. Compare the weighted elbow displacement with the
hand and verify that seeking back restores the original pixels.

For [cooked skins](../../../crates/vonk-render/README.md#cooked-skins), run
`bash scripts/verify.sh --package vonk-render --features gpu3d --test cooked_skin`.
Compare the [packaged robot and duet](../../../crates/vonk-core/README.md#packaged-scene)
on one adapter with `gltf` enabled only during the build.
