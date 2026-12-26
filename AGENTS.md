# Workspace

Each directory matches its Cargo package name: `crates/vonk-<name>`. Use `vonk_<name>` in Rust. Keep names singular, including `crates/vonk-collection`. The engine lives in `crates/vonk-core`.

Find the owner in the [package index](README.md#packages), then choose a [maintenance skill](#maintenance-skills) by behavior. When adding a package, place it once in the same group and order in `Cargo.toml` and the index. Games live in `games/<name>`. Check the owning manifest for dependencies and feature gates before crossing groups.

Keep `vonk_math` free of runtime dependencies. `vonk_geometry` depends on `vonk_math`; `vonk_spatial` and `vonk_collision` depend on both. `vonk_collision` uses `vonk_spatial` as a development dependency. Preserve this direction in tests, examples and benchmarks. The independent `vonk-sandbox` binary depends only on `vonk-core` and has an empty `main`.

Use private implementation modules and explicit root exports. Preserve `vonk_math::prelude`, `vonk_geometry::prelude` and `vonk_collection::prelude`. Import shapes, algorithms and query traits (including `Distance` on math types) from `vonk_geometry`, and grids and indexes from `vonk_spatial`. See the [import table](README.md#imports).

## Changelogs

Give each new package, including games, a `CHANGELOG.md` beside its manifest.
For each user-visible change, update `## Unreleased` in every affected package
in the same change. Describe the effect on callers or players and include
migration steps for breaking changes. On release, move the entries under the
confirmed version and date and keep an empty `## Unreleased` at the top.

## Game creation

For original game design, prototypes, complete games, substantial expansions, polish or whole-game reviews, use [vonk-game-development](.opencode/skills/vonk-game-development/SKILL.md). Follow the requested stopping point. Design and review alone leave files unchanged. Use the [workflow guide](docs/game-development/README.md) to distinguish maintained games from isolated console drafts. Route focused fixes directly to maintenance.

## Maintenance skills

Choose by behavior. Load the matching project skill before diagnosing, changing or reviewing behavior, including test assertions. Start with the observed failure and add another skill only when the task crosses that boundary.

| Task | Skill |
|---|---|
| Shape queries, spatial candidates or collision results | `vonk-query-contracts` |
| Numeric precision, transforms, iterator semantics or UTF-8 helpers | `vonk-foundations` |
| Frame timing, input delivery, focus, window events or menu selection | `vonk-frame-loop` |
| Entity lifetime, scheduling, event order, randomness or replay divergence | `vonk-simulation` |
| Settings, named assets, record formats, checksums, saves or scores | `vonk-data` |
| Board placement, row removal, routing or guarded state transitions | `vonk-game-rules` |
| Pixels, bitmap text, animation, particles or mixed audio samples | `vonk-presentation` |
| Engine exports, feature wiring, debugging tools, game creation or restart | `vonk-integration` |

Skip these skills for routine imports, formatting and prose fixes. If a skill is unavailable, read `.opencode/skills/<skill>/SKILL.md` directly. If missing, inspect the public API and tests and report any unverified assumptions.

For each workflow, use paths relative to `crates/vonk-<name>/` unless stated otherwise. Check the owning crate's README when present, public docs and sibling tests. For fixes, reproduce the failure in the owning test target, then follow Verification below. For reviews, cite the contract and a distinguishing test or counterexample.

## Math conventions

- `crates/vonk-math/src/geometry.rs` owns isometries, bases and projections. Edit shared dimension macros in `vectors.rs`, `matrices.rs`, `transforms.rs` and `affines.rs`.
- Matrices store rows and act on column vectors. Matrix, rotation and affine products apply the right operand first. Matrices and raw quaternions default to zero; unit quaternions, transforms and affine maps default to `IDENTITY`.
- `Radians` preserves complete turns. Pass it to `Vector2::rotate_angle`, `Matrix2::from_angle` and `Matrix3`/`Matrix4` axis constructors `from_angle_x/y/z`. Keep raw `f32` rotation methods and `Vector2::rotate_sin_cos(angle.sin_cos())`. Quaternions use `[x, y, z, w]`; `UnitQuaternion` enforces unit length for right-handed rotations.
- `Transform2/3` apply local scale → rotation → translation. Compose or invert via `to_affine()` to retain shear. Use `Point2/3` for positions and `Vector2/3` for directions where supported; only points receive translation.
- Preserve `f64` intermediates in geometry, products and inversion. Never gate `try_inverse()` on the public `f32` determinant: it can overflow or underflow for an invertible matrix.

## Verification

- Keep each library's `src/` flat. Test each `src/<module>.rs` in its sibling `src/<module>.test.rs`. Use inline modules within each pair for dimension-specific code and tests.
- Register each test file directly as a `[[test]]` target named `<module>` in its owner's `Cargo.toml`. Keep tests outside the library module tree. Use `cargo test --locked -p <package> --test <module>`; `--test lib` checks public exports.
- Keep shared checks in the family test file. Use exact arithmetic fixtures and the target's `TOLERANCE` for rounded results.
- Run `cargo test --locked -p <package>` including doctests, or `cargo xtest` and `cargo xdoctest` for the workspace. Check registration with `bash .github/check-test-targets.sh`. Select a generated test by module and name: `cargo test --locked -p vonk-math --test matrices matrix2::default_returns_zero -- --exact`.
- `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps` checks documentation and links.

## Benchmarks

- Never run benchmarks unless the user explicitly asks to run them. This includes filtered runs, `--test`, `--list`, and commands that run benchmarks indirectly. Requests to add, edit, or optimize benchmarks do not authorize running them.
- Add `Type/operation` or `Type/operation/case` benchmarks for each public operation under `crates/<package>/benches/<package>/`. Register new benchmark modules in `main.rs`; vector batches run through `vectors.rs`. Keep setup and mutable resets outside timing.
- Compile with `cargo check --locked --workspace --benches`. When a run is explicitly requested, see the owner's `BENCHMARKS.md` for commands, filters and baseline comparisons.
