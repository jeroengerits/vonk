# Col d’Or rendering checks

## Same-build comparison

![Painted software reference on the left and High on the right, with identical rider state and HUD](matched-renderers.png)

Both columns use the same release executable, seed, camera, inputs, 17 race
ticks and HUD. Render with `COL_DOR_QUALITY=software` and `high` using
`--preview FILE STAGE METRES` at 1/650, 2/1050 and 3/650. The stage panel
(x 32–217, y 25–76) matched byte for byte on all three courses. The software
renderer is the painted reference. The original executable appears below.

## Windowed race on Apple M4 Max

Run `VONK_FRAME_STATS=1 COL_DOR_FRAME_STATS=1 COL_DOR_REQUIRE_GPU=1 COL_DOR_QUALITY=high target/release/col-dor --profile 2 1050`
for each preset, one at a time. Each run opened a window for 240 iterations
in rain. Work includes polling, simulation, audio, drawing, readback, HUD and
the window presentation call. Intervals include pacing sleep. Compute each
completion interval as `delta + work - previous_work` in nanoseconds.
FPS is 239 divided by elapsed seconds between first and last completions.
These are application presentations; physical display scanout was not measured.

| Preset | FPS | Work p95 ms | Present p95 ms | Interval p95 / max ms | GPU median ms |
|---|---:|---:|---:|---:|---:|
| Low | 60.08 | 6.92 | 0.50 | 17.90 / 18.76 | 0.67 |
| Medium | 60.10 | 7.22 | 0.50 | 18.17 / 19.24 | 1.52 |
| High | 60.07 | 7.88 | 0.50 | 17.82 / 18.65 | 2.03 |
| Ultra | 60.14 | 9.04 | 0.47 | 18.94 / 19.43 | 2.42 |

Before separating presentation from the 50 Hz race clock, High averaged
48.08 FPS over 150 iterations. All 960 isolated work measurements fit
16.67 ms. A separate run during other workspace activity averaged 59.77–59.94
FPS with 10 over-budget iterations and a worst interval of 42.26 ms. The
average therefore does not guarantee every frame meets a refresh deadline.
GPU medians use valid timestamps only, including the initial draw.

## Geometry memory and overdraw

The High preset was measured at the same three starting frames with a fresh
renderer for each. A temporary diagnostic pipeline accumulated one per
depth-passing fragment using additive HDR blending, retaining the normal
vertex shader and `Less` depth writes. Counts were read before HUD composition.
They measure scene color writes, excluding rejected fragments, shadow and
full-screen passes. Buffer sizes are the sum of the actual GPU vertex and
index buffer capacities, excluding textures, staging and driver allocations.

| Stage | Geometry MiB before → after | Depth-passing writes before → after | Covered pixels, both |
|---|---:|---:|---:|
| Provence | 6 → 5.125 | 1,068,710 → 724,017 | 528,541 |
| Col des Pins | 8 → 6.125 | 1,381,251 → 902,999 | 556,154 |
| Riviera | 8 → 6.5 | 1,288,910 → 836,532 | 540,837 |

Riders now precede the course and backdrop in the opaque draw. Buffer growth
rounds to 64 KiB with 25% headroom relative to the old capacity. The
diagnostic blend and buffer probes were removed after measurement.

## GPU replay investigation

![Provence at 1050 m: derivative normals on the left and triangle normals on the right](triangle-normals.png)

Of 40 original High captures at 1/1050, one varied in 35 RGB channels by
up to five levels around the cypress at x 407–423, y 173–207. On the rainy
course, 50 depth-only and 50 paint-only captures were individually exact.
Bypassing post-processing still produced seven distinct images in 50 tries.
Replacing the fragment derivatives with constant normals stabilized 60
captures but lost surface detail.

The scene now computes a flat normal from the three displaced vertices.
It projects the horizontal and vertical pixel steps onto that plane to
sample height gradients. This retains bumps and highlights without taking
derivatives across neighboring fragments. Both passes share the existing
packed buffers. The scene vertex shader reads three positions per corner;
this increases vertex work, with no extra mesh upload or render pass.

At 1050 m on each stage, 120 fresh release processes per stage produced
one distinct PPM per stage on the M4 Max (360/360 matching). The native
regression now requires exact pixels on all three stages, plus the original
jersey threshold. This tests repeatability on one adapter and driver.

## Historical comparison

![Original on the left and High on the right, from top to bottom: Provence, Col des Pins in rain and Riviera](shader-comparison.png)

The original release binary and the High preset rendered frame zero at
1024×576, at 650, 1050 and 650 metres respectively. The course, distance and
camera match. A concurrent change to the effort controls changed the lower HUD.
Compare the world above the controls. The preset test compares identical HUD
regions within the same build.

## Release preview, Apple M4 Max

The dry timing runs used 650 metres for **all** stages, 100 successive frames
each. The rain runs started at 1050 metres and advanced 300 frames per preset.
All values are milliseconds. Each row excludes the first draw. GPU medians
exclude unavailable timestamps; the last column counts valid GPU samples.

| Scene | Original draw p50 / p95 | New draw p50 / p95 | CPU scene p50 | GPU p50 | GPU samples |
|---|---:|---:|---:|---:|---:|
| Provence High | 11.73 / 13.02 | 5.82 / 7.18 | 1.30 | 1.72 | 98/99 |
| Col des Pins High | 12.12 / 12.99 | 5.92 / 6.44 | 1.45 | 1.65 | 69/99 |
| Riviera High | 13.00 / 14.63 | 6.24 / 7.35 | 1.57 | 1.73 | 55/99 |
| Rain Low | — | 6.38 / 6.72 | 1.71 | 0.66 | 294/299 |
| Rain Medium | — | 5.99 / 6.52 | 1.60 | 1.50 | 197/299 |
| Rain High | — | 7.39 / 7.89 | 1.61 | 2.04 | 271/299 |
| Rain Ultra | — | 7.53 / 8.00 | 1.62 | 2.42 | 296/299 |

The slowest of 1,493 warm draws took 9.02 ms. First draws reached 17.92 ms.
This measures drawing including readback. It excludes simulation, image export
and window presentation. Low uses projected rider meshes, which cost more CPU
time than Medium in this sample. Compare runs on the same machine and account
for background activity and changes to the game between builds.

## Shader checks

With the [live shader directory](../README.md#race-rendering) set to a temporary
copy, disabling one effect at a time changed these RGB channel counts at frame
zero on High:

- Provence: panorama 395,752; fog 685,770; shafts 335,702; shadow map 542,227;
  contact shadows 27,766; SSAO 193,745; normal detail 208,976; anisotropy 5,661;
  coat 11,511; emission 2,890; bloom 36,205; focus 256,699; motion 656,299;
  AA 94,722; procedural noise 895,812.
- Col des Pins in rain: reflection tracing 116,764; first rain layer 11,752.
- Riviera: wave displacement 16,161; mirrored eye 62; refraction 152.
  The sea occupies a small area at this camera angle.

Invalid WGSL produced a validation error and zero changed channels. The
Provence jersey at 1050 m recovered from 51 to 1,751 qualifying yellow pixels
after adjusting fabric and helmet lighting. The regression threshold remains 500.
