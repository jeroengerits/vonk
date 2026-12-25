# Vonk release plan

Publish to `dev` in small commits. Push each stage only after the previous
stage passes on GitHub Actions. This plan covers source publication only.
Tags, releases, crate publication and promotion to `main` require a separate decision.

## 1. Verify CI before importing the workspace

The initial CI commit (`eef8a7d`) reached `main` before the switch to `dev`.
The runner's Rust 1.100.1 could not build the smoke test. Commit `a92926c`
installs Rust 1.101.0 explicitly. The [first successful run on dev](https://github.com/jeroengerits/vonk/actions/runs/51710322688)
validated the workflow, checked the shell scripts, tested Windows command
handling and built a temporary Rust library. No project source was required.

## 2. Import the workspace in dependency order

Keep each crate's implementation, tests, examples, documentation and declared
benchmark targets together. Update `Cargo.toml` and `Cargo.lock` in the same
commit as each new member. Check each intermediate workspace before continuing.

| Commit | Scope |
| --- | --- |
| `1b87e4d` | Workspace configuration, `vonk-core` and `vonk-sandbox` |
| `79f9ff8` | `vonk-math` |
| `043b738` | `vonk-geometry` |
| `1d039eb` | `vonk-spatial`, needed by collision tests |
| `8589157` | `vonk-collision` |
| `1f71db0` | `vonk-collection` |
| `1ee7431` | `vonk-string` |
| `8947b07` | Full CI matrix, coverage, API and dependency checks |

These commits were pushed together. [CI checks](https://github.com/jeroengerits/vonk/actions/runs/51710588108)
and [all 11 workspace jobs](https://github.com/jeroengerits/vonk/actions/runs/51710588413)
passed. The first workspace revision establishes the API baseline.
Later pushes compare against the previous `dev` revision.

## 3. Publish the guides

1. Commit `README.md` and [the CI guide](.github/CI.md) together. Check
   relative links, example commands and the `dev` badge.
2. Commit this release plan separately. Push both commits to `dev`.
3. Confirm both workflows pass for the final commit and the tree is clean.

## Simulation libraries

Include `vonk-time`, `vonk-id`, `vonk-config` and `vonk-checksum` first.
Both `vonk-serialization` and `vonk-event` depend on `vonk-checksum`.
Include both before the engine facade. Update the workspace manifest, lockfile, CI selection tests and
documentation together. Verify the [compatibility fixtures](docs/foundations.md)
before changing a persisted format. Retain the old fixture when adding a
migration. Keep `vonk-sandbox` dependent only on `vonk-core`.

## Checks for each push

Stage explicit paths. Review `git diff --cached` and `git diff --cached --check`.
Keep AI instructions, credentials, caches and generated reports local.
Use a clean checkout when the working tree contains unrelated changes.

```sh
git fetch origin dev
git merge-base --is-ancestor origin/dev HEAD
actionlint
shellcheck .github/ci/*.sh .github/check-test-targets.sh
bash .github/ci/self-test.sh
bash .github/ci/quality.sh
cargo xtest
cargo xdoctest
cargo check --locked --workspace --examples --benches
```

CI may compile and lint benchmark targets. **Never run benchmarks in CI.**
There is no scheduled, push, pull request or manual benchmark workflow.
The comparison self-test uses synthetic data. Local timing requires an explicit request.

```sh
git push origin dev
git ls-remote origin refs/heads/dev
gh run list --branch dev --commit "$(git rev-parse HEAD)" \
  --json databaseId,name,headSha,status,conclusion,url
```

Match the remote hash and both run hashes to `git rev-parse HEAD`. Watch
each run with `gh run watch RUN_ID --exit-status`. Require **CI checks** and
**CI** to succeed, including the `required` job, all platform tests, at least
95% line coverage, quality checks and dependency/API policy. Missing,
cancelled or failed runs block the next stage.

On failure, inspect `gh run view RUN_ID --log-failed`, reproduce the failure
using the CI guide and push a focused fix to `dev`. Recheck both workflows
for the new commit. Never force-push or lower a threshold to clear a failure.
