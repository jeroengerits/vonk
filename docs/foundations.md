# Foundation integration and checkpoints

## Running and restoring a game

`cargo run --locked -p vonk-core --example replay` runs a self-contained
[game](../crates/vonk-core/examples/replay/session.rs). The engine re-exports
the four libraries and `vonk-event`. Time, ID and config each have no runtime
dependencies. Serialization and the default event build share a single
dependency, [vonk-checksum](../crates/vonk-checksum/README.md).
Math, geometry, spatial, collision, collection and string participate through
development dependencies. Spatial keys remain `u64`; the game maps an
`Id<Body>` to its numeric key at the index boundary. Sandbox stays empty.

The game owns two version-one records. Each has a 1,024-byte payload limit
and uses the [frame layout](../crates/vonk-serialization/README.md).

* `HITS`: stream ID (`u64`), length-prefixed canonical event header, count
  (`u8`) and that many length-prefixed `TickBatch` values. Header settings
  freeze the 10 ns step and starting health. Phase zero admits one damage
  byte (schema 1, version 1) or an empty tick.
* `LIFE`: stream ID (`u64`), exclusive revision (`u8`), last tick (`u64`),
  event prefix CRC-32C (`u32`), health, deaths and alarms (`u8` each), trace
  count and deadline (`u64` each). A single target exists at generation one;
  zero health implies it was released. Games with dynamic allocation must
  persist generator and pool snapshots, including free-list order.

The [compatibility tests](../crates/vonk-core/src/lib.test.rs) pin both
records, put `LIFE` inside an event snapshot and compare a saved replay's
suffix with `HITS`. The outer event archive has its own format. Checksums
detect damage; they do not establish trust. The example verifies the bounded
prefix against the gameplay fields, creates a fresh bus and runs only the
remaining ticks. Rebuilding emits no external effects. At revision 1 the
target has 18 HP. The lethal branch ends at zero with one death and an
alarm on the empty tick 123. A corrected hit of five leaves 13 HP.

## Shared gate

