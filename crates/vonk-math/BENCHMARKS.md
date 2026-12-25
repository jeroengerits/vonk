# Measuring vonk-math

The `vonk-math` Criterion target measures scalar vector operations, batches
of 256 vectors, planar transforms, matrix products and inverses, and small
dense factorizations. Solve cases reuse precomputed factors. Batch inputs
reset outside the timed section. Criterion is a development dependency.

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
