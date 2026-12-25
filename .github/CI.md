# Continuous integration

Run commands from the workspace root. Use stable Rust with `rustfmt`, `clippy`
and `llvm-tools-preview`, the minimum Rust version from `Cargo.toml`, Bash,
Git, `jq`, ShellCheck and actionlint. Install `cargo-deny`, `cargo-machete`,
`cargo-semver-checks` and `cargo-llvm-cov` for the policy and coverage jobs.
The pinned installer in the workflows carries the tool versions and checksums.

## What runs

| Event | Checks |
|---|---|
| Pull request | Stable with all features and MSRV with default features on Ubuntu for affected packages. Workspace formatting, lint, docs, coverage, dependency policy and API compatibility run in parallel. |
| Dev, main, merge queue, manual CI, weekly Tuesday | Full workspace, plus stable without default features on Ubuntu, default features on macOS and Windows, optimized Linux build and dependency freshness. |

Use the `required` job from [CI](workflows/ci.yml) for branch protection.
It requires success from every upstream job, including the reusable
[policy workflow](workflows/policy.yml). CI checks benchmark targets for
compilation only. Timing runs are local and opt-in. PRs run without repository
secrets. Checkouts discard credentials and only main pushes save Rust caches.
Dependabot checks Cargo and action pins weekly.

## Reproduce a failure

The job summary and logs identify the failing package, configuration and
revision. Use **Re-run failed jobs** in Actions to keep successful results.
Locally, run just the relevant line:

```sh
actionlint
shellcheck .github/ci/*.sh .github/check-test-targets.sh
bash .github/ci/self-test.sh
bash .github/ci/quality.sh
bash .github/ci/rust.sh all
bash .github/ci/rust.sh minimal
RUSTUP_TOOLCHAIN=1.101.0 bash .github/ci/rust.sh default
cargo build --locked --workspace --release --all-features
bash .github/ci/coverage.sh
bash .github/ci/dependencies.sh
bash .github/ci/freshness.sh
bash .github/ci/api.sh origin/dev
```

`rust.sh` builds the selection, runs tests, doctests and executable examples,
and compiles benchmark targets. It passes `memory` to the event `save_load`
example and exercises `sqlite` as well in all-features mode.
To restrict it to committed changes, compare
against the merge base:

```sh
base=$(git merge-base origin/dev HEAD)
packages=$(bash .github/ci/scope.sh "$base")
PACKAGES="$packages" bash .github/ci/rust.sh all
```

The selection includes reverse dependencies, including development dependencies.
The self-test simulates Windows CRLF output and checks the package, doctest
and example arguments received by Cargo.
Unknown, deleted or shared paths and empty diffs select all packages. Omit
`PACKAGES` to include uncommitted changes across the workspace.

## Reading the reports

- **Coverage:** at least 95% of instrumented workspace lines must execute.
  Aim for 100%. The seven-day artifact contains `summary.txt` with missing
  lines and `lcov.info`. Local reports live in `target/coverage/`. Each run
  uses a fresh build directory to avoid obsolete binaries. The filter excludes
  the sibling `*.test.rs` test harnesses.
- **Dependencies:** cargo-deny checks RustSec advisories, yanks, wildcard
  requirements and sources. cargo-machete checks for unused dependencies.
  The license gate reviews exact expressions for every external package in
  Cargo metadata, including development dependencies. Missing or unfamiliar
  expressions need review. The workspace itself has no declared license.
  The SQLite dependency chain includes `foldhash` (Zlib); preserve its
  source notice and mark source alterations. `rustix`, `linux-raw-sys` and
  `r-efi` each offer MIT or Apache-2.0 among their alternatives.
  The desktop adapter brings in `sdl2-sys` (MIT AND Zlib). Include the
  [SDL notices](../crates/vonk-window/NOTICES.md) with desktop distributions,
  preserve the original source notice and mark changes to SDL sources.
  Freshness compares locked and updated Cargo metadata in a temporary copy,
  including transitive dependencies. It also checks direct dependencies against
  the latest stable, non-yanked crates.io releases outside manifest requirements.
  Review the job summary and update manifests and `Cargo.lock` together.
  Keep local path requirements aligned with the workspace
  version when bumping `0.0.x`.
- **API:** PRs compare against the base SHA, pushes against the previous tip,
  and scheduled runs against the nearest earlier `v` release tag or parent.
  The initial commit establishes a baseline. Unchanged versions are allowed.
  Changed versions must increase SemVer precedence; build metadata alone does
  not count. Major and minor bumps must reset lower components. Separately,
  the API check explicitly requires
  patch compatibility because `0.0.x` can otherwise skip breaking-change lints.
  The first workspace import establishes the baseline when the previous
  revision contains only CI files. New libraries are reported. Removing a library fails.
- **Benchmarks:** `bash .github/ci/benchmark.sh <revision>` takes real
  measurements. Run only on an idle machine when you intend to benchmark.
  One case per Criterion suite compares the baseline and working tree on the
  same machine. Packages absent from the baseline revision are reported
  separately. Run the [event harness](../crates/vonk-event/BENCHMARKS.md)
  independently. A regression fails when the new median's lower confidence
  bound exceeds the baseline upper bound by more than 10%. Missing cases or
  invalid estimates fail. Inspect the local Criterion reports and reproduce
  on dedicated hardware before attributing a slowdown to code. The self-test
  uses synthetic estimates and never measures performance.
