# Vonk Showcase

Run from the workspace root with the [desktop prerequisites](../../README.md#build-from-source):

```sh
cargo run --locked -p vonk-showcase
```

Spire and Ring arrange 24 instances of the [editor’s lit cube geometry](../../crates/vonk-core/examples/editor/view.rs). The launch view defaults to Spire, seed 7, tick 0 and yaw 25°. The seed sets the initial twist and light angle. Playback starts paused.

| Key | Action |
|---|---|
| Left / Right | Orbit or turn in place by 10° |
| M / Up / Down | Switch orbit/free camera or move along the sight line |
| P | Play or pause at 60 ticks per second. Losing focus suspends playback. |
| Q / L | Toggle quality or, in orbit mode, switch between moving and fixed light |
| W | Sample weather and braking at the current tick, print state and play the mono cue |
| Space | Advance one tick |
| S | Cycle Spire, Ring, Material, Motion, Waterfront and Drive |
| R | Restore launch scene, seed, tick and yaw |
| Enter | Overwrite `showcase.ppm` with the current 800×500 RGB frame |
| Escape | Quit |

## Capture and fallback

```sh
cargo run --locked -p vonk-showcase -- --smoke
cargo run --locked -p vonk-showcase -- --scene spire --capture target/showcase.ppm
cargo run --locked -p vonk-showcase --no-default-features -- --scene ring --seed 73 --tick 92 --yaw 30 --capture target/ring.ppm
```

`--capture PATH` writes a binary PPM without opening a window. `--smoke` checks for visible variation and, with `desktop`, presents one frame and exits. Use integer yaw degrees and unsigned 64-bit ticks and seeds.

The terminal reports the view, desktop build support and active renderer. `accelerated` enables `gpu3d` without the glTF importer. A GPU initialization or draw error reports the failure and switches to software diffuse lighting. `--software` forces this path. Use `--no-default-features --features desktop` for a software-only window or `--no-default-features --features accelerated` for GPU capture without desktop support. Reproduce captures with the same renderer and adapter.

## Phase 1 labs

```sh
cargo run --locked -p vonk-showcase -- --tick 150 --labs target/coast.wav
cargo run --locked -p vonk-showcase -- --cook target/panel.vsur
cargo run --locked -p vonk-showcase -- --prop target/panel.vsur --tick 150 --profile --audio-smoke
```

`--labs` replays a 3,600-tick loop from the seed. Rain, wind, wetness, a shallow shoreline and a floating marker share one timeline. The braking example uses a sprung body with steering and a 120 Hz step. It reports stopping distances on the current surface and on dry and wet roads. These labs print state; outdoor rendering and driving follow in D and F.

The half-second 48 kHz WAV mixes two positional voices. Change yaw to move the listener across the impact. `--audio-smoke` checks that the desktop mono queue drains. Use the WAV if the device is unavailable.

`--cook` bakes panel scale and tangent-aligned UVs into VSUR alongside albedo, normal and metallic-roughness maps. The shader derives its tangent frame from UV gradients. `--prop` tries a catalog reload at GPU startup (1 MiB limit); rejected input retains the built-in panel. This path does not import arbitrary glTF tangent attributes or change skin formats.

`--quality high` requests GPU PBR. `low` uses software diffuse shading. The desktop header shows the active path and stays inside the logical frame as the window scales and letterboxes it. Captures omit the header. `--profile` prints CPU render/readback time and a GPU color-pass timestamp when available.

## Drive

```sh
cargo run --locked -p vonk-showcase -- --scene drive
cargo run --locked -p vonk-showcase -- --scene drive --tick 150 --capture target/drive.ppm
cargo run --locked -p vonk-showcase --no-default-features -- --scene drive --tick 150 --capture target/reduced.ppm
```

Press **P** to pull out of the showroom. Hold **Left/Right** to steer across the pier. **Down** engages the brake; **Up** resumes automatic acceleration. **R** restores the launch state, including any starting tick (0–3600). **Q** changes rendering while retaining the same 60 Hz handling. The straight road continues along the waterfront. Steering is constrained to its edges. The engine tone follows speed; rain and grip use the same storm cycle.

Drive and Waterfront use up to 48 pairs of wind-driven rain and splash emitters. Splashes start at the simulated waterline. Drive adds two wheel emitters on wet surfaces. Limits: 672 live squares, 8 pixels per side, opaque scene depth testing. The headlamps and their road markings use emissive geometry. Wet reflections use the environment probe. Software retains motion and weather state with diffuse blocks. HDR shots and software omit particles. Weather rendering has no GPU pass timings.

## Material, motion and waterfront

```sh
cargo run --locked -p vonk-showcase -- --scene material --tick 23 --coat
cargo run --locked -p vonk-showcase -- --scene motion --tick 110
cargo run --locked -p vonk-showcase -- --scene waterfront --tick 159
```

In **Material**, use Up for roughness (0.23 or 0.84) and Down for clear coat in orbit mode. W toggles directional shadows. P animates the light, L locks it, and R restores the launch settings. CLI switches include `--rough`, `--coat` and `--no-shadows`. Low quality shows diffuse geometry only.

**Motion** samples the suspension and steering replay at 60 Hz. The robot blends two clips while its hand follows the floor using two-bone IK. Software mode shows the vehicle alone. Rebuild the bundled VSKN from the [workspace robot](../../crates/vonk-render/examples/robot.gltf) with `cargo run --locked -p vonk-showcase --features cook --example cook_rig`.

**Waterfront** travels automatically during playback. Space at tick 159 crosses a 32-unit stream boundary. The block terrain uses sampled tile heights and seeded vegetation. A flat water surface follows the simulated shoreline. Weather changes the sky, foliage and mono rain. Pausing, switching scenes or resetting clears ambient playback.

### Showroom probe

```sh
cargo run --locked -p vonk-showcase -- --scene material --glass --tick 23
```

Use **M** to enter free camera, then **W** to cycle Off → Probe → Glass.
Return to orbit with **M** and toggle roughness with **Up**. `--probe` starts
with the opaque thin panel. `--glass` transmits the warm spherical source
through it. Both use the cooked material maps. The sky, ground and source
remain available beyond the camera frame. Only this analytic environment
appears through the panel; other meshes stay occluded. Low quality uses
opaque diffuse blocks.

## Camera shots

```sh
cargo run --locked -p vonk-showcase -- --scene material --glass --shot arc --exposure 0 --aa edge --focus 6 --tick 23
```

Press **P** to play. From orbit, press **M** then **L** to enter shot mode.
Each path loops every 480 ticks (eight seconds). **R** restores the launch
tick, framing and effects. The normal camera starts with shot mode off.

| Shot controls | CLI |
|---|---|
| L cycles arc, dolly and stationary camera | `--shot arc`, `dolly` or `still` |
| Left / Right adjust exposure by one stop | `--exposure -3` through `3` |
| W toggles spatial edge smoothing | `--aa edge` or `off` |
| Up / Down cycle focus distance in world units | `--focus 1` through `12`; `0` disables blur |
| M returns to orbit | Omit all shot flags |

Any shot flag enables HDR tone mapping on high quality. Shot mode disables
bloom and ambient occlusion. GPU pass timestamps are unavailable in this
mode. Software keeps camera movement and reports `LENS OFF`. Focus uses a
small depth-based blur; it can soften silhouettes. Edge smoothing has no
temporal history.

## Verification

The [main tests](src/main.test.rs) exercise software frame restoration, input validation and sRGB encoding. Run `bash scripts/verify.sh --package vonk-showcase`. For desktop checks, run `--smoke`, then launch interactively and test orbit, scene change, step, reset and capture.

The [lab tests](src/labs.test.rs) check repeatable shoreline and buoy state, braking and stereo balance. Seed 7 at tick 150 produced 11.41 m dry and 22.87 m wet stopping distances. Apple M4 Max presented the cooked panel scene and returned a color-pass timestamp. The mono device consumed 4,800 samples.

A temporary SDL driver resized the live window to 650×540 (1300×1080 drawable), switched Spire to Ring, changed GPU to CPU, stepped from tick 37 to 38, restored GPU rendering and reset to Spire at 37. The [stage tests](src/stage.test.rs) cover rewind, terrain eviction and IK. Run `cargo test --locked -p vonk-showcase -- --include-ignored` on a GPU host for material changes and pixel replay. Physical keyboard input and listening quality remain unverified.

On Apple M4 Max the Material arc at ticks 23–25 showed continuous movement
across the glass panel. The [shot test](src/main.test.rs) holds the light
fixed to isolate camera motion and checks exact pixels after reset. Longer
shots may still show shimmer.
