# vonk-render

`Gpu3::render_lens(batches, view, hdr, fog, lens)` returns tone-mapped
sRGB RGBA8. `Lens::default()` preserves `render_fog` output. Set `edge_aa`
to smooth contrast edges and `focus_depth` to a projected depth in `[0, 1]`
to soften out-of-focus pixels. For a perspective camera with positive
near and far distances, use `far / (far - near) * (1 - near / distance)`.
The 5×5 spatial blur can blend across silhouettes. Neither filter retains
previous frames. Set `focus_depth` to `None` for uniform sharpness.

Assign `Some(LightProbe { sky, ground, center, radius, radiance, transmission })`
to `GpuMaterial::probe` after upload. Sky and ground supply linear RGB
hemispherical illumination. The spherical source uses a world-space center
and radius. Increasing material roughness spreads and dims its reflection.
Use nonnegative finite colors and radius, a finite center, and transmission
from zero (opaque) to one (thin glass, IOR 1.5). Zero radius disables the source.
`None` preserves direct lighting and the existing ambient term.

The probe works outside the camera frustum. It approximates the environment
without sampling other meshes or tracking occlusion. Glass writes depth and
casts an opaque shadow. The probe belongs to the uploaded material; VSUR
files need no migration.

Set `material.clear_coat = true` on the `GpuMaterial` returned by
`Gpu3::upload_material` to layer a smooth dielectric highlight over direct
PBR lighting. This per-upload option defaults to false. It leaves cooked
materials and the ambient and emissive terms unchanged.

With `gpu3d`, `vonk_render::shader` exposes the [WGSL collection](../vonk-shader/README.md).
Include `shader::FULLSCREEN` in a `FilmRenderer` source to supply `vs_full`.

## Cooked skins

