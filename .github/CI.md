# Continuous integration

Run commands from the workspace root. Use stable Rust with `rustfmt`, `clippy`
and `llvm-tools-preview`, the minimum Rust version from `Cargo.toml`, Bash,
Git, `jq`, ShellCheck and actionlint. Install `cargo-deny`, `cargo-machete`,
`cargo-semver-checks` and `cargo-llvm-cov` for the policy and coverage jobs.
The pinned installer in the workflows carries the tool versions and checksums.

## What runs

`bash .github/ci/architecture.sh` checks declared workspace edges, including
optional and target-specific dependencies, against `.github/ci/dependencies.jq`.
It tests imports and resolved dependencies from individual features through
`full`. Silent desktop builds exclude the mixer; standalone `audio` excludes
the runtime. Presentation and ECS packages allow only approved test tools as
external dependencies. Run `bash .github/ci/dependencies-test.sh` for allowed and forbidden
edge fixtures. Update both files when introducing a new dependency direction.

| Event | Checks |
|---|---|
| Pull request | Test affected packages and their dependents on all three systems. Run workspace quality, coverage and policy checks in parallel. |
| Dev, main, merge queue, manual CI, weekly Tuesday | Test the full workspace. Also test stable without defaults, build the release profile on Linux and check dependency freshness. |

The stable matrix has one job per OS. Ubuntu enables all features and tests
`vonk-recording` separately with memory and SQLite. macOS and Windows use
default features. A separate Ubuntu job tests defaults on the minimum Rust
version from Cargo metadata and runs the stable no-defaults check when due.

Each OS also runs optimized tests and doctests for selected packages in
[`release-packages.txt`](ci/release-packages.txt). Push, PR and merge queue
runs set `CARGO_PROFILE_RELEASE_LTO=off` for that step to reduce link time.
Scheduled and manual tests use ThinLTO. The Linux release build always uses
the workspace release profile.

Use the `required` job from [CI](workflows/ci.yml) for branch protection.
It requires success from every upstream job, including the reusable
[policy workflow](workflows/policy.yml). PRs run without repository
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

`rust.sh` builds the selection and runs tests, doctests and executable examples.
It runs [the recording example](../crates/vonk-recording/README.md#saving-and-reopening-a-session)
`save_load` with `memory` and, in all-features mode, `sqlite`.
To select packages affected by committed changes, compare against the merge base:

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

- **Coverage:** at least 95% of instrumented workspace lines must execute,
  both overall and for each package listed in `ci/release-packages.txt`.
  Aim for 100%. The seven-day artifact contains `summary.txt` with missing
  lines and `lcov.info`. Local reports live in `target/coverage/`. Each run
  uses a fresh build directory to avoid obsolete binaries. The filter excludes
  the sibling `*.test.rs` test harnesses. Coverage runs adapter tests with
  `--include-ignored` and exercises game startup with SDL dummy drivers.
  Linux jobs install Mesa Vulkan for headless rendering. Keep ignored tests
  suitable for CI and leave benchmarks outside the test targets.
- **Documentation:** library builds deny missing public documentation.
  Both binary and library builds treat rustdoc warnings as errors.
- **Dependencies:** cargo-deny checks RustSec advisories, yanks, wildcard
  requirements and sources. cargo-machete checks for unused dependencies.
  The two unmaintained transitive dependency exceptions in `deny.toml`
  expire on 2027-03-31. Review `metal` and `owned_ttf_parser` updates
  before that date.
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
  Changes confined to `.github/` still run version and library checks but
  skip the Rust API comparison.
  The initial commit establishes a baseline. Unchanged versions are allowed.
  Changed versions must increase SemVer precedence; build metadata alone does
  not count. Major and minor bumps must reset lower components. Separately,
  the API check explicitly requires
  patch compatibility because `0.0.x` can otherwise skip breaking-change lints.
  The first workspace import establishes the baseline when the previous
  revision contains only CI files. New libraries are reported. Removing a library fails.
