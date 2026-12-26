# Workspace

Each directory matches its Cargo package name: `crates/vonk-<name>`. Use `vonk_<name>` in Rust. Keep names singular, including `crates/vonk-collection`. The engine lives in `crates/vonk-core`.

Find the owner in the [package index](README.md#packages), then choose a [maintenance skill](#maintenance-skills) by behavior. Foundations and geometry supply shared primitives; simulation owns entities, events and replay; game rules and data own reusable mechanics and persistence. Presentation renders frames and mixes audio; application and platform handle the frame loop, input and desktop integration. Maintained games live in `games/<name>`.

- Before crossing packages, check the [workspace manifest](Cargo.toml), owner and consumer manifests, public exports and callers. Change the owner first, then update affected re-exports, consumers and tests together. Preserve public paths, feature defaults, save formats and replay compatibility. For intentional breaks, document the migration and test the transition.
- When adding, renaming or removing a package, keep workspace members and the index in the same group and order, once per package. Update affected workspace dependencies, consumers, lockfile, examples, documentation and CI selection. Check the [release package list](.github/ci/release-packages.txt) separately. Remove obsolete references and preserve historical changelogs.

Keep `vonk_math` free of runtime dependencies. `vonk_geometry` depends on `vonk_math`; `vonk_spatial` and `vonk_collision` depend on both. `vonk_collision` uses `vonk_spatial` as a development dependency. Preserve this direction in tests, examples and benchmarks. The independent `vonk-sandbox` binary depends only on `vonk-core` and has an empty `main`.

Prefer private implementation modules and explicit root exports. Preserve existing public modules and preludes, including `vonk_math::prelude`, `vonk_geometry::prelude` and `vonk_collection::prelude`. Import shapes, algorithms and query traits (including `Distance` on math types) from `vonk_geometry`, and grids and indexes from `vonk_spatial`. See the [import table](README.md#imports).

## Features and compatibility

Check [core features](crates/vonk-core/Cargo.toml) against [root exports](crates/vonk-core/src/lib.rs). Keep optional dependencies, `cfg` gates and target `required-features` aligned. Verify minimal consumers independently; another workspace member can enable a missing feature.

- `vonk-core` defaults to `standard`. For smaller builds, disable defaults and select the needed groups. `render3d` enables rendering and math; add `queries` for geometry, spatial and collision exports. `prefab` enables `hierarchy`, which enables `ecs`. `gpu` enables `desktop`; `debug-tools` enables `session` and `presentation`.
- `vonk-event` owns live delivery. `vonk-recording` owns streams, snapshots, replay and stores; `vonk-session` drives seeded runs and playback. Workspace dependency declarations disable defaults for `vonk-event` (`recording`) and `vonk-score` (`persistence`). Through core, use `session` for recording and `rules` plus `data` for persistent scores. Test `sqlite` explicitly when changing either recording backend.

## Changelogs

Every workspace crate and game must have `CHANGELOG.md` beside its manifest. In the same change, update `## Unreleased` for every affected package, including downstream packages whose public behavior changes. Group entries under applicable `### Added`, `### Changed`, `### Deprecated`, `### Removed`, `### Fixed` or `### Security` headings. Describe the effect on callers or players, label breaking changes and give migration steps.

Preserve historical entries and commit references. Never invent versions, release dates or completed functionality. On release, move the relevant entries under the confirmed version and date and retain `## Unreleased` at the top.

## Documentation

Update public API docs and examples when signatures, behavior or feature requirements change. Update the owner's README for usage, setup and compatibility; update the workspace index, import table and relevant guides for cross-package changes. Update affected [project skills](.opencode/skills/) and their references when ownership, workflows or verification steps change. Verify links, commands and example features against the current tree.

## Game creation

For original game design, prototypes, complete games, substantial expansions, polish or whole-game reviews, use [vonk-game-development](.opencode/skills/vonk-game-development/SKILL.md). Follow the requested stopping point. Design and review alone leave files unchanged. Route focused fixes directly to maintenance.

Keep `vonk create` drafts under `generated/` in their own workspaces. Register maintained games under `games/`. Reuse `vonk-core` with the features needed; keep game rules and tuning local. Separate input, seeded simulation, drawing and sound. Follow the [game checks](.opencode/skills/vonk-game-development/references/testing.md) for ordered input, outcomes, restart and applicable replay/save paths. Report launch command, controls and any unverified desktop behavior.

## Maintenance skills

Choose by behavior. Load the matching project skill before diagnosing, changing or reviewing behavior, including test assertions. Start with the observed failure and add another skill only when the task crosses that boundary.

| Task | Skill |
|---|---|
| 2D or 3D shape queries, spatial candidates, ray casts or raw contacts | `vonk-query-contracts` |
| Body integration, forces, impulses, bounces or contact resolution | `vonk-physics` |
| Parent links, world transforms, prefab spawning or scene stack callbacks | `vonk-world` |
| Numeric precision, transforms, iterator semantics or UTF-8 helpers | `vonk-foundations` |
| Frame timing, input delivery, focus, window events or menu selection | `vonk-frame-loop` |
| Entity lifetime, scheduling, event order, randomness, snapshots or replay reconciliation | `vonk-simulation` |
| Settings, assets, record formats, checksums, migrations, SQLite recovery or scores | `vonk-data` |
| Board placement, row removal, routing or guarded state transitions | `vonk-game-rules` |
| 2D pixels, tilemaps, atlases, layers, bitmap text, animation, particles or audio | `vonk-presentation` |
| 3D camera setup, projection, clipping, textured triangles or depth testing | `vonk-3d` |
| Consumer imports, minimal builds, desktop features, debugging tools or console restart | `vonk-integration` |
| Package boundaries, dependency direction, public API ownership or feature design | `vonk-architecture` |
| Release preparation, changelog coverage, versioning or compatibility checks | `vonk-release` |

Skip these skills for routine imports, formatting and prose fixes. If a skill is unavailable, read `.opencode/skills/<skill>/SKILL.md` directly. If missing, inspect the public API and tests and report any unverified assumptions.

For maintenance workflows, resolve paths from the owning package unless stated otherwise. Check its README when present, public docs and relevant tests. For fixes, reproduce the failure in the owning test target, then follow [Verification](#verification). For reviews, cite the contract and a distinguishing test or counterexample.

## Math conventions

- `crates/vonk-math/src/geometry.rs` owns isometries, bases and projections. Edit shared dimension macros in `vectors.rs`, `matrices.rs`, `transforms.rs` and `affines.rs`.
- Matrices store rows and act on column vectors. Matrix, rotation and affine products apply the right operand first. Matrices and raw quaternions default to zero; unit quaternions, transforms and affine maps default to `IDENTITY`.
- `Radians` preserves complete turns. Pass it to `Vector2::rotate_angle`, `Matrix2::from_angle` and `Matrix3`/`Matrix4` axis constructors `from_angle_x/y/z`. Keep raw `f32` rotation methods and `Vector2::rotate_sin_cos(angle.sin_cos())`. Quaternions use `[x, y, z, w]`; `UnitQuaternion` enforces unit length for right-handed rotations.
- `Transform2/3` apply local scale → rotation → translation. Compose or invert via `to_affine()` to retain shear. Use `Point2/3` for positions and `Vector2/3` for directions where supported; only points receive translation.
- Preserve `f64` intermediates in geometry, products and inversion. Never gate `try_inverse()` on the public `f32` determinant: it can overflow or underflow for an invertible matrix.

## Verification

- Keep new source modules flat where possible. For each top-level `src/<module>.rs` in crates and games, add `src/<module>.test.rs`, except the sandbox entry point. Preserve established nested modules such as `vonk-event`. Use inline modules within each pair for dimension-specific code and tests.
- Register each sibling test and each crate `tests/<name>.rs` integration suite directly as `[[test]]` in the owning manifest, named `<module>` or `<name>` respectively. Keep tests outside the library module tree. Check registration with `bash .github/check-test-targets.sh`.
- Keep shared checks in the family test file. Use exact arithmetic fixtures and the target's `TOLERANCE` for rounded results.
- Start with `cargo test --locked -p <package> --test <target>`; `--test lib` checks public exports where registered. Select a generated test by module and name: `cargo test --locked -p vonk-math --test matrices matrix2::default_returns_zero -- --exact`.
- Run `cargo test --locked -p <package>` including applicable doctests. For feature changes, also test `--no-default-features`, relevant `--features <list>` combinations and `--all-features`. Check gated tests and examples actually run with their required features. For cross-package work, verify affected consumers and run `cargo xtest` and `cargo xdoctest`.
- From the root, use `cargo fmt --all -- --check`, `cargo xcheck` and `cargo xlint` for formatting, all-target checks and linting. `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps` checks documentation and links. For CI parity use `bash .github/ci/quality.sh` (includes all-feature Clippy and docs). See [aliases](.cargo/config.toml) and [CI reproduction steps](.github/CI.md#reproduce-a-failure).

## Benchmarks

- Never run benchmarks unless the user explicitly asks to run them. This includes filtered runs, `--test`, `--list`, and commands that run benchmarks indirectly. Requests to add, edit, or optimize benchmarks do not authorize running them.
- Add `Type/operation` or `Type/operation/case` benchmarks for each public operation under `crates/<package>/benches/<package>/`. Register new benchmark modules in `main.rs`; vector batches run through `vectors.rs`. Keep setup and mutable resets outside timing.
- Compile with `cargo check --locked --workspace --benches`. When a run is explicitly requested, check the owner's benchmark target and `BENCHMARKS.md` where present for commands, filters and baseline comparisons.

## Completion checklist

- Check the diff against the requested scope. Preserve unrelated working tree changes.
- Confirm implementation, tests, examples and documentation agree. Compare affected packages with their changelogs and check every workspace member has `CHANGELOG.md` and `## Unreleased`.
- Report checks run, results, skipped checks and unresolved limitations. Never commit or push unless explicitly requested.