With `gltf`, call `import_skin(bytes)?.cook()?` during the asset build.
With `gpu3d` alone, call `Skin::from_cooked(bytes)?`, then `Skin::pose` or
`Skin::pose_ik` and `Gpu3::upload_skin` / `Gpu3::skin_mesh`. The loader
needs neither the source file nor a device. See the [packaged robot](../vonk-core/README.md#packaged-scene)
for a source-to-runtime image comparison.

`Skin::cook` emits VSKN v1 for one primitive and v2 for 2–1,024 primitives.
Both store little-endian 32-bit integers and floats. After `VSKN` and the
version, v2 adds a primitive count. Each primitive stores a byte count, a
complete VSUR record with its material, then four joint indices and four
normalized weights per vertex. One rig and clip set follows the primitives.
The counted node table stores
a parent index (`u32::MAX` for roots), translation, original XYZW quaternion
and scale. Each joint has a node index and a row-major inverse bind matrix.
Each clip stores counted tracks with a node, channel tag (translation 0,
rotation 1, scale 2; add 4 for linear interpolation), key count, increasing
times and matching values. The loader derives hierarchy order and duration.

The format supports one mesh of opaque primitives, up to 65,536 nodes and
65,536 clips, and a 256 MiB record. Bound reads before decoding. Use a
checksummed package for integrity. Run the independent format fixture with
`cargo test --locked -p vonk-render --no-default-features --features gpu3d --test cooked_skin`.

Iterate `skin.surfaces().enumerate()` in mesh order and upload each
`gpu.upload_skin_primitive(&skin, index)?` alongside its material. Sample
one pose and pass it to `gpu.skin_mesh` for every draw. `skin.surface` and
`gpu.upload_skin(&skin)` access the first primitive. Older readers require
v1, so update them before shipping multi-primitive assets.

## GPU particle emitters

### World-space particles

```sh
cargo run --locked -p vonk-render --features gpu3d --example particles -- target/world-sparks.ppm world=true tick=90 seed=17
cargo test --locked -p vonk-render --features gpu3d --test gpu world_particles -- --ignored
```

The scene places a blue triangle across the plume. Sparks pass in front
of it and disappear behind it. Use `Gpu3::render_world_particles(batches,
view, &emitters, tick)` with `WorldEmitter` and the same `PbrView` used by
`render_scene`. Set `origin` to the world-space center at birth, `velocity`
to displacement per tick and `spread` to the maximum random offset on each
of the three velocity axes. `size` gives the initial and final side lengths
in world units. The example converts `vx` and `vy` from hundredths of a
world unit per tick (positive Y down in the CLI) and size from 1/120 units.

The vertex shader projects the center through `view.transform` and uses
the camera's vertical scale for a square billboard. `max_pixels` caps its
projected side, default 128. Each instance counts its cap squared toward
the 67,108,864-pixel frame budget. The pass reads opaque depth with strict
less-than comparison. Particles never write depth. They blend in emitter
order, oldest first within each emitter, without transparency sorting.
Seeking to a tick reconstructs seeded linear motion without prior frames.

### Screen-space particles

```sh
cargo run --locked -p vonk-render --features gpu3d --example particles -- target/sparks.ppm rate=360 life=36 vx=0 vy=-4 start=fff48eff end=f0260c00 size=8 final_size=1 tick=90 seed=17
```

Edit the command arguments to preview a 320 × 240 frame. Colors are
`RRGGBBAA`. Pass a slice of [emitters](../vonk-particle/README.md#emitters)
to `Gpu3::render_particles(batches, view, &emitters, tick)`. The CPU
calculates the live range. A vertex shader evaluates motion, color and
size from one uniform per emitter. Each instance draws a square over the
lit scene in screen pixels, with straight alpha and no depth test.
Later emitters draw over earlier ones. Pass empty batches for a black backdrop.

The renderer accepts up to 256 emitters, 65,536 live instances and
67,108,864 potential pixels per frame, counting each live square at its
larger endpoint size before clipping. Run the GPU regression on an adapter:

```sh
cargo test --locked -p vonk-render --features gpu3d --test gpu emitter_pixels -- --ignored
```

## Cooked surfaces

`Surface<PbrMaterial>::cook` writes one static primitive in mesh-local
coordinates. Use `import_pbr` with `gltf` at build time. At runtime,
`gpu3d` alone provides `Surface::from_cooked`, including validation of
triangle indices, finite attributes, unit normals, material factors and
texture dimensions. Bound input size before decoding. Store records in
a checksummed archive. See the [gallery](../vonk-core/README.md#cooked-scene).

VSUR v1 uses little-endian 32-bit numbers. The `VSUR` tag precedes the
version, vertex count and index count. Each vertex holds 11 floats:
position, linear RGB, normal and UV. Unsigned indices follow. Nine floats
encode base RGB, metallic, roughness, normal scale and emissive RGB.
Four maps follow in base, metallic-roughness, normal and emission order.
Each holds unsigned width and height followed by tightly packed RGBA8;
two zero dimensions indicate an absent map. Rebuild unsupported versions
from source. Skins, animations and node transforms are outside this format.

## Hierarchical object LOD

`Gpu3::render_faded` accepts one coverage slice per batch. Leave a slice
empty for full coverage or supply one `[start, end]` per transform. The
shader keeps ranks `start..end` of a repeating 8×8 mask. Complementary
intervals let [vegetation](../vonk-core/README.md#streamed-vegetation)
crossfade in two instanced draws per pass with shared meshes and material.
With `PbrView::shadow`, the light pass applies the same intervals to
shadow-map texels. Overlapping silhouettes keep full shadow coverage.

With `gpu3d`, call `Hlod::generate(details, distance)` to build proxies
from indexed meshes, or `Hlod::new(pairs, distance)` for authored proxies.
`tree.replace(index, detail)` regenerates one proxy using the original input
index, rebuilds the hierarchy and drops cached GPU meshes. The next render
uploads the active selection. Failed replacements keep the old tree.
Automatic simplification preserves fan boundaries and can remove interior
color detail. Meshes without eligible planar fans keep their triangle count.
See [the town example and transition limits](../../docs/3d.md#hierarchical-object-lod).

## Programmable HDR rendering

With `gpu3d`, pass one WGSL source to `FilmRenderer::new(width, height, source)`.
See the [test shader](tests/film.wgsl) and [packed triangle](src/film.test.rs).
`reload` replaces all pipelines together on success. A rejected shader leaves
the previous pipelines and uploaded environment usable.

`render_packed` takes a triangle list of `u32` indices. Pack each vertex as
`[x.to_bits(), y.to_bits(), z.to_bits(), u32::from_le_bytes([r, g, b, material])]`.
Locations 0 and 1 receive `vec3f` and normalized `vec4f`. All passes use group
0 binding 0 for twelve uniform `vec4f`s.

Use `FilmRenderer::with_triangle_access(width, height, source)` for flat
normals or other per-face calculations. Only `vs_scene` changes its input:
`@builtin(vertex_index)` addresses the corner in the index list. Group 1
provides read-only storage arrays of `vec4u` vertices at binding 0 and
`u32` indices at binding 1. See [the vertex stage](tests/triangle-access.wgsl).
This reuses the shadow pass buffers and requires two storage bindings.
The device's storage binding size limits each geometry buffer.

| Entry points | Target | Additional bindings |
|---|---|---|
| `vs_shadow` | 1024² Depth32Float | None |
| `vs_scene`, `fs_scene` | RGBA16Float and Depth32Float | 1 shadow depth, 2 linear less-equal comparison sampler, 6 environment |
| `vs_full`, `fs_post` | RGBA8Unorm | 3 HDR color, 4 scene depth, 5 linear sampler, 6 environment |

`uniforms[0][3] < 1` skips shadow rendering and binds a 1×1 depth of 1.
`set_environment` accepts 128×64 finite linear RGBA texels in row order.
Read this initially black RGBA32Float texture with `textureLoad`. Generate a
full-screen triangle from vertex indices 0 through 2 in `vs_full`. The result
is tightly packed RGBA8 in top-down order. `gpu_us()` spans the first active
pass through post and excludes CPU readback. It returns `None` when timestamps
are unavailable.

## GPU pass timing

With `gpu3d`, `Gpu3::render_profiled` accepts the same inputs as
`render_scene` and returns RGBA pixels plus an optional duration. Only
the main color pass receives timestamps. Shadow work, readback and host
time are excluded. Devices without timestamp support, equal or reversed
timestamps and insufficient readback space yield `None`. Ordinary draws
allocate no query buffers. See the [trace example](../vonk-debug/README.md#capture-a-profile).

Use `Gpu3::render_fog` with `gpu3d` for exponential world-space fog.
See [daylight and weather](../../docs/3d.md#daylight-and-weather) for the
camera, sky color and density conventions.

With `gpu3d`, pass your scene batches, view and `Hdr::default()` to
`Gpu3::render_hdr` for [tone mapping, bloom and ambient occlusion](../../docs/3d.md#hdr-lighting).
The returned RGBA8 bytes already contain sRGB-encoded color.

Use `Skin::pose_ik` with [`TwoBoneIk`](../../docs/3d.md#two-bone-inverse-kinematics)
to steer a hand or foot after crossfading two glTF clips.

With `gpu3d`, use `Skin::from_cooked` to load a rigged character, `Skin::pose` to
sample and blend clips, and `Gpu3::skin_mesh` to update a resident mesh.
See [skeletal animation](../../docs/3d.md#skeletal-animation) for the example,
supported assets and coordinate conventions.

For [multi-object scenes](../../docs/3d.md#instanced-scenes), upload meshes
and materials once and reuse them in `GpuBatch` draws with `Gpu3::render_scene`.

For [metallic-roughness shading](../../docs/3d.md#metallic-roughness-and-shadows),
pass a `PbrMaterial` and `PbrView` to `Gpu3::render_pbr`. Use `import_pbr`
with `gltf` for embedded maps. `import_gltf` retains its diffuse-only behavior.

Use `IndexedMesh::lit` and `Gpu3::render_lit` with `gpu3d` for per-vertex
normals, UVs and textured diffuse lighting. `gltf` additionally exposes
`import_gltf` for [self-contained static models](../../docs/3d.md#import-a-lit-model).

Enable `gpu3d` for `Gpu3`, `GpuVertex` and `IndexedMesh`. The
[GPU example](../vonk-core/examples/gpu_mesh.rs) renders opaque faces
in a single indexed draw. Each call uploads the mesh and waits for
RGBA8 readback. A native graphics adapter is required. Keep `render3d`
alone for software rendering without graphics drivers.

Draw into a reusable RGB24 `Canvas`. The origin is at the top left, with
x increasing rightward and y increasing downward. `pixels()` returns the
frame in red, green, blue order.

## Draw the world and HUD

```rust
use vonk_render::{Canvas, Color, Rect};

let mut canvas = Canvas::new(2, 1).unwrap();
let object = Rect::new(10, 0, 1, 1);
canvas.fill_translated(object, -9, 0, Color::rgb(20, 40, 60));
canvas.fill(Rect::new(0, 0, 1, 1), Color::rgb(255, 255, 255));
assert_eq!(canvas.pixels(), &[255, 255, 255, 20, 40, 60]);
```

Only the world object receives the camera offset. For sprites, give
`Texture::new` straight-alpha RGBA8 pixels, group frame regions in an `Atlas`
and submit items to a `Scene`. Lower layers draw first. Items on one layer
keep submission order.

Run the [sprite example](examples/sprites.rs) from the workspace root:

```sh
cargo run --locked -p vonk-render --example sprites
```

Enable `render3d` for `Canvas3` and depth-tested triangles. The
[3D guide](../../docs/3d.md) covers projection, textures and overlays.

## Integration and checks

For `vonk_core::render`, enable `presentation` on `vonk-core`.

```sh
cargo test --locked -p vonk-render
cargo test --locked -p vonk-render --features render3d
```
