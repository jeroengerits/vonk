# vonk-math benchmarks

Compile without measuring with `cargo check --locked -p vonk-math --benches`.
See [vonk-geometry](../vonk-geometry/BENCHMARKS.md) for shape queries, algorithms and
`Distance::distance_to`, and [vonk-spatial](../vonk-spatial/BENCHMARKS.md) for indexes.

Run these commands from the workspace root:

```sh
cargo bench -p vonk-math --bench vonk-math -- --list  # List available cases
cargo bench -p vonk-math --bench vonk-math -- --test  # Exercise each case once
cargo bench -p vonk-math --bench vonk-math            # Measure every case
```

See the [API and operation index](README.md#api-and-coverage) for the numerical
contracts and corresponding test targets. `--list` enumerates IDs; `--test`
exercises the fixtures once. Only a timed run supplies distributions and
medians. Keep the machine, toolchain, build profile and power settings
consistent and avoid competing builds when comparing small differences.

## Measure one operation

Each Criterion ID is `Type/operation` or `Type/operation/case`. Filters are
regular expressions. Anchor both ends with `^` and `$` to select one ID.
Append `--list` to a filtered command to check the selection before timing.

```sh
cargo bench -p vonk-math --bench vonk-math -- '^Matrix4/mul_matrix$'
cargo bench -p vonk-math --bench vonk-math -- '^Affine3/try_inverse/singular$'
cargo bench -p vonk-math --bench vonk-math -- '^Vector3/add_scaled_batch/4096$'
```

Use a wider filter for comparisons. Each match still produces a separate
estimate:

| Filter | Selection |
| --- | --- |
| `^Radians/` | All angle operations |
| `^Vector[234]/normalize(/.*)?$` | Normal, extreme and subnormal inputs in each dimension |
| `^Matrix[234]/try_inverse` | Invertible and singular matrices |
| `^Quaternion/try_normalize` | Nonzero and zero quaternions |
| `^UnitQuaternion/` | Rotation construction, conversion, inversion, composition and application |
| `^(Transform2\|Affine2)/transform_point2$` | Apply a 2D transform or its precomputed affine map |
| `^(Transform3\|Affine3)/transform_vector3$` | Apply either representation to a 3D direction |
| `^Vector3/add_scaled_(batch\|columns)/65539$` | Compare layouts at one slice length |

## What each case measures

The [benchmark target](benches/vonk-math/main.rs) covers public methods, including
constructors and conversions, plus `Default`, equality, arithmetic, assignment
and array conversion traits. Method IDs follow the Rust method name. For
overloaded operators, `mul_scalar` measures `value * scalar`, `mul_scalar_left`
measures `scalar * value`, and `mul_matrix` and `mul_vector` distinguish matrix
composition from application. `from_array_trait` and `into_array_trait` exercise
`From` separately from `from_array` and `to_array`.

Fixtures are prepared before timing. Each iteration passes the required
operands through `black_box` and returns the result to Criterion. Assignment
cases start from the same value each time. Construction, conversion and
application have separate IDs, so a `to_affine` call made by the benchmark
to prepare an `Affine3` is excluded from `Affine3/transform_point3`. Work
performed inside the public method itself is included. For very small
operations such as `new`, passing inputs and consuming outputs can dominate.

Criterion warms up for 20 ms per case and targets 100 ms to collect 30
samples. Use this quick run to spot changes, then confirm small differences
with a longer run on an idle machine. For a longer sample,
append `--warm-up-time 0.1 --measurement-time 0.3` after `--`:

```sh
cargo bench -p vonk-math --bench vonk-math -- --warm-up-time 0.1 --measurement-time 0.3
```

## Regression checks

Save a named baseline before editing, then compare the same cases after editing.
Use the same warm-up, measurement time and sample count for both runs:

```sh
cargo bench -p vonk-math --bench vonk-math -- --save-baseline reference
cargo bench -p vonk-math --bench vonk-math -- --baseline reference
```

Keep the machine, Rust version, profile and compiler flags fixed. Criterion
reports changes and confidence intervals. The median time in nanoseconds is
`median.point_estimate` in each `target/criterion/**/reference/estimates.json`.
Baselines live under `target` and are removed by `cargo clean`.

The workspace enables ThinLTO for release and benchmark builds. To isolate
its effect, override just the benchmark profile for the first run:

```sh
CARGO_PROFILE_BENCH_LTO=false cargo bench -p vonk-math --bench vonk-math -- --save-baseline pre-thin
cargo bench -p vonk-math --bench vonk-math -- --baseline pre-thin
```

For a longer check of a single operation, run both commands with the same filter:

```sh
cargo bench -p vonk-math --bench vonk-math -- '^Vector3/cross$' --measurement-time 3 --sample-size 100 --save-baseline cross
cargo bench -p vonk-math --bench vonk-math -- '^Vector3/cross$' --measurement-time 3 --sample-size 100 --baseline cross
```

## Mapping cases to the API

[main.rs](benches/vonk-math/main.rs) registers the vector, matrix, rotation,
transform, size and extended groups. The extended group also registers
the number, algebra and structured cases.

| Source | Groups and examples |
|---|---|
| [vectors.rs](benches/vonk-math/vectors.rs) and [batches.rs](benches/vonk-math/batches.rs) | Single vectors, inherent distance methods and slice operations grouped by input size. |
| [sizes.rs](benches/vonk-math/sizes.rs) | Size construction, conversions and arithmetic. |
| [matrices.rs](benches/vonk-math/matrices.rs), [rotations.rs](benches/vonk-math/rotations.rs) and [transforms.rs](benches/vonk-math/transforms.rs) | Square matrices, angles, quaternions, local transforms and affine maps. |
| [extended.rs](benches/vonk-math/extended.rs) | `Scalar`, `UnitVector2/3/4`, point arithmetic, component comparisons, typed point and normal transforms, rotations, bases and projections. `Rotation3` shares `UnitQuaternion`. |
| [extensions.rs](benches/vonk-math/extensions.rs) | Numbers, intervals, `DualQuaternion`, independent and uniform scales, coordinate conversions and triangle interpolation. `Homogeneous2/transform` and `Homogeneous3/transform` measure left multiplication by the corresponding square matrix. |
| [algebra.rs](benches/vonk-math/algebra.rs) | `VectorN`, `Matrix`, `ProductSum`, compact affine aliases and `SymmetricMatrix3`. Rectangular aliases use generic operations; the affine-specific conversions are under `Matrix2x3` and `Matrix3x4`. |
| [structured.rs](benches/vonk-math/structured.rs) | Turns, translations, shear, diagonal and rational arithmetic, and construction, factor access and solves for the dense decompositions. |

Generic cases use concrete, fixed shapes. The fixture in the linked source
determines the element type and dimensions. Interpret `try_new` and `solve`
separately: the latter reuses a prepared factorization. Failure cases have
distinct IDs. For example:

```sh
cargo bench -p vonk-math --bench vonk-math -- '^Projection3/project(/zero_w)?$'
cargo bench -p vonk-math --bench vonk-math -- '^LUDecomposition/(try_new(/singular)?|solve)$'
cargo bench -p vonk-math --bench vonk-math -- '^SingularValueDecomposition/with_max_sweeps(/exhausted)?$'
```

## Choosing an operation

- Use `project_onto_unit` and `reflect_unit` when a unit direction is already
  available. Normalizing inside a loop can cost more than using the general
  methods. A rounded unit vector can introduce small differences.
- For a shared 2D rotation, compute `let pair = angle.sin_cos()` once for
  a `Radians` or `f32` angle and use `point.rotate_sin_cos(pair)` in the loop.
- For repeated 3D rotations, compute `UnitQuaternion::to_matrix3()` once.
  For repeated applications of a `Transform2` or `Transform3`, compute
  `to_affine()` once. Use `transform_point2` or `transform_point3` for
  positions and `transform_vector2` or `transform_vector3` for directions.
- `add_scaled_batch` updates positions in place for one time step.
  `normalize_or_zero_batch` normalizes independent directions in place.

## Batch comparisons

The batch cases report time per **whole slice** and elements per second.
They measure one 60 Hz position update and direction normalization separately
for 4,096 and 65,539 elements. The second length exercises remainder handling.
The integration cases compare a slice of vectors with separate component
arrays. Both start with identical data and must match a scalar expression
before timing. Allocation, resetting inputs and converting layouts are
excluded. Include conversion costs separately if the application has to
change layouts every frame.

To investigate compiler vectorization, compare these builds:

```sh
RUSTFLAGS='-C no-vectorize-loops -C no-vectorize-slp' cargo bench -p vonk-math --bench vonk-math -- '/(add_scaled_batch|add_scaled_columns|normalize_or_zero_batch)/' --save-baseline no-vectorizers
cargo bench -p vonk-math --bench vonk-math -- '/(add_scaled_batch|add_scaled_columns|normalize_or_zero_batch)/' --baseline no-vectorizers
```

The flags affect the entire build. Inspect the optimized code for packed
arithmetic before attributing a timing difference to SIMD. The library uses
safe Rust and requires no specific CPU instruction set.

```sh
cargo rustc -p vonk-math --profile bench --bench vonk-math -- --emit=asm
```

Look under `target/release` for `math*.s`. With ThinLTO, inspect the
benchmark loops as well as `add_scaled_batch` and `cross` in the math crate:
the compiler can copy a function body into its caller.

## Reusing a transform

When many points share a transform, compare direct application with
conversion to an affine map followed by repeated applications. Measure
conversion separately to see how much work can be shared across points.

```sh
cargo bench --locked -p vonk-math --bench vonk-math -- '^(Transform[23]/to_affine|(Transform|Affine)[23]/transform_point[23])$'
```
