# Noise: reproducible world generation

Follow the [parallel contract](README.md) in `crates/vonk-noise`.

1. Implement seeded 2D Perlin and simplex noise with stable coordinate hashing and support for negative coordinates.
2. Combine octaves for normalized fractal sampling with explicit frequency and amplitude controls. Bound work and reject nonfinite or unrepresentable inputs.
3. Test fixed reference values, repeatability across sample orders, seed variation, continuity at cell boundaries and one-octave equivalence.
