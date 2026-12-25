# M05 · Generate reproducible sequences

**Outcome:** The same seed and action history yield the same sequence of clusters on every supported machine. A restored session can continue from a known position.

## Contract and ownership

`crates/vonk-random` owns a small, dependency-free simulation generator. Use SplitMix64 with defined wrapping arithmetic, an explicit `u64` state, unbiased bounded sampling and in-place Fisher–Yates shuffle. It is intended for simulation only. The game owns the available shapes and draw policy.

## Work and handoff

1. Pin known outputs for seed zero in sibling tests. Test zero bounds, unit bounds, large bounds, restoring state, empty slices, singleton slices and repeated values.
2. Implement `Random::new(seed)`, `state`, `next_u64`, `below` and `shuffle`. Specify whether zero bounds consume state. Use fixed-width calculations and reject the biased remainder when selecting an index.
3. M06 shuffles a mixed-size set of original clusters. M10 records the seed and rules version and reconstructs the draw position by replaying the input prefix. Keep presentation effects off the gameplay generator.

## Acceptance

Run `cargo test --locked -p vonk-random`. Check golden draws and shuffles, permutation preservation and equality of a restored suffix. A change to the sequence requires a new game rules version. This package can be implemented independently of the desktop and rendering work.
