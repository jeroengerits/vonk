# vonk-particle

Sample a pixel effect at any age without advancing it through earlier frames.
`origin` is a pixel position and `velocity` is displacement per tick.

## Emitters

`WorldEmitter` uses the same absolute 60 Hz birth and expiry schedule as
`Emitter`. It stores a 3D center, velocity, spread and two world-space
side lengths. `WorldEmitter::frame` validates these and returns the live
range for the [depth-tested GPU pass](../vonk-render/README.md#world-space-particles).
The following example samples a screen-space emitter.

```rust
use vonk_particle::Emitter;
let mut sparks = Emitter { rate: 30, lifetime: 4, ..Emitter::default() };
assert_eq!(sparks.frame(3).unwrap().count, 2);
sparks.velocity = [2, -1];
assert_eq!(sparks.sample(3, 0).unwrap().position, [4, -2]);
```

At tick `t`, cumulative births equal `floor((t + 1) × rate / 60)`.
Lifetime excludes the expiry tick. Set `rate` to zero to hide the effect.
`sample` indexes live births oldest first. `seed` and `spread` vary velocity
per birth. RGBA and side length interpolate in integer steps toward the
expiry values. Editing any field resamples the entire effect at that tick.

`frame` returns `None` for zero lifetime, over 65,536 simultaneous births,
origin coordinates outside ±1,000,000, velocity magnitude plus spread above
128 per axis, or sizes over 1,024. See the [GPU example](../vonk-render/README.md#gpu-particle-emitters).

## Draw a spark for four ticks

```rust
use vonk_particle::Particle;

let spark = Particle { origin: [5, 9], velocity: [1, -2], lifetime: 4 };
assert_eq!(spark.position(2), Some([7, 5]));
assert_eq!(spark.position(4), None);
assert_eq!(spark.repeating(4, 0), Some([5, 9]));
```

For a burst, pass the age since spawn to `position` and skip expired sparks.
For rain, use `repeating` with a different phase offset for each drop so they
recycle at different times. A zero lifetime stays invisible.

Draw visible pixels on a [canvas](../vonk-render/README.md).

## Integration and checks

For `vonk_core::particle`, enable `presentation` on `vonk-core`.

```sh
cargo test --locked -p vonk-particle
```
