# Ricochet

Break 125 bricks across three stages with three lives. Each brick scores
100 points. Hit the ball near the edge of the paddle to send it sideways,
or near the center for a steep return. The striped bumper moves faster
with each stage and can deflect the ball in either direction.

## Optional features

```sh
cargo run --locked -p ricochet --features sprites,debug-tools,ecs
```

Enable any combination. `sprites` animates the ball and scrolls the background
with the simulation clock. `ecs` adds short-lived sparks at brick hits.
`debug-tools` adds the following controls:

| Key | Action |
| --- | --- |
| Up | Toggle FPS, ticks, update and draw times, and frame-time graph |
| L | Toggle collision bounds, contact and normal |
| S | Toggle candidate bricks |
| R | Pause or resume the simulation |
| Down | Advance one tick while paused |

Launch with Space, enable L and S, then pause just before the ball reaches the
bricks. Step with Down to inspect the hit. Pausing clears held movement and
discards steering until resume. Losing focus still activates the game's own pause.

## Standard game

Run from the workspace root:

```sh
cargo run --locked -p ricochet
```

On macOS, install SDL2 and pkg-config with `brew install sdl2 pkgconf`.
Other desktop builds use bundled SDL2 and need `CMake` and a C compiler.
See the [SDL licenses](../../crates/vonk-window/NOTICES.md).

| Control | Action |
|---|---|
| Left / Right or mouse | Move the paddle, including before launch |
| Space, Enter or left click | Launch, resume or reset a finished run |
| P or Escape | Pause or resume |
| M | Toggle sound |
| Q | Quit |

Catch the diamonds released by marked bricks. **W** widens the paddle
for ten seconds. **S** puts a shield below the paddle that saves one miss.
Both effects reset on a new serve. Losing window focus pauses play.

## Checks

The simulation runs at 120 fixed steps per second. It casts the ball's
square hitbox against the arena and uses relative motion for the bumper.
The tests include a pointer-controlled run through all three stages.

```sh
cargo test --locked -p ricochet
cargo run --locked -p ricochet --no-default-features -- --smoke
```

The smoke check launches the ball, advances to the first brick hit and
renders an RGB frame. With desktop enabled it also presents three frames
and exits. The desktop test uses dummy video and audio drivers.
