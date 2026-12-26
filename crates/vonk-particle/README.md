# vonk-particle

Sample a pixel effect at any age without advancing it through earlier frames.
`origin` is a pixel position and `velocity` is displacement per tick.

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
