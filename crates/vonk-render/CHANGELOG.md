# vonk-render changelog

## Unreleased

### Added

- `Lens` and `Gpu3::render_lens` for optional spatial edge smoothing and projected-depth focus in the HDR resolve.

- Optional `GpuMaterial::probe` for hemispherical bounce light, rough reflections and thin glass transmission from a world-space environment.

- `GpuMaterial::clear_coat` switches a smooth dielectric layer on for direct PBR lighting. Uploads start with the layer disabled.

- `FilmRenderer::with_triangle_access` exposes the packed vertices and indices
  to the scene vertex shader for calculations across a complete triangle.

- `gpu3d` exposes the renderer's embedded WGSL via `vonk_render::shader`,
  including a fullscreen vertex stage for custom film passes.

- `FilmRenderer` (`gpu3d`) draws packed indexed geometry with custom WGSL,
  optional shadows, a linear HDR environment, post-processing, atomic shader
  reload and optional GPU timings.

- `Gpu3::render_faded` supports independent coverage intervals per
  instance in camera and directional shadow passes. Hierarchical object
  LOD continues to use an unshadowed view.

- `Hlod::generate` simplifies planar triangle fans. `Hlod::replace`
  regenerates a proxy after geometry edits and rebuilds spatial clusters
  using stable input indices.

- `Gpu3::render_world_particles` draws seeded world-space emitters with the
  scene camera and read-only depth testing. Try `particles` with `world=true`.

- `Skin::surfaces` and `Gpu3::upload_skin_primitive` expose each primitive
  and material on a shared rig. Multi-primitive skins use VSKN v2. Upgrade
  readers before shipping v2. Single-primitive assets retain VSKN v1.

- `Skin::cook` and `Skin::from_cooked` round-trip an animated PBR primitive,
  rig and clips in VSKN v1. `gpu3d` now includes pose evaluation, two-bone
  IK and GPU skinning. Only source import requires `gltf`.

- `gpu3d` exposes `Emitter` and `Gpu3::render_particles` for instanced
  screen-space effects. The `particles` example exports configurable frames.

- `gpu3d` adds `Hlod` and `HlodStats` for spatial clustering, distance
  selection, screen-door fades and resident static proxy meshes.

- `gpu3d` exposes `Surface` and the VSUR v1 static PBR cooker and loader.
  Cooked surfaces load without the `gltf` feature.

- `Gpu3::render_profiled` reports optional main-pass device time alongside
  the usual PBR pixels.

- `Skin::pose_ik` applies two-bone inverse kinematics to blended clips with
  target and pole controls, shoulder swing and elbow flexion limits.

- `Gpu3::render_fog` blends HDR surfaces toward a sky color by camera distance.

- `Gpu3::render_hdr` preserves bright PBR highlights in half-float targets
  and resolves exposure, bloom, ambient occlusion and Reinhard tone mapping on the GPU.

- Check clipped RGB footprints, translucent atlas layers, depth reset and
  GPU readback against the benchmark inputs. Scene benchmarks now consume
  every ordered command and draw overlapping red and blue frames.

- Import a skinned glTF or GLB primitive with `import_skin`, sample and
  blend local joint transforms, and deform reusable geometry on the GPU
  for scene and shadow passes. Available with `gltf`.

- Upload immutable meshes and materials once. `Gpu3::render_scene` draws
  transformed instances with shared camera depth and directional shadows.

- `Gpu3::render_pbr` supports metallic-roughness shading, tangent-space normal
  maps, emissive surfaces and a directional shadow pass. `import_pbr` reads
  these properties from embedded glTF or GLB materials.

- `Gpu3::render_lit` samples sRGB albedo and lights interpolated normals with
  ambient and directional light. Enable `gltf` to import embedded triangle primitives.

- `gpu3d` renders indexed, vertex-colored triangles to an offscreen RGBA8
  target with a transform uniform, WGSL shaders and depth testing.
- The native readback test checks the adapter diagnostic before and after drawing.

- Tests check viewport coordinates, source texture identity, RGBA bytes
  and canvas dimensions alongside rendered pixels.

- Benchmark cases for canvas fills, colors, rectangles, sprites, camera
  transforms and layered scene drawing. With `render3d`, the suite also
  covers depth buffers and triangle drawing.

- Guidance on keeping overlays fixed while the camera moves.

- [Rendering guide](README.md) with a camera offset and fixed HUD.

- `Canvas::disk` and `Canvas::oval` draw filled, clipped shapes from center coordinates and radii. Zero radii produce a point or line.

- Added `Canvas::rect` to fill a clipped rectangle from its top-left coordinates, width and height.

### Changed

- Updated the optional GPU backend to wgpu 31 and pollster 1. Film uploads use write-only staging buffers, and mapped readback errors propagate to the caller. The glTF importer uses base64 0.23.

- Updated GPU pipelines, validation scopes and readback for wgpu 31. Updated pollster and the optional base64 decoder used by the glTF importer.

- Film geometry buffers grow in 64 KiB increments with 25% headroom on
  incremental growth, reducing unused space for large meshes.

- Drawing benchmarks start with a fresh canvas and prepared paint.

## Development history

- 2026-12-26 (`9734bad`): Added the optional `render3d` feature for depth-tested textured triangles and 2D overlays.
- 2026-12-25 (`65c4014`): Added RGBA textures, sprite atlases, cameras and ordered scene layers.
- 2026-12-25 (`0ae1ed9`): Added diamond drawing and `cut_rect` to the canvas.
- 2026-12-25 (`9deeb92`): Introduced the RGB24 software canvas for drawing game frames.
