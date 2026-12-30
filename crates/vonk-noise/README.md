# vonk-noise

Sample reproducible 2D Perlin or simplex noise without runtime dependencies.
Use absolute world coordinates to generate adjacent chunks in any order.
The sampler hashes signed lattice corners with the seed and keeps no mutable
state. Failed calls leave subsequent samples unchanged.

```rust
use vonk_noise::{Fractal, Noise2};

let terrain = Noise2::Simplex(42);
let detail = Fractal {
    octaves: 5,
    frequency: 1.0 / 64.0,
    lacunarity: 2.0,
    persistence: 0.5,
};
let height = terrain.fractal(-12.0, 8.0, detail).expect("valid world position");
assert!((-1.0..=1.0).contains(&height));
assert_eq!(Noise2::Perlin(42).sample(-2.0, 3.0), Some(0.0));
```

`sample` takes lattice units. Perlin is zero at integer grid points, so use
fractional steps for a tile map. `fractal` takes world units and scales both
axes by the frequency in lattice units per world unit. In the example, each
successive octave doubles the frequency and halves the amplitude. The first
amplitude is one. The result is the sum divided by total amplitude, with
unitless values in `[-1, 1]`.

Both operations return `None` for nonfinite positions or lattice cells whose
lower or upper corners fall outside signed 32-bit coordinates. Simplex checks
this after skewing the grid. Fractals accept 1 through 32 octaves and finite,
positive frequency, lacunarity and persistence. Every octave must have a
finite positive frequency and amplitude, a valid scaled position and finite
running sums. Scaling a nonzero coordinate down to zero also fails.
A failed octave invalidates the entire sample.

Sample in world coordinates across chunk boundaries. For adjacent chunks,
compute a shared edge from the same integer grid position before applying
frequency scaling.

## Integration and checks

For `vonk_core::noise`, enable `noise` on `vonk-core`.

```sh
cargo test --locked -p vonk-noise
```
