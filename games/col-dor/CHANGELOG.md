# Changelog

## Unreleased

## 0.2.0 - 2026-12-30

### Fixed

- Triangle normals and material height gradients now use the triangle's
  geometry, eliminating the observed pixel drift in repeated GPU captures.

### Added

- Documented the race objective in the binary's crate documentation.

- `--profile-tour` rides all three courses automatically and records each
  finish for timing analysis. It never writes scores.

- Four GPU presets shade the peloton and courses with HDR lighting,
  moving shadows, wet roads, coastal water and atmospheric effects.
  The HUD stays sharp across presets. Shader edits can be previewed live.

- Original race audio with a start horn, roadside crowds and cowbells,
  helicopter passes, weather, rider effort and speed-dependent bike sounds.

- Ten matched Blender detail and reverse views, double-sided finish signage,
  finer fir branches, smoother canopy shading and more terrain samples.
  The verge library now includes procedural foliage materials and UV validation.

- Moving preview captures, meadow grass, fir sprays and rolling banks.
  Reduced geometry for rider shadows, the bunch, distant trees, rails and crowds.

- Close-range Blender foliage, flowers, limestone and village details,
  smoother alpine shading, simplified distant crowds and optional frame
  diagnostics via `COL_DOR_FRAME_STATS`.

- Three-stage cycling tour with a seeded peloton, cumulative standings,
  drafting, climbs, sprints, braking, weather and personal records.
- Procedural 3D courses, animated cyclists, two chase cameras, GPU and
  software rendering, sound effects and headless frame export.
- Blender models for riders, road bikes and spectators, with numbered
  bibs, rotating wheels, articulated pedaling and a closer chase camera.
- Blender scenery for the mountain skyline, trees, lavender, rocks, village
  houses, roads, flags, barriers, bollards and finish gantry. Spectators
  vary their cheering poses along the course.

### Changed

- The game supplies `vs_full` from the shared shader crate. Remove that
  function from older custom `post.wgsl` files before live reload.
  Update custom `vs_scene` functions to fetch triangles from group 1 as
  shown in [scene.wgsl](shaders/scene.wgsl).

- The desktop view interpolates riders at a target of 60 Hz while the race
  stays at 50 Hz. Draw nearby riders before the course and distant scenery
  to reduce overdraw. `--profile` runs a bounded windowed race.

- Replaced manual pedaling and steering with click-to-follow tactics,
  automatic passing, an effort slider and a sprint toggle. The HUD shows
  the selected rider, draft savings and energy. Lower effort speeds recovery.

- Refined the bicycle frame, drivetrain, brakes, rider accessories, spectator
  hands and clothing, village façades and mountain silhouettes. Shared more
  scenery vertices by quantizing baked lighting.
- Added editable studio variants, procedural surface materials, UVs,
  repeatable lighting and matched comparison renders for the model library.
