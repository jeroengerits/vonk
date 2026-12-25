# vonk-config implementation plan

Target `crates/vonk-config`, `vonk_config`. A game owns its typed schema,
defaults, parsing and cross-field rules. The library owns source precedence,
deterministic ordering and validation before publication.

| ID | Depends on | Private module and acceptance |
|---|---|---|
| C01 | baseline | `settings`: start from typed defaults, apply a supplied layer then higher-priority overrides, validate the final candidate, leave prior values usable on error. |
| C02 | C01 | `environment`: support an injected source and an explicit process boundary, exact prefix stripping, reject empty, duplicate, malformed and unknown matching keys; ignore unrelated variables. |
| C03 | C02 | Check permutations, conflicting layers, non-Unicode data, redacted errors and real environment via isolated child process. No process-global mutation in tests. |
| C04 | C03 | Public import tests, example, operation benchmarks; freeze resolved settings for [replay](docs/foundations.md) so a new host cannot change gameplay. |

No file loader, global configuration or domain-specific settings in the library.
Run `cargo test --locked -p vonk-config`. Use the
[event execution contract](plan-event.md#1-opencode-execution-contract).

## API and verification

1. Register `src/settings.test.rs`. Exercise `resolve::<T>(supplied, overrides)`
   with borrowed `&[(&str, &str)]` layers. `Settings: Default` defines
   `apply(&mut self, key: &str, value: &str)` and `validate(&self)`, both
   returning `Result<(), SettingError>`. The schema uses `UnknownKey`,
   `InvalidValue` and `InvalidCombination`. `ConfigError` adds context without
   retaining supplied values. Reject invalid syntax and same-layer duplicates
   before applying keys in lexical order. Parse both layers, then validate once.
2. Register `src/environment.test.rs`. `from_env::<T>(supplied, prefix, pairs)`
   accepts an iterator of pairs whose members implement `AsRef<OsStr>`.
   `from_process::<T>(supplied, prefix)` reads the environment explicitly.
   Both return `Result<T, ConfigError>`, as does `resolve`. Preserve case and
   strip the exact prefix once. Use ASCII identifiers for prefixes and keys.
3. Check permutations, conflicting input, redaction and non-Unicode data.
   Exercise process overrides with a child-specific environment.
4. Verify root imports in `src/lib.test.rs`, document replay ownership in a
   runnable README and example, and compile operation benchmarks with Clippy.

Baseline: `cargo test --locked -p vonk-config` passed with zero tests on the
registered package scaffold. The crate and plan were untracked.

| IDs | State | Evidence |
|---|---|---|
| C01 | Green | On `005aee2`, `cargo test --locked -p vonk-config --test settings` failed five assertions against defaults alone. Tightening the sixth test to require an error also failed on its exact rerun. After implementing `settings.rs` all six passed. |
| C02 | Green | `cargo test --locked -p vonk-config --test environment` failed all seven cases when the supplied layer alone was used. The isolated child observed port 2 instead of 42. All seven passed after prefix filtering and resolution, including non-Unicode data and permutation checks. |
| C03 | Green | The exact diagnostics test failed when `Display` exposed debugging syntax. After adding redacted messages, all eight environment tests passed. Six permutations produce the same error. The process test clears only its child's environment. |
| C04 | Green | `cargo test --locked -p vonk-config --test lib` initially failed with E0277 on `SettingError: Error`. Both public API tests now pass. The owned rules retain health 30 after a new host resolves 90. The game stores these fields in its replay state. |

Final package gate on `005aee2`: `cargo test --locked -p vonk-config` passed
17 tests (6 settings, 8 environment, 2 root imports and 1 README doctest).
`cargo fmt -p vonk-config --check` and
`cargo clippy --locked -p vonk-config --all-targets -- -D warnings` passed.
Clippy checked `examples/session.rs` and the five Criterion operations.
The [workspace run](docs/foundations.md#measurements) measured all five.
See the [shared gate](docs/foundations.md) for core integration.

Package fingerprint `8cbc47bbbbe5` is the Git blob hash of the newline-separated
`git hash-object` output for `Cargo.toml`, `README.md`, `BENCHMARKS.md`, the
source/test pairs in `lib`, `settings`, `environment` order (source first),
`examples/session.rs` and `benches/vonk-config/main.rs`.
