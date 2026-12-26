# Starbounder

Fly through three asteroid fields. Reach the cyan jump gate on the right
of each sector before you lose your three hull points or run out of fuel.

```sh
cargo run --locked -p starbounder
```

On macOS, install SDL2 and pkg-config with `brew install sdl2 pkgconf`.
Other desktop builds use bundled SDL2 and require `CMake` and a C compiler.
See the [SDL licenses](../../crates/vonk-window/NOTICES.md).

## Optional features

```sh
cargo run --locked -p starbounder --features sprites,debug-tools,ecs
```

- `sprites` adds animated fuel cells and a star layer that shifts as you fly.
- `ecs` adds short-lived exhaust particles when thrusting or braking.
- `debug-tools` enables **L** for ship, asteroid, pickup and gate radii.
  Middle-click to toggle timings. Before launch or in flight, right-click
  to freeze or resume. Left-click while frozen to advance one tick with
  the flight controls released.

## Controls

| Key | Action |
|---|---|
| Left / Right | Turn, including before launch |
| Space / Enter | Launch, resume or reset a finished run |
| Up | Thrust in the direction the nose points |
| Down | Brake against your current motion |
| P / Escape | Pause or resume |
| R / S | Retry this route / start the next seed |
| M / Q | Toggle sound / quit |

The dotted line shows your launch direction, then your direction of travel.
Turning alone preserves momentum. Use short burns, coast for free, and brake
before tight turns. Gold crosses restore fuel. The border rebounds your ship.
Hitting an asteroid costs one hull point and sends you back to the launch
pad. Collected cells stay spent. Each successful jump refills part of the tank.
An empty tank leaves up to six seconds to coast to a cell or gate.

The starting route is 42. Share a route by passing its number:

```sh
cargo run --locked -p starbounder -- --seed 81
```

## Checks

```sh
cargo test --locked -p starbounder
cargo run --locked -p starbounder --no-default-features -- --smoke
```

The smoke check steers, launches, burns fuel and coasts through the first
gate. With desktop enabled, it also presents three frames before exiting.
