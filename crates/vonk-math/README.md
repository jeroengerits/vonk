# vonk-math

Coordinates, interpolation, transformations and fixed-size linear algebra
in safe Rust with no runtime dependencies. Import `vonk_math::prelude::*` for
common scene types and `ApproxEq`. All public items are available at the root.
See [vonk-geometry](../vonk-geometry/README.md) for shapes and query traits,
[vonk-spatial](../vonk-spatial/README.md) for indexes and the
[import guide](../../README.md#imports) for a complete ray query.

## From two points to a direction

Subtract the start point from the target to get a displacement. Normalize it
to keep only the direction. If the points coincide, `try_normalize` returns
`None`, so the caller can skip the ray query.

```rust
use vonk_math::{Point2, Vector2};

let start = Point2::new(-2., 0.9);
let target = Point2::new(2., 0.9);
assert_eq!((target - start).try_normalize(), Some(Vector2::X));
assert_eq!((start - start).try_normalize(), None);
```

## Examples

From the workspace root:

```sh
cargo run --locked -p vonk-math --example coordinates
cargo run --locked -p vonk-math --example least_squares
cargo doc --locked -p vonk-math --no-deps --open
```

The [coordinates example](examples/coordinates.rs) interpolates a triangle
sample and checks its polar coordinates. The [least-squares example](examples/least_squares.rs)
fits a straight line and checks the design matrix rank.

## Running tests

Each `src/<name>.rs` has a sibling `src/<name>.test.rs` and a matching
`--test <name>` integration target in [`Cargo.toml`](Cargo.toml).
For example, [`vectors.test.rs`](src/vectors.test.rs) tests the `Vector2` operations
defined in [`vectors.rs`](src/vectors.rs). [`lib.test.rs`](src/lib.test.rs)
checks the crate's public exports and prelude. Each test target imports `vonk_math`
as a consumer would. Normal debug and release library builds skip the test files.

```sh
cargo test --locked -p vonk-math
cargo test --locked --release -p vonk-math
cargo test --locked -p vonk-math --test matrices matrix2::default_returns_zero -- --exact
cargo test --locked -p vonk-math --test scalar
cargo test --locked -p vonk-math --test lib
cargo test --locked -p vonk-math --doc
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked -p vonk-math --no-deps
```

### Numerical verification

The generated tests run with the normal suite. Each sweep has 10,000
cases in a fixed order. Rerun a failure by test target and function name:

```sh
cargo test --locked -p vonk-math --test decompositions dense_systems_recover_known_solutions_after_row_permutations -- --exact
```

The [matrix tests](src/matrices.test.rs) use exactly representable triangular
inverses. The [factorization tests](src/decompositions.test.rs) use known
solutions, analytic spectra, and adjacent floating-point values at rank
cutoffs. Keep failures as small regression fixtures before changing an
algorithm. For an ill-conditioned system, check the residual relative to
the input scale; small residuals alone cannot guarantee an accurate solution.

CI checks optimized builds on Linux, macOS and Windows when math is
selected. It requires at least 95% line coverage of the math sources,
excluding test files. See [benchmarks](BENCHMARKS.md) for performance checks.

## Conventions and numerical limits

Rows store matrix coefficients; vectors are columns. In `a * b * v`, `b`
acts first. Translation moves points only. Specialized vectors and matrices
default to zero. Rotations, rigid maps, scales,
similarities, transforms and affine maps default to identity.

`Scalar` is `f32`. `Matrix3` uses `Vector3` rows for homogeneous 2D transforms
and 3D linear maps. `Vector2::extend` also returns `Vector3`. Code using explicit
`VectorN<f32, 3>` rows can convert in either direction with `.into()`.
Use `Matrix4` for homogeneous 3D transforms. `UnitQuaternion` represents
right-handed rotations and `Projection3` supports perspective and orthographic
cameras. See the [3D guide](../../docs/3d.md) and [rotation tests](src/quaternions.test.rs).
Wide products and sums reduce intermediate overflow, but
do not give exact arithmetic. Cancellation can still lose small terms.
Final conversion can round to a subnormal, zero or infinity. Unrestricted
arithmetic follows IEEE floating point. Checked constructors reject invalid
inputs; a checked inverse requires representable coefficients. A rounded
`f32` determinant alone does not establish invertibility. Near-singular
systems may amplify input and rounding errors even when inversion succeeds.

Use `try_normalize` and `try_inverse` for recoverable failures. Their
unchecked counterparts `normalize` and `inverse` return all NaNs on failure.
`normalize_or_zero` is suitable when zero means no movement. For refraction,
`None` can mean invalid input or total internal reflection; validate the
directions and index ratio first if the caller needs to distinguish them.

The numerical tests allow rounding error. Transcendental functions and
long chains of transforms can produce different low bits across systems.
For replay that requires identical results, validate the target builds
against the same recorded inputs before relying on bitwise equality.

`==` compares stored values. `ApproxEq` compares components, including
angles in their stored units. The default absolute and relative tolerances
are both `1e-6`. `relative_eq` accepts a difference up to the larger of
the absolute tolerance and the relative tolerance times the larger magnitude.
Negative or nonfinite tolerances fail. NaN never matches, infinities match
only the same infinity, and the two zeros compare equal. `ulps_eq` counts
adjacent representations with a single zero, so the two smallest subnormals
of opposite sign are two steps apart. Compare orientations by their action on basis vectors.

## API and coverage

Links lead to implementation or public integration tests.

### Foundations

| Public contract | Checks |
|---|---|
| [`Scalar`, `PI`, `TAU`](src/scalar.rs), bounds, range mapping and interpolation | [Scalar](src/scalar.test.rs) |
| [`ApproxEq`](src/comparison.rs): `approx_eq`, `abs_diff_eq`, `relative_eq`, `ulps_eq` | [Scalar and compound comparisons](src/comparison.test.rs) |
| [`Unit<T>`](src/unit.rs): `UnitVector2` requires a finite nonzero vector, including subnormal directions. Read via `into_inner`. | [Units](src/unit.test.rs) |
| [`Point2`](src/points.rs): `transform_point` includes translation and `transform_vector` ignores it. Homogeneous matrices skip perspective division. | [Points](src/points.test.rs), compile-fail doctests |
| [`Size2<T>`](src/sizes.rs) defaults to `f32` and accepts integer dimensions. A zero, negative or NaN dimension makes a size empty. | [Sizes](src/sizes.test.rs) |
| [`Radians`](src/radians.rs), [`Degrees`](src/angles.rs) preserve turns. Pass `Radians` to `Vector2::rotate_angle`, `Matrix2::from_angle` and `Matrix3::from_angle`. `rotate` and `from_rotation` on these types still accept raw radians. | [Radians](src/radians.test.rs), [angles](src/angles.test.rs), [vectors](src/vectors.test.rs), [matrices](src/matrices.test.rs) |
| [`Rotation2`](src/rotations.rs) represents a finite counterclockwise rotation. | [Rotations](src/rotations.test.rs) |
| [`Transform2`](src/transforms.rs) applies local scale, rotation, then translation. `a.then(b)` applies `a` first and returns an affine map to preserve shear. `pre_*` acts on the input and `then_*` on the output. | [Transforms](src/transforms.test.rs) |
| [`Affine2`](src/affines.rs) composes and inverts general affine maps. `transform_normal` applies the inverse transpose and normalizes [`Normal2`](src/geometry.rs), returning `None` on failure. | [Affines](src/affines.test.rs), [vonk-geometry](src/geometry.test.rs) |
| [`Isometry2`](src/geometry.rs) rotates then translates. `*` applies to a point, direction or another isometry. | [Geometry](src/geometry.test.rs) |

### Numbers, transformations and coordinates

The [number tests](src/numbers.test.rs) cover invalid values and closed bounds.
[Coordinate tests](src/coordinates.test.rs) check round trips and exterior
triangle weights. `Barycentric::try_from_signed_areas` divides each signed
subarea by the signed total in `f64` before narrowing, preserving small
weights near an edge. Use a consistent orientation and area convention.
Zero or nonfinite totals, nonfinite inputs and overflowing weights fail. [Similarity tests](src/similarities.test.rs) cover signed
scales and planar frames.

| Family | Representation and operations |
|---|---|
| [`Complex`, `Interval`, `UnitInterval`](src/numbers.rs) | Complex arithmetic, conjugate, magnitude, principal argument and `try_div`. Closed finite intervals admit singletons; reversed bounds and empty intersections give `None`. Unit saturation clamps infinities and rejects NaN. |
| [`OrthonormalBasis2`](src/similarities.rs) | Proper planar frames with local and world coordinate conversions. |
| [`Scale2`, `Similarity2`](src/similarities.rs) | Independent or uniform signed scale. Negative factors flip axes, zero collapses them. `try_inverse` rejects zero, nonfinite or overflowing inverses. `to_affine` retains reflections. |
| [`Polar`](src/coordinates.rs) | Nonnegative radius and counterclockwise angle from +X. The origin has angle zero. |
| [`Homogeneous2`, `Barycentric`](src/coordinates.rs) | Points start with `w=1`, directions with `w=0`. `try_point` divides by finite nonzero `w`. Planar triangle weights are signed in vertex order. Collinear vertices give `None`; weights outside `[0,1]` extrapolate. |

### Linear algebra and structured values

- [`VectorN<T,N>` and `Matrix<T,R,C>`](src/algebra.rs) store fixed arrays.
  Indexing uses ordinary array bounds. `From` converts matching specialized
  types. Products require matching inner dimensions; empty sums are zero.
  `ProductSum` widens `f32` accumulation to `f64`. Integer operations have
  their native overflow behavior. See [algebra tests](src/algebra.test.rs).
- `Matrix2x3` stores rows of `[linear | translation]`.
  `TryFrom` requires the exact affine last row; `NonAffine` reports failure.
  `Matrix3x2` is its transpose. `SymmetricMatrix3`
  stores six independent entries. `DiagonalMatrix<N>` stores only the diagonal.
- [`Turns`](src/angles.rs) represents signed revolutions. [`Translation2`,
  `Shear2`](src/structured.rs) compose with `*`.
  Shears have a unit diagonal and an upper-triangular coefficient.
- [`Fraction`](src/structured.rs) stores reduced `i64` terms, positive
  denominator and zero as `0/1`. `checked_add`, `checked_sub`, `checked_mul`
  and `checked_div` reduce `i128` intermediates, returning `None` for division
  by zero or terms outside the stored range. See [structured tests](src/structured.test.rs).

### Dense factorizations

[Factorizations](src/decompositions.rs) take finite, nonempty `Matrix<f64,R,C>`
inputs. Use small dimensions: arrays and full orthogonal factors occupy
stack space. `DecompositionError` distinguishes invalid shape, nonfinite
values, asymmetry, numerical rank deficiency and nonconvergence.

| Type | Shapes and results | Numerical policy |
|---|---|---|
| `LUDecomposition` | Square; `P A = L U`. Row `i` of `P A` is original row `permutation()[i]`. `solve` applies the permutation. | Partial pivoting; reject pivots of magnitude ≤ `N ε max(abs(A))`. |
| `QRDecomposition` | `R ≥ C`; `A = Q R` with full orthogonal `Q`. `solve_least_squares` minimizes the residual norm. | Givens rotations; reject diagonal magnitudes ≤ `rows ε max(abs(A))`. |
| `EigenDecomposition` | Exactly symmetric real square input; `A = V D Vᵀ`, descending values, eigenvectors in columns. | Scaled cyclic Jacobi sweeps. Repeated eigenvalues allow different orthonormal bases. |
| `SingularValueDecomposition` | Rectangular, including wide and deficient; `A ≈ U Σ Vᵀ`, descending nonnegative values. | Scaled one-sided Jacobi. Values ≤ `8 max(R,C) ε σ_max` are treated as zero. |

Here `ε = f64::EPSILON`. The Jacobi algorithms allow 64 sweeps by default.
`with_max_sweeps` sets a finite budget. Even zero sweeps can succeed for
already diagonal or orthogonal inputs. Verify reconstruction and residuals;
column signs are nonunique. See [decomposition tests](src/decompositions.test.rs).

### Operation index

| Operations | Where to use them |
|---|---|
| `clamp`, `saturate`, `remap`, `wrap`, `sign` | [Scalar functions](src/scalar.rs). Reversed clamp bounds and empty wrap ranges give NaN. Wrap excludes the upper endpoint. Sign preserves signed zero. |
| `lerp`, `inverse_lerp`, `smoothstep`, `smootherstep` | Linear interpolation extrapolates. Inverse mapping supports descending finite bounds; equal bounds give NaN. The eased functions saturate the fraction. |
| `nlerp`, `slerp` | Vectors first normalize both directions. A zero blend fails and antipodal vectors have no unique spherical arc. Factors may extrapolate. |
| `dot`, `perp_dot`, `normalize`, `try_normalize`, `distance`, `angle_between` | [Vectors](src/vectors.rs). `Vector2::perp_dot` gives signed area. Checked direction operations reject zero and nonfinite vectors. |
| `project_onto`, `reject`, `reflect`, `refract` | Vector projection is `project_onto`, with `project_onto_unit` for known unit axes. Invalid general axes yield NaNs. Refraction takes the incident/transmitted index ratio and a facing normal; total internal reflection gives `None`. |
| `determinant`, `transpose`, `try_inverse`, `trace`, `adjugate` | [Square matrices](src/matrices.rs). Cofactor expansion defines the adjugate even for singular matrices. Generic rectangular matrices support transpose. |
| `rotate_towards`, `rotation_between` | [Rotations](src/rotations.rs). Negative or nonfinite steps fail. |
| `normalize_angle`, `shortest_angle_delta`, `lerp_angle` | Radians, degrees and turns use a signed half-open range. Half-turn ties go negative. Angular interpolation extrapolates on the shortest arc and wraps the result. |
| `is_finite`, `is_nan`, `is_near_zero`, `recip`, `rsqrt` | Native scalar finiteness, NaN and reciprocal methods; free near-zero and reciprocal square root functions. Also available componentwise on specialized vectors. |
| `min`, `max`, `abs`, `floor`, `ceil`, `round`, `fract` | Native scalar methods and specialized vector components. `fract` preserves the sign of a nonzero fractional part. |
| `orthogonal`, `orthonormalize`, `gram_schmidt` | Specialized vectors. Two passes remove projections onto earlier axes. Normalized residuals of length ≤ `1e-6` indicate numerical dependence. |