Follow [the event plan](../plan-event.md#checkpoint-and-resume). Each crate
owns its sibling tests, README doctest, example and Criterion target. Run the
smallest failing test first, then affected callers. Shared changes belong here
once. Resume at the first unfinished row after comparing fingerprints.

1. Audit history, source, plans, build graph, CI and current edits. Register
   [time](../plan-time.md), [IDs](../plan-id.md), [configuration](../plan-config.md)
   and [serialization](../plan-serialization.md) together. No runtime edges
   between them. Preserve the existing math, geometry and sandbox boundaries.
2. Develop the four sets of sibling targets independently. Check invalid
   inputs, model properties, examples, public docs and benchmark coverage.
3. Compose in `vonk-core` at the game boundary. Exercise event steps 120–123,
   snapshot after 120, full and suffix replay, stale handles, scheduled work,
   prefix and version rejection, and the corrected 13 HP branch. Check in
   canonical fixture bytes and compare state and trace. Keep the event store
   backlog and its backend-specific file tests in the event plan.
4. Verify registration, CI selection, formatting, Clippy, builds, workspace
   tests and doctests, strict docs, examples and measured benchmarks. Recheck
   affected targets after fixes. Record options and limitations.

## Ledger

| Batch | State | Evidence and scope | Next |
|---|---|---|---|
| Audit | green | dev `005aee24cc51303b0e3fdd911d003105d1245724`, rustc 1.101.0. Pre-existing modified registration, manifest and lock, untracked event crate, plan and ledger. `cargo test --locked -p vonk-event --quiet`: 10 passed; core 0. Combined four-package command failed on unknown `vonk-config`. | Register four members |
| Registration | done | Manifest `131cd8fd`, lock `6240df70`, core manifest `ed5c45da`. Cargo metadata: 13 packages. Math now selects core and sandbox transitively; updated `.github/ci/self-test.sh` passed. `cargo update --dry-run` found 0 compatible updates. | Independent T/I/C/S |
| S01–04 | red | `cargo test --locked -p vonk-serialization --tests`: four E0432 failures for the codec, framing, migration and root tests. | Implement contracts |
| S01–04 | green | `codec` 3311b41f, `frame` 0e09aae1, `migration` c14bb639, `lib` e58a2d32. Package tests 8 passed; added a second golden fixture and removed two unused imports; affected lib and migration tests 4 passed. All-target Clippy and `cargo run --locked -p vonk-serialization --example upgrade` passed. | Combined gate |
| T01–05, I01–04, C01–04 | green | Independent implementation checkpoints in the three plans. Time 31 tests, IDs 16, config 17 including isolated process. All-target Clippy passed per crate. | Combined gate |
| Core | initial | Test `aa9af313`: after refreshing the lock offline for concurrent event changes, two E0432 and E0425 on missing engine imports, recording and rules. First five integration tests passed. Workspace example build reported output collisions, resolved by naming the individual examples `deadline` and `identity`. | Verify event stream framing |
| Event compatibility | green | E0599 on missing header and batches. Eight package tests including doctest passed after integration; example printed `Restored 0 HP`. Independent CRC fixture matched the store. A valid checksum with altered health failed the regression at payload byte 21. After validating both capture and restore against the prefix, six affected tests and strict core Clippy passed. | Verify saved replay and workspace |
| Saved replay | green | `v1_fixture` passed with named replay 7, revision 4, S1 prefix `8fb2fb52` and the three remaining batches. Offline frame processing previously stopped at the frame budget. E0599 on the new fallible contract; `offline_playback` and `empty_replay` passed after draining backlog and bounding tick count. | Workspace checks |
| Performance | measured | Ten Criterion targets and the event harness exited successfully. `.github/ci/self-test.sh` passed synthetic tolerances, missing data and a new time regression. | Compare on the same host when a baseline exists |
| Portable files | green | The replay loader rejected a predicate that accepted only the stream header. `v1_fixture` passed after checking both the original and the checkpoint branch. It drops the source store, loads both archives, compares the frozen endpoint and suffix, then restores the game. | Complete |
| Diagnostics | green | Added checks for version numbers, distinct failures, typed causes, input redaction and snapshot invariants. Five affected root tests passed. | Complete |
| Backend parity | green | The CI runner passed no backend to `save_load`, which exited with `select memory or sqlite`. The runner now exercises memory and adds SQLite in all-features mode. Both reproduced the 18 HP checkpoint, death, timer and 13 HP correction. The consumer test passed in each mode after the save commands were documented. | Complete |
| Shared checksum | green | The split-vector test failed with E0432 before extraction. Checksum tests and doctest passed, followed by 7 serialization, 59 event and 10 core checks. The canonical two-event batch gives `ec767404`. `HITS`, `LIFE`, S1 and the portable archives retain their v1 bytes. | Complete |
| Source audit | green | `Vector3::cross_f64` failed with E0599 before consolidation. The 3 cross-product checks, 63 geometry checks and 54 collision checks passed. The compiler covered every Rust source file in the all-feature build. See [source evidence](#source-evidence). | Complete |
| CI and measurements | green | The new synthetic checksum regression initially escaped comparison. After registering the suite, the comparison self-test passed. Split the two `Ray2/at` reports and measured both paths. Forwarded `LLVM_PROFILE_FILE` through the isolated config test; the next coverage run left no new profile files under `crates/`. | Complete |
| Workspace | green | All four plans implemented. 850 tests and 216 doctests passed, 0 failed or ignored. Line coverage 98.26%. See [verification](#verification). | Recheck affected targets on later edits |

## Workspace audit

The starting revision had an empty engine library. The working tree already
contained event work. The audit used Cargo metadata, source and test searches,
Git history, the five plans, registration checks and the CI scripts. Graph
coverage had unresolved Rust calls and excluded CI files, so source and
executable checks supplied the evidence for those paths.

| Scope | Decision and verification |
|---|---|
| Math, geometry, spatial, collision | Keep math dependency-free, geometry above math and both query crates above geometry and math. Collision uses spatial only in development. The core example checks overlapping typed bodies through the existing numeric spatial API. |
| Collection, string | Keep their independent APIs. The example uses collection counting and named string formatting. |
| Config, ID, time | No normal dependencies. Each package owns its validation and tests. Rustdoc checks prevent cross-kind identity assignment. IDs are unique within a generator's stream; applications discard external handles when changing worlds. |
| Checksum, serialization, event | `vonk-checksum` is a `no_std` leaf. Serialization re-exports `crc32c`; event imports it privately. Each format determines the bytes covered. No dependency connects the two format crates to each other. SQLite remains optional. |
| Core, sandbox | Core exposes the five simulation namespaces. The six other libraries are development dependencies. Sandbox retains one direct dependency and an empty entry point. |

The old core exemption in test registration, stale reverse-dependency fixtures
and colliding example names were removed. The workspace dependency graph is
acyclic. Cargo-machete found no unused dependencies. The two `syn` majors
come from `serde_derive` and `zerocopy-derive`. Target-specific Windows
dependency ranges also differ. The lock refresh added `windows-link` and
`windows-sys` 0.101.0; the freshness check found no further compatible
updates. See the [CI guide](../.github/CI.md) for the license review.

### Source evidence

The graph reported 249 Rust files with unresolved calls at generation
`uf4f0329187cfab98g8`. Its other gaps were a partially parsed SQLite
schema, four ignored coverage profiles and a disabled workflow. The audit
read the full [schema](../crates/vonk-event/src/store/sqlite/schema.sql)
and checked its `include_str!` in `schema.rs`, all five tables and the
seed row against the SQLite tests. The disabled benchmark workflow under
`.github/ci` is a template outside the active workflows directory.
The four profiles are generated data. The scan included the untracked crates.

Both compiler checks used `cargo check --locked --workspace --all-targets`
with `RUSTFLAGS='-Fdead-code -Funreachable-code -Dunused-imports -Dunused-must-use'`.
Run once with `--all-features` and once with `--no-default-features`, in
separate clean `CARGO_TARGET_DIR` directories. Normalize each local
`crates/…rs` input in the resulting `.d` files and compare the union with
the filesystem, including examples, tests and benchmarks.

For example, after the all-feature check with
`CARGO_TARGET_DIR=target/checked-sources`, this comparison should print
no paths. It assumes the workspace's space-free relative source paths.

```bash
comm -23 \
  <(find crates -type f -name '*.rs' | sort -u) \
  <(rg --no-ignore --no-filename -o 'crates/[^ :]+\.rs\b' -g '*.d' target/checked-sources |
    sed -E -e ':again' -e 's@/[^/]+/\.\./@/@' -e 't again' | sort -u)
```

| Crate | Rust files | All features | Minimal |
|---|---:|---:|---:|
| checksum | 3 | 3 | 3 |
| collection | 24 | 24 | 24 |
| collision | 27 | 27 | 27 |
| config | 8 | 8 | 8 |
| core | 4 | 4 | 4 |
| event | 66 | 66 | 59 |
| geometry | 31 | 31 | 31 |
| id | 10 | 10 | 10 |
| math | 55 | 55 | 55 |
| sandbox | 1 | 1 | 1 |
| serialization | 10 | 10 | 10 |
| spatial | 28 | 28 | 28 |
| string | 11 | 11 | 11 |
| time | 13 | 13 | 13 |
| **Total** | **291** | **291** | **284** |

Only the five SQLite modules and the `sqlite_recovery` and `backend_parity`
targets were absent in minimal mode. The full build also listed `schema.sql`.
The 291 inputs comprise 124 implementation files, 107 test files, 18 example
files and 42 benchmark files. Cargo metadata reported 13 libraries, one
binary, 103 test targets, 17 examples and 12 benchmark targets. A traversal
of all internal path dependencies including development edges found no cycle.

**Dead-code checks.** No dead-code or unused-code suppressions, ignored tests,
`todo!` or `unimplemented!` placeholders surfaced. A second pass counted
identifier occurrences in Rust sources with comments and strings removed.
All 18 declaration names appearing once were accounted for:

- Fourteen event `#[test]` functions each appeared in the passing test log.
- `toi`, `hulls` and `saves` are private modules implementing `Query`,
  `ConvexPolyhedron` and SQLite recording operations. All three are compiled.
- `IndexMut::index_mut` is invoked by indexed assignment in `algebra.test.rs`.

The uncovered function entries in the line report include formatting and
clone implementations, defensive error paths in replay and SQLite, and the
intentionally empty sandbox entry point. Public APIs may have external
callers. The compiler checks cover this host; Windows environment decoding
and non-Unix file replacement branches were inspected in source only.

**Duplication checks.** The scan compared contiguous 80-token windows and
function bodies of at least 25 tokens with local names normalized. It
identified the shared CRC, wide cross product, triangle and quad proximity
methods, quad ray queries and shape-cast conversion. Math now owns the wide
product and geometry uses its existing dimension and trait macros. Both
shape casts already validate the closed interval in `cast_entry` before
rounding, so the redundant `fraction` helper was removed.

The follow-up scan of 2,286 named function bodies found no matching
production bodies or 80-token runs. One repeated single-expression `cube`
fixture constructs bounds in three independent spatial test targets.
The nine matching windows in tests and benchmarks cover setup, assertions
for different types and Criterion registration. They remain local to the
harnesses to avoid a new test dependency. These checks detect literal and
structural matches; they cannot prove semantic uniqueness.

**Alias checks.** The graph's direct `crc32c` trace omitted callers of
`stream::crc`. The import in `vonk-event/src/stream/mod.rs` resolves to
`vonk_checksum::crc32c`. Source checks followed the alias in stream formats,
snapshot bodies, portable replay and SQLite reads and writes. The only Rust
source containing the Castagnoli polynomial is `vonk-checksum/src/lib.rs`.
`vonk-serialization/src/lib.rs` re-exports that same function. The three
wide cross-product consumers are `Vector3::cross`, geometry's `Wide<3>::cross`
and collision's `V::cross`.

## Verification

Checked on `aarch64-apple-darwin`, Rust 1.101.0. Git blob prefixes:
`Cargo.toml` `15eb6987`, `Cargo.lock` `edadf13b`, checksum `7fc22271`,
event format `203ddde2`, serialization frame `a19390bf`, core root `d0f3cb1e`,
game adapter `31b556bb`, integration tests `81a01c34`. The concurrent
event project maintains its own [checkpoint log](vonk-event-progress.md).

| Check | Result |
|---|---|
| `cargo fmt --all -- --check`, `git diff --check`, `.github/check-test-targets.sh` | Passed. Local Markdown scan: 223 relative links in 36 documents, no broken references. |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | Passed |
| `cargo build --locked --workspace --all-features` | Debug, release and examples passed. All-target check passed. `bash .github/ci/rust.sh all` ran 17 examples in 18 invocations, including both `save_load` backends. |
| `bash .github/ci/rust.sh all` | 1,066 passed including doctests, portable saves, reconstruction, SQLite recovery and store contracts. Local log: `target/consolidated-workspace.log`. |
| `PACKAGES='["vonk-event","vonk-core"]' bash .github/ci/rust.sh minimal` | Passed memory-only tests, doctests, examples and benchmark compilation. Strict minimal-feature workspace Clippy also passed. |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps --all-features` | All 14 packages passed. |
| `bash .github/ci/coverage.sh` | 11,957 of 12,169 lines. Time 171/171, ID 127/135, config 100/101, serialization 128/128, checksum 8/8. Local report: `target/coverage/summary.txt`. |
| `.github/ci/{self-test,dependencies,freshness}.sh` | Selection, comparison, versions, advisories, bans, sources, unused dependencies and exact license expressions passed. |

## Measurements

The optimized workspace run used `cargo bench --locked --workspace --all-features`
with each Criterion target selected explicitly by `--bench vonk-<name>`.
Options: `--warm-up-time 0.02 --measurement-time 0.05 --sample-size 10
--nresamples 1000 --noplot`. The short run checks all operations. Use longer
measurements on an idle host before drawing performance conclusions.

| Suite | Cases | Example point estimate |
|---|---:|---|
| Checksum | 1 | `Frame/crc32c/1k` 3.8166 µs |
| Config | 5 | `Settings/resolve` 32.658 ns |
| ID | 28 | `HandlePool/allocate/reuse` 1.3829 ns |
| Serialization | 17 | `Frame/encode/1k` 3.9837 µs |
| Time | 20 | `FixedStep/advance/frame` 2.2153 ns |
| Collection, collision, geometry, math, spatial, string | 1,877 | 29, 18, 531, 1,124, 164 and 11 cases respectively |

The 1,948 measurements are in local `target/consolidated-criterion.log`.
Two distinct methods shared `Ray2/at`. The affected rerun in
`target/consolidated-rays.log` records geometry's `Ray2/at` and collision's
`Ray2/at/CollisionRay` separately. The short run overlapped other checks;
its comparisons to cached samples are unsuitable for release decisions.
`cargo bench --locked -p vonk-event --all-features --bench vonk-event`
ran separately (`target/consolidated-event.log`): 72 delivery cases and a
full-queue rejection case with zero steady-state allocations and reallocations.
The harness also measured policies, portable saves and 2,048-tick memory
and SQLite sessions.

`bash .github/ci/benchmark.sh 005aee24cc51303b0e3fdd911d003105d1245724`
passed all six historical comparisons. Median changes were collection
+2.7%, collision −0.1%, geometry +0.3%, math −0.1%, spatial +0.1% and
string −0.2%. The script reported no baseline for checksum, config, ID,
serialization or time. See `target/consolidated-baseline.log`. This gate
measures one case per historical suite. The short run flagged changes
against cached readings, including slowdowns, and cannot establish a
before-and-after result for every operation.
