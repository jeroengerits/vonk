# Measuring vonk-math

The `vonk-math` Criterion target covers scalar arithmetic, angles, coordinate
conversions, 2D and 3D transforms, vector and matrix operations, rotations
and dense factorizations. Cases use `Type/operation` names, with a suffix
for an input size or branch. Choose a filter such as `Vector3/dot` for one
operation or `UnitQuaternion/` for the whole family.

Vector batches contain 256 values. The timed loop receives a fresh copy.
Solve cases reuse precomputed factors. Compare those with `try_new` cases
to separate factorization from solving. Criterion is a development dependency.

The [triangular inputs](tests/support/rows.rs) have ones above the diagonal
so transposition changes the result. The [transform inputs](tests/support/maps.rs)
translate along X and scale each axis differently. Normal conversion uses
the corresponding affine matrix, and projection starts at nonzero depth.
The projected point for `unproject` is prepared before timing.

Scalar easing uses a quarter step to distinguish the cubic and quintic
curves. Vector and quaternion spherical interpolation also use one quarter
of the arc, where normalized linear interpolation gives a different result.

The LU, QR and SVD accessor cases use [one matrix](tests/support/factors.rs)
factored before timing. Its rows cycle back into tridiagonal order under
LU pivoting. The permutation preserves singular values `3 + √3`, `3` and
`3 − √3`, while making the left and right bases distinguishable. The
16-sweep SVD case factors this matrix inside the callback. The default
SVD constructor uses a separate dense symmetric matrix with signed entries.

Compile without measuring:

```sh
cargo check --locked -p vonk-math --benches
```

For an explicitly requested measurement, run from the workspace root.
Use the same machine, power mode, Rust toolchain, build flags and target
directory for both revisions. First save the reference on the base revision
with the benchmark suite present:

```sh
cargo bench --locked -p vonk-math --bench vonk-math -- --save-baseline reference
```

After switching to the candidate revision, compare the same cases:

```sh
cargo bench --locked -p vonk-math --bench vonk-math -- --baseline reference
```

To isolate a family, supply the same filter before the baseline option
in both commands, for example `Vector2/refract`. Batch timings cover the
entire input; divide by 256 for time per vector. Record both revisions,
hardware, compiler, filter and confidence intervals. Repeat any apparent
regression on an idle machine before acting on it. Run the numerical tests
on both revisions to catch precision changes.
