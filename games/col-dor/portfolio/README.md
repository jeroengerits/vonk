# Col d’Or model library

[Studio overview](after.jpg) · [Before and after](compare.jpg) · [Gameplay comparison](game-compare-after.jpg)

## Gameplay detail and diagnostics

The [first gameplay pass](game.jpg) used one mesh for each prop. The
[matched captures](game-compare-after.jpg) use identical stage and distance
arguments in both columns. The right column uses six additional meshes
from `finish.py`: nearby trees carry foliage sprays, lavender has blades
and buds, limestone uses rounded surfaces and houses have tiles and louvres.
The exporter bakes directional light and material variation into vertex colors.
Fir sprays expand gradually from 48 to 39 metres. Spectators beyond 11 metres
use a lighter rig with the same arm poses. Both renderers use this selection.
See [software Provence](game-after/Software.png) and [GPU Provence](game-after/Provence.png).

Run `cargo build --locked --release -p col-dor` followed by
`target/col-art-env/bin/python games/col-dor/art/game_shots.py after`.
Keep `game-before` intact: running the script with `before` replaces the reference.
The [original](game-before/stats.txt) and [revised](game-after/stats.txt) logs
record one preview per process on Apple M4 Max. `COL_DOR_FRAME_STATS=1`
prints scene construction and total draw time in microseconds, including
compositing and excluding presentation. These cold draws include first-use
costs and vary with system load. They do not measure sustained frame rate.
The extra meshes increase embedded storage; see [verification](verification.json).

### Moving camera

Compare [Provence](motion/woodland/Provence-route.jpg), [Pines](motion/woodland/Pines-route.jpg)
and [Riviera](motion/woodland/Riviera-route.jpg). Each upper row shows the
baseline. The [detail crops](motion/woodland/switches.png) show three consecutive frames
per stage, before above final, in that order. The middle frames are 125, 124 and 126.

With the release build and Pillow environment above, run
`target/col-art-env/bin/python games/col-dor/art/motion.py review` using a fresh
folder name for each build. Existing stage logs resume the same run.
`--preview PREFIX STAGE METRES 300` advances a pedalling rider for 300 draws,
exporting frames at intervals and around the detail changes. Timing excludes
the first ten draws per stage, tick processing, presentation and file writes.
See the [baseline](motion/before/), [prior pass](motion/final/) and [woodland](motion/woodland/) logs.
On Apple M4 Max the woodland pass recorded p95 draw times of 12.99, 12.86
and 15.02 ms respectively. All 870 warm draws finished within 20 ms.

The original generators, Blender files and packed meshes are in
[`art-original`](../art-original/). Keep that folder unchanged. The two
working generators in [`art`](../art/) write game assets. The studio
process reads those files into a separate background session, builds
the presentation models and saves `peloton-studio.blend` and
`scenery-studio.blend`. Save hand edits under another name before rebuilding.

## Editing

- [Rider and supporter](../art/peloton-studio.blend): the render camera
  starts on the rider. The spectator is in a separate collection. The
  `part` and `paint` properties in the source identify the runtime joints
  and color channels. The two complete digit sets display 88 in the studio;
  the game selects the visible segments for each rider.
- [Environment](../art/scenery-studio.blend): the render camera starts on
  the village house. Named collections separate each prop. The road shot
  uses linked copies of the modular course pieces. The mountain backdrop
  sits below the prop layout to keep the foreground assets easy to edit.
- [Verge library](../art/verge.blend): use File → Append → Object to bring
  `Meadow` or `Fir tassels` into a scene. Both have Surface UVs and procedural
  leaf materials. This library has no presentation camera.
- The camera and softboxes are in the Studio collection. The shadow floor
  is hidden in the viewport. The render visibility switches isolate the
  selected subject. Use the shot names below to reproduce other views.
- The studio materials use procedural object coordinates for consistent
  scale. The `Surface` UV maps are available for painting per mesh.
  The game renderer uses baked colors, palette swaps, weather and fog;
  Blender modifiers, studio lighting and shader nodes stay in the studio.
  Foliage and road surfaces include intentional open sheets.

## Rebuild or resume

Run from the workspace root with Blender 5.0.1. On macOS substitute
`/Applications/Blender.app/Contents/MacOS/Blender` for `blender`.
Use the [game asset instructions](../README.md#rebuild-the-models)
first if the game generators changed.

```sh
blender -b --factory-startup --python-exit-code 1 -P games/col-dor/art/studio.py -- before peloton 1280 8
blender -b --factory-startup --python-exit-code 1 -P games/col-dor/art/studio.py -- before scenery 1280 8
blender -b --factory-startup --python-exit-code 1 -P games/col-dor/art/studio.py -- draft scenery 960 8 Grove Village
blender -b --factory-startup --python-exit-code 1 -P games/col-dor/art/studio.py -- after peloton 2560 24
blender -b --factory-startup --python-exit-code 1 -P games/col-dor/art/studio.py -- after scenery 2560 24
blender -b --factory-startup --python-exit-code 1 -P games/col-dor/art/verify_art.py -- peloton scenery verge
```

The arguments are pass, source, width, samples and optional shot names.
Each shot writes a PNG immediately. After an interruption append only
the missing shot names. Each `after` invocation replaces the corresponding
studio project. Draft renders can be discarded. The source and final
shots use matching cameras, lighting and aspect ratios. The comparison
sheet scales both to 960 × 600 per view.

| Source | Shots |
|---|---|
| Peloton | [Sprint](after/Sprint.png), [Chase](after/Chase.png), [Supporter](after/Supporter.png) |
| Peloton details | [Cheer](after/Cheer.png), [SupporterBack](after/SupporterBack.png) |
| Roadside details | [Rail](after/Rail.png), [FlagsBack](after/FlagsBack.png), [Banner](after/Banner.png), [FinishBack](after/FinishBack.png) |
| Landscape details | [VergeBack](after/VergeBack.png), [GroveBack](after/GroveBack.png), [Crossing](after/Crossing.png), [Ridgeline](after/Ridgeline.png) |
| Scenery | [Grove](after/Grove.png), [Village](after/Village.png), [Balcony](after/Balcony.png), [Verge](after/Verge.png), [Furniture](after/Furniture.png), [Finish](after/Finish.png), [Course](after/Course.png), [Summits](after/Summits.png) |

Build the comparison sheets with Python and Pillow in a local environment:

```sh
python3 -m venv target/col-art-env
target/col-art-env/bin/pip install pillow
target/col-art-env/bin/python games/col-dor/art/sheets.py before after compare
```

The per-pass JSON files record source geometry, modifier and UV counts.
[Verification](verification.json) records packed mesh sizes, triangle
and vertex counts, and checks performed on the reopened studio projects.
