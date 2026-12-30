# Workspace

Follow [AGENTS.md](../AGENTS.md) and check the [package index](../README.md#packages). When adding, renaming or removing a package, keep members and index entries in the same group and order, once per package. Update dependencies, consumers, lockfile, examples, documentation, CI selection and skills. Check the [release list](../.github/ci/release-packages.txt) separately. Remove obsolete references and preserve historical changelogs.

Prefer private implementation modules with explicit root exports. Preserve public modules including `vonk_math::prelude`, `vonk_geometry::prelude` and `vonk_collection::prelude`. Import shapes, algorithms and query traits (including `Distance` on math types) from `vonk_geometry`, grids and indexes from `vonk_spatial`. See [imports](../README.md#imports).

## Features and compatibility

Compare [core features](../crates/vonk-core/Cargo.toml) with [root exports](../crates/vonk-core/src/lib.rs). Align optional dependencies, `cfg` gates and `required-features`.

- Core defaults to `standard`. Disable defaults to test smaller builds. `render3d` enables rendering and math. `collision` and `spatial` enable `geometry`. `prefab` enables `hierarchy`, which enables `ecs`. `gpu` enables `desktop`; `debug-tools` enables `session` and `presentation`.
- `vonk-event` owns live delivery and trace comparisons; `vonk-recording` owns streams, snapshots, replay and stores; `vonk-session` drives seeded runs and playback. Use core `session` for recording, `audio` for mixing and `rules` plus `data` for persistent scores.

## Documentation

Use Added, Changed, Deprecated, Removed, Fixed or Security under Unreleased. Describe caller or player impact, preserve commit references, and move entries to a confirmed version and date only on release. Keep Unreleased at the top. Update setup and compatibility in the owner's README.

## Verification

- Register `src/<module>.test.rs` as `<module>` and `tests/<name>.rs` as `<name>`. Keep dimension-specific checks inline within family files. Run `bash .github/check-test-targets.sh`.
- Start with `cargo test --locked -p <package> --test <target>` (e.g. `--test matrices matrix2::default_returns_zero -- --exact` for `vonk-math`), then `cargo test --locked -p <package>`. Check public exports with `--test lib` where registered.
- For feature changes run no defaults, each applicable feature combination and all features independently. Confirm gated tests and examples actually run. Test minimal consumers separately to avoid feature unification. For cross-package work run affected consumers, `cargo xtest` and `cargo xdoctest`.
- Run `cargo fmt --all -- --check`, `cargo xcheck`, `cargo xlint` and `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo xdocs`. For CI parity run `bash .github/ci/quality.sh`. See [aliases](../.cargo/config.toml) and [CI reproduction](../.github/CI.md#reproduce-a-failure).
- Check each member has `CHANGELOG.md` and `## Unreleased`. Compare affected packages with their entries.

## Feature verification

Find the relevant [workflow](features.md) and [regression names](engine-evidence.md).
Check isolated CPU paths before combined targets. For example:

```sh
bash scripts/verify.sh --package vonk-core --features procedural --test procedural
bash scripts/verify.sh --package vonk-core --features streaming --test streaming
bash scripts/verify.sh --package vonk-core --features replication --test replication
```

On a graphics host, include the adapter-dependent tests explicitly:

```sh
cargo test --locked -p vonk-core --no-default-features --features streaming,procedural,gpu3d --test streaming --test vegetation -- --include-ignored
cargo test --locked -p vonk-core --no-default-features --features editor --test editor -- --include-ignored
cargo test --locked -p vonk-render --no-default-features --features gpu3d --test gpu --test hlod --test cooked_skin -- --include-ignored
cargo test --locked -p vonk-render --no-default-features --features gltf --test model --test skin -- --include-ignored
```

The [editor checks](editor.md#verification) cover authored scenes. Compare
[packaged scene output](../crates/vonk-core/README.md#packaged-scene) with the
source render when changing import, cooking or loading.

## Benchmarks

Apply the [execution restriction](../AGENTS.md#benchmarks). Add `Type/operation` or `Type/operation/case` for every public operation in `crates/<package>/benches/<package>/`. Register modules in `main.rs`; vector batches use `vectors.rs`. Keep setup and mutable resets outside timing. For explicitly authorized runs consult the owner's target and `BENCHMARKS.md` where present.
