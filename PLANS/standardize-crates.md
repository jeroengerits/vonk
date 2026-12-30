# Standardize Vonk crates

Use [math](../crates/vonk-math/README.md) for depth and
[collection](../crates/vonk-collection/README.md) for clarity. Apply this
checklist to every `crates/vonk-*` package, including both references.

1. Compare workspace membership, the package index, manifests, consumers
   and feature-gated exports. Check each direct dependency in isolation.
2. Explain the problem, first working example, alternatives, constraints
   and recovery path. Include ordering, precision and cost where relevant.
3. Check public Rustdoc, links, runnable examples and failure cases. Keep
   one source for examples shared by the README and API docs where possible.
4. Review module boundaries, names, visibility and errors. Preserve public
   paths, defaults, dependency direction, formats and replay behavior.
5. Match sibling tests and integration suites to manifest targets. Exercise
   boundaries and rejected operations with deterministic fixtures.
6. Compare public operations with benchmark cases. Keep setup and resets
   outside timing. Compile targets only; never execute benchmarks here.
7. Record caller-visible changes under Unreleased, retaining history.
8. Run the package checks, then workspace formatting, target registration,
   checks, lint, tests, doctests, strict docs and feature combinations in
   [AGENTS.md](../AGENTS.md#verification). Record evidence and remaining gaps.

Review foundations before consumers. Keep engine behavior and games unchanged.
Use the package matrix below to track the checked scope of each category.

## Verification

The review covers 56 crates. The workspace includes seven more game packages.
All 63 packages have an Unreleased section. The package index links to all
56 crate guides. The review preserved runtime APIs and feature defaults.

| Check | Result |
|---|---|
| `cargo xtest` | 1,252 passed |
| `cargo test --locked --workspace --no-default-features --lib --bins --tests` | 1,249 passed |
| `cargo test --locked --workspace --all-features --lib --bins --tests` | 1,299 passed |
| `cargo test --locked -p vonk-spatial --test grids --test voxels --test spatial` | 29 passed |
| `cargo test --locked -p vonk-prefab --no-default-features --features document` | 6 passed including doctests |
| `cargo test --locked -p vonk-session` | 8 tests and 2 doctests passed, also with minimal and all features |
| `cargo xdoctest` and `cargo test --locked --workspace --all-features --doc` | 267 and 268 passed |
| `cargo test --locked -p vonk-recording --features sqlite` | 71 passed, including doctests |
| `bash .github/ci/architecture.sh` and `bash .github/check-test-targets.sh` | Passed isolated consumer and registration checks |
| `cargo fmt --all -- --check`, `cargo xcheck`, `cargo xlint` | Passed |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | Passed |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --no-deps` | Passed with default features and again with `--all-features` |
| `cargo check --locked --workspace --benches` and again with `--all-features` | 53 targets in the all-feature build, including 23 new targets |
| `CARGO_TARGET_DIR=target/sp-audit python3 .github/check-benchmark-coverage.py --details` | 1,530 of 1,530 inventoried operations matched a named timing loop |
| [Compiler call review](operation-review.md) | 1,530 operations across 53 libraries each have a source location, an owning test use and at least one timed call |

Workspace test counts use the outer result of each test executable. The
isolated child processes used by some tests are excluded from the totals.

All 25 Cargo examples ran successfully, with the recording example exercised
on both storage backends for 26 runs. The new examples cover a network detour,
a short input tap, a reward preview and a command tape branch. The README
check also ran 31 Rust snippets from guides separate from crate-level Rustdoc.
The three new integration tests cover stale mutable entity access, repeated
previews across bag refills and appending after playback reaches the end.

For future reviews, repeat the isolated feature checks: workspace builds can
combine dependency features across packages. Use separate desktop checks for
live display, GPU and audio devices. No interactive device, external generation
or benchmark runs were part of this review.

## Package review

The package links open the corresponding guides. Each row describes the
decision illustrated in that crate. Status links point to the source, manifest,
examples, benchmark fixtures or release notes used for the review.

- **Improved** means the relevant guide, code or target changed.
- **Complete** means the existing item passed the checks below. For structure,
  these cover workspace membership, package boundaries, target registration
  and compilation. For tests, they cover the registered suites.
- **Not applicable** covers the sandbox's empty entry point, binaries without
  a library API, and benchmark ownership in the libraries re-exported by core.

An executable README or Rustdoc example counts as an example. Larger workflows
have Cargo targets. The Tests column links to the [operation review](operation-review.md).
The benchmark column shows matched operations / inventoried operations and
links to the target that registers the cases.

The compiler review compared the call inside each timed routine with calls
in the owning test targets. In 1,460 cases the printed call paths matched
after removing crate prefixes. The other 70 rows show both paths. Trait
callbacks can have different implementors, and different module paths can
also refer to the same shared fixture.
The operation count does not imply identical generic instantiations.

The [recording review](operation-review.md#vonk-recording) includes a
fixture and assertion finding for each of its 55 operations. Three matching
`Counter` paths originally hid separate implementations. The benchmark and
test now compile the [same source](../crates/vonk-recording/tests/support/damage.rs).
Their three paths now differ in module qualification. Two other recording
differences are import spelling and one is concrete versus boxed dispatch.
The other 64 differences span collection, runtime and spatial. All 70
rows with different printed paths have individual findings.

The [session review](operation-review.md#vonk-session) covers 18 simulation,
session and playback operations plus nine byte tape operations. Tests and
timings share the [score implementation](../crates/vonk-session/tests/support/score.rs).
The command pair yields 16 from seed 7 versus 15 in reverse order. The
recording test compares every batch after advancing the cursor, including
32 empty ticks. All 27 operations have individual findings.

The isolated all-feature refresh added 28 operations: eight in [asset](operation-review.md#vonk-asset),
six in [prefab](operation-review.md#vonk-prefab), five in ECS, five in input
and four in render. The native GPU readback test passed when explicitly
selected, including adapter diagnostics. The workspace test totals above
precede concurrent render changes; later model imports are outside this snapshot.
External Rustdoc source links identify the 26 methods of the re-exported
`serde_json::Value` as outside prefab ownership. Asset and prefab have
individual findings for all 14 additions. The dependency lookup case
measures repeated reads through a single importer, including tracking the
first read. It excludes setup and catalog installation.

The [spatial review](operation-review.md#vonk-spatial) covers all 146
operations. The 114 additional findings include a split-plane lookup,
padding-only contact rejection and exact 2D and 3D candidate lists.
In the 32-cube scene, a radius of two includes boxes 2 through 8 but
only centers 3 through 8. `bash scripts/verify.sh --package vonk-spatial`
passed 103 tests and 26 doctests.

Of the original 32 differing paths, four trait calls now use the same planar R-tree in
tests and timing. The other 28 retain different grid or voxel payloads:
distinct test values expose stride errors that uniform timed inputs hide.
The revised iterators consume values or entries instead of relying on counts.

The [collection review](operation-review.md#vonk-collection) covers all 29
operations. The former right range `32..96` covered every residue modulo
48. Using `32..64` for keyed comparisons exercises both membership outcomes.
Four tests now use the same receiver as the timed call. Other tests borrow
iterators to check consumption or use distinct payloads to expose ordering.
`bash scripts/verify.sh --package vonk-collection` passed 28 tests and
30 doctests. A separate render model check passed two tests with one
adapter-dependent test ignored after the model module became available.

The [math review](operation-review.md#vonk-math) covers the original 22
receiver differences. The 3×3 factor tests check a nonidentity permutation,
both triangular factors, orthogonality and reconstruction. The SVD test
also checks the known spectrum with a 16-sweep budget and rejects a zero
budget on the same input. Float storage tests use unequal components.
`bash scripts/verify.sh --package vonk-math` passed 392 tests and 76
doctests. The refreshed math inventory has 528 implementation, test and
timed callback matches. All 528 now have individual findings.

The [event review](operation-review.md#vonk-event) covers all 54 operations.
The 37 additional findings include two recovery callbacks that previously
returned `Healthy`. After one eviction the bus skips three records to reach
the tail and the inspector skips one to retain two. The discard callback
now counts a registered channel rejection. `schedule_after` previously timed an uninitialized
clock error. The revised case schedules a command three ticks after tick 4.
Tests check tied delivery at 7, cancellation authority after restoration
and the command still pending at 9. Drain, handle and denial callbacks
consume their entries. `bash scripts/verify.sh --package vonk-event`
passed 85 tests and 14 doctests. The three filters have separate timed
construction and application cases.

The [ID review](operation-review.md#vonk-id) covers all 14 operations in
15 timed cases. Allocation has separate append and reuse cases. The
non-sorted free list exercises validation during restoration, and a late
invalid index checks that the original pool survives rejection. The marker
tests remain in place alongside tests using the timed `u8` specialization.
`bash scripts/verify.sh --package vonk-id` passed 18 tests and 3 doctests.

The [input review](operation-review.md#vonk-input) covers all 13 operations.
The tick fixture now consumes a pending tap and a due repeat in that order.
The clear fixture starts from the same state and checks that the next tick
is empty. Replacing repeat settings while held exercises the delay restart.
`bash scripts/verify.sh --package vonk-input` passed 17 tests and one
doctest. The checks use supplied input sequences without a desktop window.

The [runtime review](operation-review.md#vonk-runtime) covers all 16
operations. The 11 printed path differences reflect fixture qualification.
Tests check focus before update, twelve occupied voice slots, a bounded
desktop frame and the exact fallback pixels after renderer reset.
`cargo test --locked -p vonk-runtime --all-features` passed eleven tests
and one doctest, counting each dummy-driver test once. Six tests passed
without default features and eight with desktop alone. The isolated core
`platform` feature and workspace benchmark targets compiled. No benchmarks
were run.

The [resource review](operation-review.md#vonk-resource) covers all eight
operations. The integer-key tests check the same balances, units and limits
as the timed callbacks. The three conversion cases share one callback and
exercise success, exact capacity and a late failure after staged withdrawals.
`bash scripts/verify.sh --package vonk-resource` passed 12 tests and one
doctest.

The [chunk review](operation-review.md#vonk-chunk) covers seven operations
and eight timed callbacks. The insertion and replacement cases check
different previous payloads. The drain test checks all 64 positions after
loading in reverse row order, replacing one payload and removing another.
`bash scripts/verify.sh --package vonk-chunk` passed 11 tests and one doctest.

The [ECS review](operation-review.md#vonk-ecs) covers all 26 operations.
The 19 world, entity and command findings check ordered sparse queries,
generation and world boundaries, component replacement and continued
delivery after stale commands. An allocator checkpoint reproduces the next
three allocations without copying components. The schedule fixture stages a component during
input, observes it in simulation and records cleanup. A second job on one
worker signals that the first result is ready before timing `try_next`.
`bash scripts/verify.sh --package vonk-ecs --features tasks` passed 18
tests and two doctests each with default and minimal features, and 22 tests
and three doctests each with tasks enabled and with all features.

The [random review](operation-review.md#vonk-random) covers the three
shuffle bag calls and five stream operations. The first draw and the
refilling draw use separate callbacks. Starting from seed 42, the first
round starts with 6 and ends with 9. The next preview is 23. Tests check
the whole first permutation and the resumed second round.
`bash scripts/verify.sh --package vonk-random` passed 11 tests and two doctests.

The [config review](operation-review.md#vonk-config) covers five operations
using one health schema. A child process tests overrides in isolation;
the timed process lookup still reads the host environment. The
[state review](operation-review.md#vonk-state) covers three operations
and checks guard arguments and retained values after each request.
Package verification passed 21 config tests and four state tests, plus
one doctest per package. Both benchmark targets compiled without execution.

The [geometry review](operation-review.md#vonk-geometry) covers all 280 operations.
For the tetrahedron with axis intercepts at two, the distance from
`(0.5, 0.5, 0.5)` to the mesh is `0.5 / √3`. Its distance to the solid
is zero. The height field now samples unequal X and Z coordinates. The two
planar crossings return unique points, and the clip window removes half
the square. `bash scripts/verify.sh --package vonk-geometry` passed 146 tests
and 41 doctests. The isolated all-feature inventory matched 280 implementations,
test receivers and timed callbacks. No benchmarks were run.

The [render review](operation-review.md#vonk-render) covers all 39 snapshot
operations. The all-feature build matched 52 operations to tests and timed
callbacks, including 13 later additions outside the snapshot. The default
suite passed 18 tests and one doctest. With all features, 33 tests and one
doctest passed, and all six native tests passed separately with `--ignored`.

The [collision review](operation-review.md#vonk-collision) covers 33 operations
and 34 timed callbacks, including both ray dimensions. Tests distinguish
touching from penetration, signed motion from a forward ray hit, and a
confirmed miss from a failed impact candidate. Package verification passed
61 tests and one doctest. Benchmark targets were compiled only.

The [debug review](operation-review.md#vonk-debug) matched 22 operations to
their implementations, tests and timed callbacks. The inspector cancels at
tick 16, rewinds for a seek to eight and reports a deliberately incorrect
digest at tick 12 in a separate replay. Package verification passed 11 tests
and one doctest. The minimal core consumer compiled with `debug-tools`.
No benchmarks were run.

The [serialization review](operation-review.md#vonk-serialization) matched
18 operations to their implementations, distinguishing tests and timed
callbacks. The 144-byte SAVE fixture has CRC-32C `0x621f0f17`. The codec
tests check rejection without partial writes or cursor movement at each
integer width. Package verification passed 14 tests and one doctest.
Benchmark targets were compiled only.

The [time review](operation-review.md#vonk-time) matched all 17 operations
to their implementations, tests and timed callbacks. The clock sample
now produces 19 ns from a 25 ns interval. The fixed-step case retains
27 ns after issuing three ticks. The repeating timer crosses three deadlines
and retains 3 ns. Package verification passed 32 tests, two doctests and
the deadline example. Benchmark targets were compiled only.

The [application review](operation-review.md#vonk-app) matched all 15
operations to implementations, tests and timed callbacks. A 35 ms frame
issues two updates and defers 15 ms. The tests distinguish preserving
that time from discarding it, and verify restart cancellation before
another request. Package verification passed nine tests and one doctest.
Benchmark targets were compiled only.

The [network review](operation-review.md#vonk-network) matched all 11
operations to implementations, tests and timed callbacks. The crossing
fixture yields eight junctions and five segments after splitting. Package
verification passed six tests and one doctest. The isolated core `network`
feature and network benchmark target compiled. No benchmarks were run.

The [string review](operation-review.md#vonk-string) matched all 11
operations to implementations, tests and timed callbacks. Scalar range
`1..5` borrows bytes `1..9`. The natural comparison puts frame 9 before
frame 12, and the whitespace fixture exercises trimming and internal
collapse. Package verification passed 19 tests and 14 doctests. The isolated
core `string` feature and workspace benchmark targets compiled. No benchmarks
were run.

The [field review](operation-review.md#vonk-field) matched all nine
operations to implementations, tests and timed callbacks. The rectangular
grid test checks all 3,072 cells after diffusion and both sample types at
the last center. Package verification passed 14 tests and one doctest. The
isolated core `field` feature and workspace benchmark targets compiled.
No benchmarks were run.

The [menu review](operation-review.md#vonk-ui) matched all nine snapshot
operations to implementations, assertions and timed callbacks. A regression
test reproduced premature clipping of large strides. Computing both row
edges before clipping restored the expected bounds. All 15 UI tests, two
doctests and nine Emberfall host tests passed. Workspace benchmark targets
compiled without execution. Seven newer widget operations await individual
review alongside the 13 newer render operations outside this snapshot.

The [window review](operation-review.md#vonk-window) matched nine snapshot
operations plus `Window::poll_ui` to implementations, assertions and timed
callbacks. The two drains differ by one editing event. The all-feature
suite passed nine tests and two doctests with dummy video. Desktop tests
also passed with audio disabled. The workspace benchmark targets and
all-feature window benchmark compiled without execution.

The [audio review](operation-review.md#vonk-audio) matched eight snapshot
operations to implementations, assertions and timed callbacks. The tone
ends 416 samples into a 480-sample block. The mixer releases one voice
179 samples into its block. Package verification passed 18 tests and two
doctests. The `spatial_audio` example produced two identical 192,000-frame
renders. Workspace benchmark targets compiled without execution. Eleven
newer stereo and WAV operations await review outside the snapshot alongside
the 13 render and seven widget operations.

The [camera review](operation-review.md#vonk-camera) matched eight operations
to implementations, assertions and timed calls across nine benchmark cases.
The tests track one map point before pan, after pan and after zoom in both
projections. Package verification passed ten tests and one doctest. Four
raster tests passed, and the isolated core `camera` feature, cube example
and workspace benchmark targets compiled. No benchmarks were run.

The [region review](operation-review.md#vonk-region) matched all eight
operations to implementations, assertions and timed callbacks. Two exterior
points define an oblique cut. Reversing the line swaps the outputs, and
the midpoint of the cut belongs to both boundaries. Package verification
passed eleven tests and one doctest. The isolated core `region` feature
and workspace benchmark targets compiled. No benchmarks were run.

The [graph review](operation-review.md#vonk-graph) matched all seven
operations to implementations, assertions and timed callbacks. Reversing
the bridge changed directed reachability while leaving node 2 isolated.
Package verification passed nine tests and one doctest. The core `detour`
example returned `[0, 2, 3]` with unmet demand of four. The isolated core
`graph` feature and workspace benchmark targets compiled without running
benchmarks.

The [storage review](operation-review.md#vonk-storage) matched all seven
operations to implementations, assertions and timed callbacks. The tests
distinguish nonblocking update contention from staging rejection and
confirm that a retry replaces the original 128 bytes. Package verification
passed eight tests and one doctest. The core `data` feature and workspace
benchmark targets compiled. No benchmarks were run.

The [terrain review](operation-review.md#vonk-terrain) matched all seven
operations to implementations, assertions and timed callbacks. The 64×48
ramp yields height 17.75 and slope (8, −5) at (22.5, 30.25). One erosion
step preserves the total height of 121,352. Package verification passed
twelve tests and one doctest. The isolated core `terrain` feature and
workspace benchmark targets compiled. No benchmarks were run.

The [ledger review](operation-review.md#vonk-ledger) matched all five
operations to implementations, assertions and timed callbacks. The four
posting cases use successive journal prefixes. Replaying the transfer
before income fails, while the original order credits reserve with 535
minor units. Package verification passed seven tests and one doctest.
The isolated core `ledger` feature and workspace benchmark targets compiled.
No benchmarks were run.

The [snap review](operation-review.md#vonk-snap) matched all five operations
to implementations, assertions and timed callbacks. The open path has
tied vertices five units from the origin and tied projections three units
away. Closing it adds a zero-distance hit. Package verification passed
twelve tests and one doctest. The isolated core `snap` feature and workspace
benchmark targets compiled. No benchmarks were run.

The [spline review](operation-review.md#vonk-spline) matched five operations
to implementations, assertions and ten timed cases. Both curve families
use the same controls. Tests check positions, derivatives, one-chord and
64-chord lengths, centerlines and signed offsets. Package verification
passed ten tests and one doctest. The isolated core `spline` feature and
workspace benchmark targets compiled. No benchmarks were run.

The [tilemap review](operation-review.md#vonk-tilemap) matched all five
operations to implementations, assertions and six timed callbacks. A
same-layer replacement changes frame 109 to 113. The animation wraps
from 52 to 40, and iteration consumes all seven occupied cells. Package
verification passed six tests and two doctests. The isolated core `tilemap`
feature and workspace benchmark targets compiled. No benchmarks were run.

The [asset review](operation-review.md#vonk-asset) matched the four
remaining byte-store operations to implementations, assertions and timed
callbacks. The exact-budget retry succeeded after a rejected stream.
Package verification passed 17 tests and two doctests. The isolated core
`data` feature and workspace benchmark targets compiled without running
benchmarks. The current asset inventory has 19 operations. Seven await
individual review outside the snapshot: `pack`, `Package::open`,
`Package::version`, `Package::entries`, `Package::get`, `compress_package`
and `expand_package`. Together with render, widget and audio additions,
this brings the known newer backlog to 38.

The [hierarchy review](operation-review.md#vonk-hierarchy) matched all four
operations to implementations, assertions and timed callbacks. Tests check
ordered direct children, rotation and shear, cycle rejection and stale
links after slot reuse. Three hierarchy tests and two doctests passed,
as did the prefab and scene library suites. The isolated core `hierarchy`
feature, `platform` example with `prefab` and workspace benchmark targets
compiled. No benchmarks were run.

The [text review](operation-review.md#vonk-text) matched all four operations
to implementations, assertions and timed callbacks. The scaled label
measured 34×30 pixels. Both drawing modes matched independent masks across
all 5,760 RGB bytes per canvas. Package verification passed ten tests
and one doctest. The isolated core `presentation` feature and workspace
benchmark targets compiled. No benchmarks were run.

The [board review](operation-review.md#vonk-board) matched all three
operations to implementations, assertions and timed callbacks. Tests check
the last footprint cell, ordered neighbors and all surviving rows. Four
board tests, one doctest and two pathfinding tests passed. The isolated
core `rules` feature and workspace benchmark targets compiled. No
benchmarks were run.

The [physics review](operation-review.md#vonk-physics) matched all three
2D operations to implementations, assertions and timed callbacks. Tests
check both bodies after rejection, retry and a second step. Package
verification passed 30 tests and three doctests. The isolated core
`physics` feature and workspace benchmark targets compiled without running
benchmarks. Five newer operations await review: `Body3::new`,
`Body3::impulse_at`, `Character3::step`, `step3` and `step3_with_joints`.
The known backlog outside the snapshot is now 43.

Of 1,530 operations, 1,509 have individual findings. The remaining 21
operations have inventory links and family findings.
They still need individual fixture and assertion review to the same standard.
The linked operation lists are an inventory; a call alone supplies no
evidence that a test would catch a wrong return value.

For [merge](../crates/vonk-event/benches/vonk-event/operations.rs#L144),
the expected producer is fixed before sampling. The [timer](../crates/vonk-event/benches/vonk-event/operations.rs#L12)
starts after registration, enqueueing and borrowing the batch. Each sample
includes the clock read overhead. Collection iterators, owned snapshots,
save buffers and fresh drawing destinations are also prepared outside timing.

The review exposed four casts that started in contact, six index updates
that reused the original box and three restore cases that captured state
inside timing. The revised fixtures exercise a halfway hit, move the indexed
object and restore precomputed states. Contract tests check those behaviors
independently. Remaining limits include indirect assertions through helpers,
untested input combinations and device-dependent presentation. No benchmark
was run to validate its setup or obtain measurements.

### Reproduce the operation audit

Use a fresh target directory for all-feature documentation so other builds
cannot replace feature-gated pages. From the workspace root:

```sh
cargo doc --locked --workspace --all-features --no-deps --target-dir target/sp-audit
CARGO_TARGET_DIR=target/sp-audit python3 .github/check-benchmark-coverage.py --details
cargo check --locked --workspace --all-features --benches
```

The [checker](../.github/check-benchmark-coverage.py) lists the crate, public
operation, Criterion case and source file. It counts free functions, public
inherent methods and crate-defined trait methods, including generated APIs.
Specialized inherent methods are counted separately for each dimension and
field type. A trait method counts once across implementations. Re-exports,
external trait implementations, constants and binary entry points are excluded.

The check looks for the operation in the timed callback, skipping the setup
argument of batched loops. A negative control moved `Inspector::advance` to
setup in a temporary copy; the checker reported that operation missing.
The check uses source text and case names. It cannot resolve Rust receiver
types, prove branch coverage, or validate fixtures at runtime. Review new
registration patterns and callbacks by hand. No timing data was collected.

| Crate | README | Rustdoc | Structure | Tests | Examples | Benchmarks | Changelog | Findings and limits |
|---|---|---|---|---|---|---|---|---|
| [vonk-animation](../crates/vonk-animation/README.md) | Improved: synchronizing frame selection and easing | [Improved](../crates/vonk-animation/src/lib.rs) | [Improved](../crates/vonk-animation/Cargo.toml) | [2 calls](operation-review.md#vonk-animation) | [Improved](../crates/vonk-animation/README.md) | [2/2](../crates/vonk-animation/benches/vonk-animation/main.rs) | [Improved](../crates/vonk-animation/CHANGELOG.md) | The repeat fixture samples tick 123. The boundary test distinguishes wrapping from holding the final frame. |
| [vonk-app](../crates/vonk-app/README.md) | Improved: draining deferred updates without counting elapsed time twice | [Improved](../crates/vonk-app/src/lib.rs) | [Complete](../crates/vonk-app/Cargo.toml) | [15 calls](operation-review.md#vonk-app) | [Complete](../crates/vonk-app/README.md) | [15/15](../crates/vonk-app/benches/vonk-app/main.rs) | [Improved](../crates/vonk-app/CHANGELOG.md) | All 15 operations have individual findings. A paused frame with 15 ms pending distinguishes resume, reset and close. Quitting cancels a queued restart immediately; consuming a restart preserves mute. |
| [vonk-asset](../crates/vonk-asset/README.md) | Improved: choosing between buffered and streamed asset loading | [Improved](../crates/vonk-asset/src/lib.rs) | [Improved](../crates/vonk-asset/Cargo.toml) | [12 calls](operation-review.md#vonk-asset) | [Complete](../crates/vonk-asset/README.md) | [12/12](../crates/vonk-asset/benches/vonk-asset/main.rs) | [Improved](../crates/vonk-asset/CHANGELOG.md) | All 12 snapshot operations have individual findings. A patterned palette fills the remaining 768 bytes. An oversized stream stops after one excess byte and leaves the full allowance available for retry. Seven newer package operations have inventory evidence only. |
| [vonk-audio](../crates/vonk-audio/README.md) | Improved: handling mixer capacity and overlapping cues | [Improved](../crates/vonk-audio/src/lib.rs) | [Improved](../crates/vonk-audio/Cargo.toml) | [8 calls](operation-review.md#vonk-audio) | [Complete](../crates/vonk-audio/README.md) | [8/8](../crates/vonk-audio/benches/vonk-audio/main.rs) | [Improved](../crates/vonk-audio/CHANGELOG.md) | All eight snapshot operations have individual findings. A tone clips inside a nonzero buffer and leaves its tail intact. The half-gain mix crosses the end of Impact while Rise continues. Eleven newer stereo and WAV operations have inventory evidence only. |
| [vonk-board](../crates/vonk-board/README.md) | Improved: validating footprints before compacting rows | [Improved](../crates/vonk-board/src/lib.rs) | [Improved](../crates/vonk-board/Cargo.toml) | [3 calls](operation-review.md#vonk-board) | [Complete](../crates/vonk-board/README.md) | [3/3](../crates/vonk-board/benches/vonk-board/main.rs) | [Improved](../crates/vonk-board/CHANGELOG.md) | All three operations have individual findings. A four-cell footprint meets a blocker at its tip. Four cleared rows contain two adjacent pairs. Neighbor traversal preserves left, right, up, down order. |
| [vonk-camera](../crates/vonk-camera/README.md) | Improved: choosing an orbit projection for an editor | [Improved](../crates/vonk-camera/src/lib.rs) | [Improved](../crates/vonk-camera/Cargo.toml) | [8 calls](operation-review.md#vonk-camera) | [Complete](../crates/vonk-camera/README.md) | [8/8](../crates/vonk-camera/benches/vonk-camera/main.rs) | [Improved](../crates/vonk-camera/CHANGELOG.md) | All eight operations have individual findings. A quarter turn, world-space pan and zoom move the eye to (12, −1, 5). Both projection cases check an off-center point and near and far depth before division by W. |
| [vonk-checksum](../crates/vonk-checksum/README.md) | Improved: preserving the checksum across chunk boundaries | [Improved](../crates/vonk-checksum/src/lib.rs) | [Improved](../crates/vonk-checksum/Cargo.toml) | [1 calls](operation-review.md#vonk-checksum) | [Complete](../crates/vonk-checksum/README.md) | [1/1](../crates/vonk-checksum/benches/vonk-checksum/main.rs) | [Improved](../crates/vonk-checksum/CHANGELOG.md) | The timed block is 4,096 bytes with seed zero. Known vectors and split-point tests distinguish an incremental checksum from independent block checksums. |
| [vonk-chunk](../crates/vonk-chunk/README.md) | Improved: invalidating mesh caches after unloading chunks | [Improved](../crates/vonk-chunk/src/lib.rs) | [Improved](../crates/vonk-chunk/Cargo.toml) | [7 calls](operation-review.md#vonk-chunk) | [Complete](../crates/vonk-chunk/README.md) | [7/7](../crates/vonk-chunk/benches/vonk-chunk/main.rs) | [Improved](../crates/vonk-chunk/CHANGELOG.md) | All seven operations use u32 payloads in the selected tests and callbacks. The [shared fixtures](../crates/vonk-chunk/tests/support/chunks.rs) separate insertion from replacement and prepare 64 dirty keys across both axes. Tests verify signed boundaries, invalidation without a write and removal before a drain. Heap-owned payload costs remain outside these cases. |
| [vonk-collection](../crates/vonk-collection/README.md) | Improved: choosing a duplicate-key policy for inventory rows | [Improved](../crates/vonk-collection/src/lib.rs) | [Improved](../crates/vonk-collection/Cargo.toml) | [29 calls](operation-review.md#vonk-collection); 25 path differences | [Complete](../crates/vonk-collection/examples) | [29/29](../crates/vonk-collection/benches/vonk-collection/main.rs) | [Improved](../crates/vonk-collection/CHANGELOG.md) | All 29 operations have individual findings. The [shared sample](../crates/vonk-collection/tests/support/sample.rs) repeats after 71 values. Keyed set cases now exercise 16 absent and 32 shared residues. Tests check ordered representatives and the unread tail after early exits. Timing uses copied integers, so tagged ranking tests distinguish ties and move-only tests cover ownership. |
| [vonk-collision](../crates/vonk-collision/README.md) | Improved: interpreting shape cast fractions | [Improved](../crates/vonk-collision/src/lib.rs) | [Improved](../crates/vonk-collision/Cargo.toml) | [33 calls](operation-review.md#vonk-collision) | [Improved](../crates/vonk-collision/examples) | [33/33](../crates/vonk-collision/benches/vonk-collision/main.rs) | [Improved](../crates/vonk-collision/CHANGELOG.md) | All 33 operations have individual findings across 34 callbacks. Competing hits exercise pair ordering and miss filtering. Moving targets shift the contact coordinate from 3 to 2.5. Spatial sphere cases isolate Z. |
| [vonk-config](../crates/vonk-config/README.md) | Improved: keeping machine-specific overrides out of replay | [Improved](../crates/vonk-config/src/lib.rs) | [Improved](../crates/vonk-config/Cargo.toml) | [5 calls](operation-review.md#vonk-config) | [Complete](../crates/vonk-config/examples) | [5/5](../crates/vonk-config/benches/vonk-config/main.rs) | [Improved](../crates/vonk-config/CHANGELOG.md) | All five operations use the [shared health schema](../crates/vonk-config/tests/support/health.rs). Tests separate parsing from final validation and check injected and process overrides. Only the child test controls the process environment. |
| [vonk-console](../crates/vonk-console/README.md) | Improved: choosing a creation profile and testing the edit loop | Not applicable | [Complete](../crates/vonk-console/Cargo.toml) | Complete: [`rejects_empty_requests`](../crates/vonk-console/src/main.test.rs) | [Improved](../crates/vonk-console/README.md) | Not applicable | [Improved](../crates/vonk-console/CHANGELOG.md) | The binary checks each edit before restart. The restart test uses a local project; no external generation was requested or exercised. |
| [vonk-core](../crates/vonk-core/README.md) | Improved: choosing a clock feature and rerouting around a closed link | [Complete](../crates/vonk-core/src/lib.rs) | [Improved](../crates/vonk-core/Cargo.toml) | Complete: [`replay_and_snapshot_suffix_match_live_at_every_boundary`](../crates/vonk-core/src/lib.test.rs) | [Improved](../crates/vonk-core/examples) | Not applicable | [Improved](../crates/vonk-core/CHANGELOG.md) | The facade forwards library operations. Feature checks cover consumer imports and replay tests compare snapshot suffixes with live state; timing belongs to the defining crates. |
| [vonk-debug](../crates/vonk-debug/README.md) | Improved: separating debugger actions from recorded commands | [Improved](../crates/vonk-debug/src/lib.rs) | [Improved](../crates/vonk-debug/Cargo.toml) | [22 calls](operation-review.md#vonk-debug) | [Complete](../crates/vonk-debug/README.md) | [22/22](../crates/vonk-debug/benches/vonk-debug/main.rs) | [Improved](../crates/vonk-debug/CHANGELOG.md) | All 22 operations have individual findings. Tests check two dropped markers, alternating frame intervals, backward seeks and a mismatch at tick 12. The overlay check uses an in-memory canvas. |
| [vonk-ecs](../crates/vonk-ecs/README.md) | Improved: choosing immediate or deferred component edits | [Improved](../crates/vonk-ecs/src/lib.rs) | [Improved](../crates/vonk-ecs/Cargo.toml) | [26 calls](operation-review.md#vonk-ecs) | [Improved](../crates/vonk-ecs/examples) | [26/26](../crates/vonk-ecs/benches/vonk-ecs/main.rs) | [Improved](../crates/vonk-ecs/CHANGELOG.md) | All 26 operations have individual findings. The [shared world](../crates/vonk-ecs/tests/support/scene.rs) exercises reverse component insertion, slot reuse, missing components and allocator restoration. The command queue continues after two stale writes. Tests distinguish registration rollback, phase visibility and capacity release. The [poll fixture](../crates/vonk-ecs/tests/support/ready.rs) guarantees a completed first job. Blocking collection still depends on worker timing. See the [phase fixture](../crates/vonk-ecs/tests/support/phases.rs) for deferred visibility. |
| [vonk-event](../crates/vonk-event/README.md) | Improved: using independent readers for the same event | [Improved](../crates/vonk-event/src/lib.rs) | [Improved](../crates/vonk-event/Cargo.toml) | [54 calls](operation-review.md#vonk-event) | [Complete](../crates/vonk-event/examples) | [54/54](../crates/vonk-event/benches/vonk-event/main.rs) | [Improved](../crates/vonk-event/CHANGELOG.md) | All 54 operations have individual findings. The [lag fixture](../crates/vonk-event/tests/support/lag.rs) distinguishes skipping three records at Now from one at Oldest. Discard counts a registered topic rejection. Readers and inspectors consume committed data. The [scheduler fixture](../crates/vonk-event/tests/support/clock.rs) checks tied deadlines and restored handles. Heap-owning payload costs remain unmeasured. |
| [vonk-field](../crates/vonk-field/README.md) | Improved: sampling between cells and scheduling diffusion | [Improved](../crates/vonk-field/src/lib.rs) | [Improved](../crates/vonk-field/Cargo.toml) | [9 calls](operation-review.md#vonk-field) | [Complete](../crates/vonk-field/README.md) | [9/9](../crates/vonk-field/benches/vonk-field/main.rs) | [Improved](../crates/vonk-field/CHANGELOG.md) | All nine operations have individual findings. A 64×48 grid distinguishes row and column order. The same fractional point yields scalar one and vector (1.5, −2). Diffusion changes only the impulse and its four neighbors. |
| [vonk-flow](../crates/vonk-flow/README.md) | Improved: distinguishing network capacity from travel cost | [Improved](../crates/vonk-flow/src/lib.rs) | [Improved](../crates/vonk-flow/Cargo.toml) | [1 calls](operation-review.md#vonk-flow) | [Complete](../crates/vonk-flow/README.md) | [1/1](../crates/vonk-flow/benches/vonk-flow/main.rs) | [Improved](../crates/vonk-flow/CHANGELOG.md) | The three unit edges require rerouting the first assignment to satisfy both sinks. Equal-length path tests check the separate edge-order rule. |
| [vonk-geometry](../crates/vonk-geometry/README.md) | Improved: testing ray hits at extreme distances | [Improved](../crates/vonk-geometry/src/lib.rs) | [Improved](../crates/vonk-geometry/Cargo.toml) | [280 calls](operation-review.md#vonk-geometry) | [Complete](../crates/vonk-geometry/examples) | [280/280](../crates/vonk-geometry/benches/vonk-geometry/main.rs) | [Improved](../crates/vonk-geometry/CHANGELOG.md) | All 280 operations have individual findings. Tests distinguish grazing rays, separated casts, partial clipping and interior distances on a mesh and its solid. Traversal callbacks consume every cell. The timed oriented boxes use identity rotation. A rectangular control checks the dimension order of the square height field. |
| [vonk-graph](../crates/vonk-graph/README.md) | Improved: distinguishing directed reachability from weak connectivity | [Improved](../crates/vonk-graph/src/lib.rs) | [Improved](../crates/vonk-graph/Cargo.toml) | [7 calls](operation-review.md#vonk-graph) | [Complete](../crates/vonk-graph/README.md) | [7/7](../crates/vonk-graph/benches/vonk-graph/main.rs) | [Improved](../crates/vonk-graph/CHANGELOG.md) | All seven operations have individual findings. Reversing the bridge blocks travel from 0 to 255 while preserving weak components of sizes 255 and one. Parallel insertions retain edge order and costs. |
| [vonk-hierarchy](../crates/vonk-hierarchy/README.md) | Improved: resolving transforms after a parent change | [Improved](../crates/vonk-hierarchy/src/lib.rs) | [Improved](../crates/vonk-hierarchy/Cargo.toml) | [4 calls](operation-review.md#vonk-hierarchy) | [Complete](../crates/vonk-hierarchy/README.md) | [4/4](../crates/vonk-hierarchy/benches/vonk-hierarchy/main.rs) | [Improved](../crates/vonk-hierarchy/CHANGELOG.md) | All four operations have individual findings. Moving the lamp between branches preserves its local translation (2, 4) and changes its world translation from (5, 7) to (6, 0). |
| [vonk-id](../crates/vonk-id/README.md) | Improved: resolving delayed commands against live handles | [Improved](../crates/vonk-id/src/lib.rs) | [Improved](../crates/vonk-id/Cargo.toml) | [14 calls](operation-review.md#vonk-id) | [Complete](../crates/vonk-id/examples) | [14/14](../crates/vonk-id/benches/vonk-id/main.rs) | [Improved](../crates/vonk-id/CHANGELOG.md) | All 14 operations have individual findings. The [shared pool image](../crates/vonk-id/tests/support/pool.rs) has one live slot, three reusable slots and one retired slot. Tests check the full reuse order and failed replacement of a live pool. The ID cursor crosses the 32-bit range. Identical markers cannot distinguish separate pools or timelines. |
| [vonk-input](../crates/vonk-input/README.md) | Improved: preserving a tap between simulation updates | [Improved](../crates/vonk-input/src/lib.rs) | [Improved](../crates/vonk-input/Cargo.toml) | [13 calls](operation-review.md#vonk-input) | [Improved](../crates/vonk-input/examples) | [13/13](../crates/vonk-input/benches/vonk-input/main.rs) | [Improved](../crates/vonk-input/CHANGELOG.md) | All 13 operations have individual findings. The [shared input sequence](../crates/vonk-input/tests/support/actions.rs) prepares a menu hold, an analog sample and a released tap. Tests check tap order, repeat deadlines and focus clearing with settings preserved. The tests supply button and axis events directly; desktop translation is outside this review. |
| [vonk-ledger](../crates/vonk-ledger/README.md) | Improved: validating a journal before replacing live balances | [Improved](../crates/vonk-ledger/src/lib.rs) | [Improved](../crates/vonk-ledger/Cargo.toml) | [5 calls](operation-review.md#vonk-ledger) | [Complete](../crates/vonk-ledger/README.md) | [5/5](../crates/vonk-ledger/benches/vonk-ledger/main.rs) | [Improved](../crates/vonk-ledger/CHANGELOG.md) | All five operations have individual findings. Four posting cases start from their own journal prefixes. A transfer of 535 minor units empties cash and credits reserve; 536 fails without changing balances or history. |
| [vonk-math](../crates/vonk-math/README.md) | Improved: composing nonuniform transforms without losing shear | [Improved](../crates/vonk-math/src/lib.rs) | [Improved](../crates/vonk-math/Cargo.toml) | [528 calls](operation-review.md#vonk-math) | [Complete](../crates/vonk-math/examples) | [528/528](../crates/vonk-math/benches/vonk-math/main.rs) | [Improved](../crates/vonk-math/CHANGELOG.md) | All 528 operations have individual findings. Tests cover signed factors, vector batches, interpolation, scalar thresholds and [shared transforms](../crates/vonk-math/tests/support/maps.rs). The square QR solve has zero residual. The timed Euler case stays away from singular angles. |
| [vonk-network](../crates/vonk-network/README.md) | Improved: mapping junction IDs to routing indices | [Improved](../crates/vonk-network/src/lib.rs) | [Improved](../crates/vonk-network/Cargo.toml) | [11 calls](operation-review.md#vonk-network) | [Complete](../crates/vonk-network/README.md) | [11/11](../crates/vonk-network/benches/vonk-network/main.rs) | [Improved](../crates/vonk-network/CHANGELOG.md) | All 11 operations have individual findings. An off-center split keeps a coincident junction isolated. Tests check both endpoint orders, parallel segments, distant handles and rejection of a branched merge. |
| [vonk-noise](../crates/vonk-noise/README.md) | Improved: sampling shared chunk edges consistently | [Improved](../crates/vonk-noise/src/lib.rs) | [Improved](../crates/vonk-noise/Cargo.toml) | [2 calls](operation-review.md#vonk-noise) | [Complete](../crates/vonk-noise/README.md) | [2/2](../crates/vonk-noise/benches/vonk-noise/main.rs) | [Improved](../crates/vonk-noise/CHANGELOG.md) | Negative sample coordinates exercise signed cells. Reference values and reversed traversal check position-based determinism. |
| [vonk-particle](../crates/vonk-particle/README.md) | Improved: choosing one-shot or repeating particles | [Improved](../crates/vonk-particle/src/lib.rs) | [Improved](../crates/vonk-particle/Cargo.toml) | [2 calls](operation-review.md#vonk-particle) | [Complete](../crates/vonk-particle/README.md) | [2/2](../crates/vonk-particle/benches/vonk-particle/main.rs) | [Improved](../crates/vonk-particle/CHANGELOG.md) | Position and repeating motion use explicit ticks. The lifetime test checks expiry and the restart boundary. |
| [vonk-pathfinding](../crates/vonk-pathfinding/README.md) | Improved: distinguishing arrival from an unreachable destination | [Improved](../crates/vonk-pathfinding/src/lib.rs) | [Complete](../crates/vonk-pathfinding/Cargo.toml) | [2 calls](operation-review.md#vonk-pathfinding) | [Complete](../crates/vonk-pathfinding/README.md) | [2/2](../crates/vonk-pathfinding/benches/vonk-pathfinding/main.rs) | [Improved](../crates/vonk-pathfinding/CHANGELOG.md) | The wall leaves one opening on row 15. The unreachable case and cyclic graph tests exercise termination separately from a successful detour. |
| [vonk-physics](../crates/vonk-physics/README.md) | Improved: retrying a rejected step with pending forces | [Improved](../crates/vonk-physics/src/lib.rs) | [Improved](../crates/vonk-physics/Cargo.toml) | [3 calls](operation-review.md#vonk-physics) | [Complete](../crates/vonk-physics/README.md) | [3/3](../crates/vonk-physics/benches/vonk-physics/main.rs) | [Improved](../crates/vonk-physics/CHANGELOG.md) | All three snapshot operations have individual findings. A two-axis impulse preserves pending force. Unequal masses split a half-unit overlap 3:1. Five newer 3D operations have inventory evidence only. |
| [vonk-placement](../crates/vonk-placement/README.md) | Improved: rechecking competing build requests | [Improved](../crates/vonk-placement/src/lib.rs) | [Improved](../crates/vonk-placement/Cargo.toml) | [1 calls](operation-review.md#vonk-placement) | [Complete](../crates/vonk-placement/README.md) | [1/1](../crates/vonk-placement/benches/vonk-placement/main.rs) | [Improved](../crates/vonk-placement/CHANGELOG.md) | The fixture previews offsets around anchor (4, 3). The turn test checks offset order as well as coordinates. |
| [vonk-prefab](../crates/vonk-prefab/README.md) | Improved: keeping mutable state independent across instances | [Improved](../crates/vonk-prefab/src/lib.rs) | [Improved](../crates/vonk-prefab/Cargo.toml) | [9 calls](operation-review.md#vonk-prefab) | [Complete](../crates/vonk-prefab/README.md) | [9/9](../crates/vonk-prefab/benches/vonk-prefab/main.rs) | [Improved](../crates/vonk-prefab/CHANGELOG.md) | The document feature adds four registry calls and two scene codecs. The single-node fixture is checked against tests with nested children and edits. The 26 methods of the re-exported serde_json::Value belong to the external crate. |
| [vonk-random](../crates/vonk-random/README.md) | Improved: previewing rewards across shuffle bag refills | [Improved](../crates/vonk-random/src/lib.rs) | [Improved](../crates/vonk-random/Cargo.toml) | [8 calls](operation-review.md#vonk-random) | [Improved](../crates/vonk-random/examples) | [8/8](../crates/vonk-random/benches/vonk-random/main.rs) | [Improved](../crates/vonk-random/CHANGELOG.md) | All eight operations use the [seed-42 deck fixture](../crates/vonk-random/tests/support/deck.rs). The two draw callbacks start at positions 0 and 51. Preparation and cloning happen outside timing. The fixed first permutation and second-round checks establish reproducibility for these inputs; permutation frequencies remain untested. |
| [vonk-recording](../crates/vonk-recording/README.md) | Improved: choosing a store and versioning game data | [Improved](../crates/vonk-recording/src/lib.rs) | [Improved](../crates/vonk-recording/Cargo.toml) | [55 calls](operation-review.md#vonk-recording); 6 path differences | [Complete](../crates/vonk-recording/examples) | [55/55](../crates/vonk-recording/benches/vonk-recording/main.rs) | [Improved](../crates/vonk-recording/CHANGELOG.md) | The original two Counter implementations counted events and subtracted damage respectively. Tests and timings now use [one driver](../crates/vonk-recording/tests/support/damage.rs) and a hit worth 2 against 3 HP. Snapshot import now requires a written prefix; the empty store is the rejection control. All 55 rows identify the distinguishing outcome and relevant fixture differences. |
| [vonk-region](../crates/vonk-region/README.md) | Improved: handling borders and shared fence lengths | [Improved](../crates/vonk-region/src/lib.rs) | [Improved](../crates/vonk-region/Cargo.toml) | [8 calls](operation-review.md#vonk-region) | [Complete](../crates/vonk-region/README.md) | [8/8](../crates/vonk-region/benches/vonk-region/main.rs) | [Improved](../crates/vonk-region/CHANGELOG.md) | All eight operations have individual findings. A directed cut divides 72 square units into 62.25 and 9.75. Two partial segments along the slope contribute five units of shared border. |
| [vonk-render](../crates/vonk-render/README.md) | Improved: keeping overlays fixed while the camera moves | [Improved](../crates/vonk-render/src/lib.rs) | [Complete](../crates/vonk-render/Cargo.toml) | [39 calls](operation-review.md#vonk-render) | [Complete](../crates/vonk-render/examples) | [39/39](../crates/vonk-render/benches/vonk-render/main.rs) | [Improved](../crates/vonk-render/CHANGELOG.md) | All 39 snapshot operations have individual findings. Tests check clipped RGB footprints, ordered translucent layers, depth reset and top-down GPU readback. The 13 newer GPU and glTF operations have inventory evidence only. |
| [vonk-resource](../crates/vonk-resource/README.md) | Improved: handling competing withdrawals in one tick | [Improved](../crates/vonk-resource/src/lib.rs) | [Improved](../crates/vonk-resource/Cargo.toml) | [8 calls](operation-review.md#vonk-resource) | [Complete](../crates/vonk-resource/README.md) | [8/8](../crates/vonk-resource/benches/vonk-resource/main.rs) | [Improved](../crates/vonk-resource/CHANGELOG.md) | All eight operations have individual findings. Tests and callbacks use the [same two-bin store](../crates/vonk-resource/tests/support/stock.rs) with integer keys. Three conversion cases distinguish five bars, exactly ten and rollback at twelve. Each mutation receives a fresh clone prepared outside timing. Existing enum-key tests also check first-error order. |
| [vonk-routing](../crates/vonk-routing/README.md) | Improved: identifying the correct edge when closing parallel roads | [Improved](../crates/vonk-routing/src/lib.rs) | [Improved](../crates/vonk-routing/Cargo.toml) | [2 calls](operation-review.md#vonk-routing) | [Complete](../crates/vonk-routing/README.md) | [2/2](../crates/vonk-routing/benches/vonk-routing/main.rs) | [Improved](../crates/vonk-routing/CHANGELOG.md) | The 256-node graph offers a cost-300 shortcut and a cheaper chain. Cached and uncached calls resolve separately; tests cover replacement by a cheaper path. |
| [vonk-runtime](../crates/vonk-runtime/README.md) | Improved: ending a headless replay on shutdown | [Improved](../crates/vonk-runtime/src/lib.rs) | [Complete](../crates/vonk-runtime/Cargo.toml) | [16 calls](operation-review.md#vonk-runtime); 11 path differences | [Complete](../crates/vonk-runtime/README.md) | [16/16](../crates/vonk-runtime/benches/vonk-runtime/main.rs) | [Improved](../crates/vonk-runtime/CHANGELOG.md) | All 16 operations have individual findings. Tests and timing share the [game, views and scene](../crates/vonk-runtime/tests/support/frame.rs). Dummy drivers exercised one bounded frame and renderer fallback. Physical presentation and playback remain unverified. |
| [vonk-sandbox](../crates/vonk-sandbox/README.md) | Improved: isolating dependency checks from linking | Not applicable | [Complete](../crates/vonk-sandbox/Cargo.toml) | Not applicable | [Improved](../crates/vonk-sandbox/README.md) | Not applicable | [Improved](../crates/vonk-sandbox/CHANGELOG.md) | The empty main links only the core dependency. There is no local operation or behavioral test target. |
| [vonk-scene](../crates/vonk-scene/README.md) | Improved: choosing stack transitions for overlays and level changes | [Improved](../crates/vonk-scene/src/lib.rs) | [Improved](../crates/vonk-scene/Cargo.toml) | [2 calls](operation-review.md#vonk-scene) | [Complete](../crates/vonk-scene/README.md) | [2/2](../crates/vonk-scene/benches/vonk-scene/main.rs) | [Improved](../crates/vonk-scene/CHANGELOG.md) | The pop case starts from a prepared stack. Overlay tests check pause and resume without reloading the underlying scene. |
| [vonk-score](../crates/vonk-score/README.md) | Improved: keeping rank and personal record ordering consistent | [Improved](../crates/vonk-score/src/lib.rs) | [Improved](../crates/vonk-score/Cargo.toml) | [3 calls](operation-review.md#vonk-score) | [Complete](../crates/vonk-score/README.md) | [3/3](../crates/vonk-score/benches/vonk-score/main.rs) | [Improved](../crates/vonk-score/CHANGELOG.md) | Recording 12 against a lowest-wins record of 10 exercises the unchanged path. Tests distinguish lower winning times, ties and foreign records. |
| [vonk-serialization](../crates/vonk-serialization/README.md) | Improved: validating a migrated payload before installing it | [Improved](../crates/vonk-serialization/src/lib.rs) | [Complete](../crates/vonk-serialization/Cargo.toml) | [18 calls](operation-review.md#vonk-serialization) | [Complete](../crates/vonk-serialization/examples) | [18/18](../crates/vonk-serialization/benches/vonk-serialization/main.rs) | [Improved](../crates/vonk-serialization/CHANGELOG.md) | All 18 operations have individual findings. Integer cases check literal little-endian bytes. The independent SAVE record separates format from schema, and a high-bit unsigned migration checks zero extension and rejection at seven bytes. |
| [vonk-session](../crates/vonk-session/README.md) | Improved: rewinding a command tape and branching from a consumed prefix | [Improved](../crates/vonk-session/src/lib.rs) | [Complete](../crates/vonk-session/Cargo.toml) | [27 calls](operation-review.md#vonk-session) | [Improved](../crates/vonk-session/examples) | [27/27](../crates/vonk-session/benches/vonk-session/main.rs) | [Improved](../crates/vonk-session/CHANGELOG.md) | The [score simulation](../crates/vonk-session/tests/support/score.rs) supplies all 18 simulation, live session and playback cases. Tests and timings distinguish command order, idle ticks and append failure. The nine tape operations use a separate byte cursor. |
| [vonk-snap](../crates/vonk-snap/README.md) | Improved: prioritizing vertices or segments in editor tools | [Improved](../crates/vonk-snap/src/lib.rs) | [Improved](../crates/vonk-snap/Cargo.toml) | [5 calls](operation-review.md#vonk-snap) | [Complete](../crates/vonk-snap/README.md) | [5/5](../crates/vonk-snap/benches/vonk-snap/main.rs) | [Improved](../crates/vonk-snap/CHANGELOG.md) | All five operations have individual findings. Reversing the open path changes which side wins equal-distance searches. The vertex radius is five and the segment radius is three. |
| [vonk-spatial](../crates/vonk-spatial/README.md) | Improved: filtering candidate bounds with shape tests | [Improved](../crates/vonk-spatial/src/lib.rs) | [Improved](../crates/vonk-spatial/Cargo.toml) | [146 calls](operation-review.md#vonk-spatial); 28 path differences | [Complete](../crates/vonk-spatial/examples) | [146/146](../crates/vonk-spatial/benches/vonk-spatial/main.rs) | [Improved](../crates/vonk-spatial/CHANGELOG.md) | All 146 operations have individual findings. The [shared scenes](../crates/vonk-spatial/tests/support/scenes.rs) exercise a BSP plane, touching squares and overlapping cubes. Tests check ordered nearest neighbors, exact candidate multiplicity, pair changes and stale bounds. The single-entry region cases do not measure subdivision. Distinct test payloads still expose errors hidden by uniform grid and voxel inputs. |
| [vonk-spline](../crates/vonk-spline/README.md) | Improved: reusing length tables for distance-based movement | [Improved](../crates/vonk-spline/src/lib.rs) | [Improved](../crates/vonk-spline/Cargo.toml) | [5 calls](operation-review.md#vonk-spline) | [Complete](../crates/vonk-spline/README.md) | [5/5](../crates/vonk-spline/benches/vonk-spline/main.rs) | [Improved](../crates/vonk-spline/CHANGELOG.md) | All five operations have individual findings across ten cases. Both curves distinguish parameter 0.37 from 37% of the estimated length. Tests check both signs of the lane offset. |
| [vonk-state](../crates/vonk-state/README.md) | Improved: handling repeated requests in a transition guard | [Improved](../crates/vonk-state/src/lib.rs) | [Improved](../crates/vonk-state/Cargo.toml) | [3 calls](operation-review.md#vonk-state) | [Complete](../crates/vonk-state/README.md) | [3/3](../crates/vonk-state/benches/vonk-state/main.rs) | [Improved](../crates/vonk-state/CHANGELOG.md) | All three operations use integer states. The guard sees both values once per request. Separate callbacks cover acceptance, denial and repetition; the owned-token test also checks preservation after denial. |
| [vonk-storage](../crates/vonk-storage/README.md) | Improved: reading the current value inside a locked update | [Improved](../crates/vonk-storage/src/lib.rs) | [Complete](../crates/vonk-storage/Cargo.toml) | [7 calls](operation-review.md#vonk-storage) | [Improved](../crates/vonk-storage/README.md) | [7/7](../crates/vonk-storage/benches/vonk-storage/main.rs) | [Improved](../crates/vonk-storage/CHANGELOG.md) | All seven operations have individual findings. A competing process cannot enter the locked decision. Rejected staging preserves both the destination and an occupied temporary file. A retry commits distinct bytes. |
| [vonk-string](../crates/vonk-string/README.md) | Improved: choosing character boundaries for labels | [Improved](../crates/vonk-string/src/lib.rs) | [Improved](../crates/vonk-string/Cargo.toml) | [11 calls](operation-review.md#vonk-string) | [Complete](../crates/vonk-string/README.md) | [11/11](../crates/vonk-string/benches/vonk-string/main.rs) | [Improved](../crates/vonk-string/CHANGELOG.md) | All 11 operations have individual findings. Tests check borrowed UTF-8 ranges, combining marks, whitespace and punctuation, literal substitutions and numeric order where lexical comparison disagrees. |
| [vonk-terrain](../crates/vonk-terrain/README.md) | Improved: resampling a building site after deformation | [Improved](../crates/vonk-terrain/src/lib.rs) | [Improved](../crates/vonk-terrain/Cargo.toml) | [7 calls](operation-review.md#vonk-terrain) | [Complete](../crates/vonk-terrain/README.md) | [7/7](../crates/vonk-terrain/benches/vonk-terrain/main.rs) | [Improved](../crates/vonk-terrain/CHANGELOG.md) | All seven operations have individual findings. A raised corner distinguishes bilinear height from both slope components. Tests check the grade after deformation and all 3,072 heights after erosion. |
| [vonk-text](../crates/vonk-text/README.md) | Improved: aligning a score when its digit count changes | [Improved](../crates/vonk-text/src/lib.rs) | [Complete](../crates/vonk-text/Cargo.toml) | [4 calls](operation-review.md#vonk-text) | [Complete](../crates/vonk-text/README.md) | [4/4](../crates/vonk-text/benches/vonk-text/main.rs) | [Improved](../crates/vonk-text/CHANGELOG.md) | All four operations have individual findings. A scaled multiline label measures 34×30 pixels. Independent masks verify every RGB byte for both drawing modes, including the space and line gap. |
| [vonk-tilemap](../crates/vonk-tilemap/README.md) | Improved: refreshing frames after neighbor edits | [Improved](../crates/vonk-tilemap/src/lib.rs) | [Improved](../crates/vonk-tilemap/Cargo.toml) | [5 calls](operation-review.md#vonk-tilemap) | [Complete](../crates/vonk-tilemap/README.md) | [5/5](../crates/vonk-tilemap/benches/vonk-tilemap/main.rs) | [Improved](../crates/vonk-tilemap/CHANGELOG.md) | All five operations have individual findings across six cases. The map distinguishes tile IDs with identical artwork, isolates rows and layers, and visits all seven occupied cells. |
| [vonk-time](../crates/vonk-time/README.md) | Improved: combining scaled time with fixed updates and deadlines | [Improved](../crates/vonk-time/src/lib.rs) | [Improved](../crates/vonk-time/Cargo.toml) | [17 calls](operation-review.md#vonk-time) | [Complete](../crates/vonk-time/examples) | [17/17](../crates/vonk-time/benches/vonk-time/main.rs) | [Improved](../crates/vonk-time/CHANGELOG.md) | All 17 operations have individual findings. The clock sample converts a real interval with fractional carry. Restores preserve paused time, two deferred ticks and a completed one-shot. |
| [vonk-ui](../crates/vonk-ui/README.md) | Improved: avoiding accidental activation after a rejected click | [Improved](../crates/vonk-ui/src/lib.rs) | [Improved](../crates/vonk-ui/Cargo.toml) | [9 calls](operation-review.md#vonk-ui) | [Complete](../crates/vonk-ui/README.md) | [9/9](../crates/vonk-ui/benches/vonk-ui/main.rs) | [Improved](../crates/vonk-ui/CHANGELOG.md) | All nine snapshot operations have individual findings. Navigation wraps between 2 and 6, overlapping rows select the first enabled hit, and vertical bounds clip each edge independently. Seven newer widget operations have inventory evidence only. |
| [vonk-window](../crates/vonk-window/README.md) | Improved: processing focus loss in event order | [Improved](../crates/vonk-window/src/lib.rs) | [Complete](../crates/vonk-window/Cargo.toml) | [9 calls](operation-review.md#vonk-window) | [Complete](../crates/vonk-window/README.md) | [9/9](../crates/vonk-window/benches/vonk-window/main.rs) | [Improved](../crates/vonk-window/CHANGELOG.md) | All nine snapshot operations and the newer `Window::poll_ui` have individual findings. Dummy drivers verify ordered focus changes, bounded audio, scene pixels and RGB fallback. Physical display, playback and hardware acceleration remain unverified. |
