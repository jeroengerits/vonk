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
| Q / L | Toggle quality or switch between moving and fixed light |
| W | Sample weather and braking at the current tick, print state and play the mono cue |
| Space | Advance one tick |
| S | Switch sculpture |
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

## Verification

The [main tests](src/main.test.rs) exercise software frame restoration, input validation and sRGB encoding. Run `bash scripts/verify.sh --package vonk-showcase`. For desktop checks, run `--smoke`, then launch interactively and test orbit, scene change, step, reset and capture.

The [lab tests](src/labs.test.rs) check repeatable shoreline and buoy state, braking and stereo balance. Seed 7 at tick 150 produced 11.41 m dry and 22.87 m wet stopping distances. Apple M4 Max presented the cooked panel scene and returned a color-pass timestamp. The mono device consumed 4,800 samples. Physical key presses, live resizing and listening quality remain unverified.
