# Col d'Or

Ride a five-kilometre French road tour against twelve computer riders.
The three fictional courses compress a stage race into one sitting.
Lowest combined time wins. A stage win helps, but every second counts.

## Ride

Install the [desktop prerequisites](../../README.md#build-from-source).
From the workspace root:

```sh
cargo run --locked --release -p col-dor
```

| Control | Action |
|---|---|
| Click or Enter | Begin the rolling start, advance from results or start a new tour |
| Click a rider ahead | Follow their wheel. Click again or click the follow bar to ride solo. |
| Click or drag Effort | Set your pace from 0 to 400 W, or cap your power while following |
| Click Sprint | Leave the wheel and attack at 810 W. Click Stop or adjust effort to end the sprint. |
| W | Switch between the close and wide chase cameras |
| P / Escape | Pause or resume. Focus loss pauses the race. |
| M | Toggle race audio |
| R | Restart the entire tour |
| Q | Quit |

You ride in yellow and start each stage at 75% effort (300 W). Choose a
wheel during the countdown or on the road. Your rider steers and brakes
automatically. Raise effort to close a gap. Once sheltered, your rider
eases off to match the pace ahead. If you pass your target or they finish,
you return to your chosen pace. Traffic can delay a pass.

The orange tick marks the energy threshold. At 78% effort or higher,
holding full requested power drains energy. Ease off to recover faster,
or set effort to zero to coast. Save a sprint for the finish.

| Stage | Distance | Tactics |
|---|---:|---|
| Provence | 1.6 km | Use the pack to save effort on rolling roads. |
| Col des Pins | 2.0 km | Watch the gradient and save energy for the steepest slopes. |
| Riviera | 1.4 km | Carry speed downhill and time the last sprint. |

Each stage starts with a full reserve. After exhaustion, sprinting unlocks
again at 20%. Coasting recovers faster than pedaling. The results show the
stage placing, leading five riders overall and your cumulative time.
The fastest completed tour is stored at `~/.col-dor/best`. Set
`COL_DOR_HOME` to choose another directory. Progress between stages stays
in memory.

## Vonk implementation

- [Race](src/race.rs): a seeded pack running at 50 Hz. The longitudinal
  model uses a 78 kg rider and bike, power, drivetrain loss, rolling
  resistance, gravity and quadratic air drag. Close alignment reduces
  drag by up to 38%. Passing uses simplified lane clearance. The game
  estimates cadence and uses automatic gearing.
- [World](src/world.rs): procedural roads, terrain and houses. Vonk vectors,
  seeded randomness, Perlin noise and weather drive the scene.
- [Peloton](src/peloton.rs): riders, road bikes and spectators use
  [Blender models](art/peloton.blend). Wheel rotation follows distance;
  cadence drives the legs and cranks. Spectators vary in height and pose.
- [Scenery](art/scenery.blend): the road mesh follows each stage's curves
  and grade. Firs, oaks, cypresses, lavender, limestone and shuttered houses
  line the route. A curved mountain mesh forms the distant skyline.
- [View](src/view.rs): Vonk perspective projection, indexed GPU triangles,
  a depth-tested `Canvas3` fallback, bitmap text and a course profile.
- [Race audio](src/sound.rs): the start horn gives way to tyres, chain,
  freewheel, wind and breathing. Drafting quiets the wind. Rain, gravel,
  nearby riders and a helicopter pass change the mix along the route.
  Listen for applause, whistles and cowbells near the barriers.
  [24-second audio preview](portfolio/race.wav) · 48 kHz mono synthesis.
- [Host](src/main.rs): Vonk fixed steps, desktop events, mixer effects,
  storage and lowest-time records. No external asset downloads are needed.

## Rebuild the models

The game embeds all five `.mesh` files. Blender is only needed to regenerate
them. Edit [build.py](art/build.py) or [scenery.py](art/scenery.py) and run the corresponding command from the workspace root
with Blender 5.0.1 on your path:

```sh
blender --background --factory-startup --python-exit-code 1 --python games/col-dor/art/build.py
blender --background --factory-startup --python-exit-code 1 --python games/col-dor/art/scenery.py
```

The first command overwrites `art/peloton.blend`, `art/peloton.mesh`, `art/group.mesh`, `art/supporter.mesh` and `art/crowd.mesh`.
The second overwrites `art/scenery.blend`, `art/scenery.mesh` and the
`art/verge.blend` object library (append Meadow and Fir tassels).
Save manual Blender edits separately. The generator exports its own scene
with joint coordinates, palette indices and baked vertex lighting.

## Race rendering

```sh
COL_DOR_QUALITY=ultra cargo run --locked --release -p col-dor
COL_DOR_SHADERS=games/col-dor/shaders COL_DOR_REQUIRE_GPU=1 target/release/col-dor
COL_DOR_FRAME_STATS=1 target/release/col-dor --preview target/storm 2 1050 300
VONK_FRAME_STATS=1 COL_DOR_REQUIRE_GPU=1 target/release/col-dor --profile 2 1050
cargo test --locked --release -p col-dor --test view -- --include-ignored --nocapture
```

`--profile STAGE METRES` opens the desktop race for 240 iterations with
input, simulation, audio and presentation enabled and score saves disabled.
The desktop view interpolates rider positions and pedal angles between
50 Hz simulation ticks at a target of 60 presentations per second.
See the [runtime timing fields](../../crates/vonk-runtime/README.md).

`--profile-tour` rides all three courses at the starting effort with the
normal clock, countdown, audio and results. It ignores control and focus
changes. Q or closing the window interrupts the run and returns an error.
Use a release build, run presets in sequence and keep the window open:

```sh
for q in low medium high ultra; do
  VONK_FRAME_STATS=1 COL_DOR_FRAME_STATS=1 COL_DOR_REQUIRE_GPU=1 \
    COL_DOR_QUALITY="$q" target/release/col-dor --profile-tour \
    2>"target/tour-$q.log" || break
  LC_ALL=C awk -f games/col-dor/portfolio/tour-stats.awk "target/tour-$q.log"
done
```

The scene shader fetches triangle corners from the existing geometry buffers.
It computes one face normal per triangle and samples material height along
the projected pixel axes. This avoids dependence on neighboring fragment
invocations for shading small silhouettes. The shadow pass remains indexed.

`COL_DOR_QUALITY` selects a compiled variant at startup:

| Value | Rendering |
|---|---|
| `low` | Projected rider shadows, HDR scene and display transform; skips the shadow map draw and lens effects. |
| `medium` | One shadow sample, SSAO, water displacement, refraction, AA, bloom and lens blur. |
| `high` (default) | Four shadow samples, contact shadows, screen reflections, light shafts and layered rain. |
| `ultra` | Nine shadow samples and longer sampling loops for reflections, occlusion and bloom. |
| `software` | CPU projection, painted triangles, sky and rain. |

GPU initialization failures select software unless `COL_DOR_REQUIRE_GPU` is
set. `COL_DOR_EXPOSURE` accepts 0.1–4 (default 0.78). To edit live, point
`COL_DOR_SHADERS` at a directory containing all five [WGSL files](shaders).
The game adds `vs_full` from `vonk_core::render::shader::FULLSCREEN` on
every load. Remove any local `vs_full` definition from older shader copies.
The game checks every 500 ms and keeps the last working pipelines on failure.

The [game adapter](src/view/film.rs) uploads a generated linear HDR panorama
when the stage changes. `common` shares camera, noise and environment lookups;
`air` models sky scattering and distance fog. `material` generates metallic,
roughness, height and normal detail in world space. `scene` shades painted
meshes with GGX, anisotropy, clear coat, Fresnel and emissive accents.
`post` uses the HDR alpha channel to restrict reflection and distortion to wet
surfaces. The sea uses a mirrored eye at the −29 m plane. Reflections outside
the screen use the panorama. Refraction, volumetric shafts, rain particles,
focus and speed blur are single-frame approximations. Exposure, tone mapping
and grading precede the bitmap HUD.

`FilmRenderer` reuses targets and upload buffers. Each frame needs one indexed
scene draw, one full-screen draw and, above Low, one indexed shadow draw.
`COL_DOR_FRAME_STATS` reports CPU scene preparation, submission through
readback, GPU timestamps when valid, and total draw time. These intervals
overlap. Preview timings exclude window presentation and file export.
Compare frame zero at stage 1/650 m, stage 2/1050 m and stage 3/650 m.
See the [matched captures and timing results](portfolio/shaders.md).

## Studio models and renders

Open [the rider and supporter](art/peloton-studio.blend) or
[the environment](art/scenery-studio.blend) for the editable studio assets.
See the [comparison sheet](portfolio/compare.jpg), [matched gameplay captures](portfolio/game-compare-after.jpg)
and [rebuild instructions](portfolio/README.md). The studio projects contain
procedural materials, UV maps, editable modifiers and a lighting rig.
The game uses the compact meshes with baked color and shading.

## Verification

```sh
cargo test --locked -p col-dor
cargo test --locked -p col-dor --no-default-features
cargo run --locked --release -p col-dor -- --smoke
cargo run --locked --release -p col-dor -- --preview target/provence.ppm
cargo run --locked --release -p col-dor -- --preview target/climb.ppm 2 1030
```

The smoke check starts a race without touching records. Preview takes a
file, optional stage number and optional distance in metres. It places
the starting formation there for a visual check. To force the software
renderer in a window, add `--no-default-features --features desktop` before
the argument separator. Use release builds for interactive play.
