---
name: vonk-release
description: Prepare or audit Vonk releases, changelog coverage, version changes, public API compatibility and release CI readiness. Use for release notes, missing Unreleased entries or migration checks across packages.
---

# Reconcile a release with its evidence

1. Identify the requested scope and confirmed baseline revision. Inspect Git history and the working tree separately. List affected packages, including games and consumers of changed exports or feature defaults. Check [CI selection](../../../.github/ci/release-packages.txt) separately from workspace membership. If the baseline is unknown, report that limitation.
2. Match public changes to each affected package's `CHANGELOG.md` using the [changelog rules](../../../AGENTS.md#changelogs). Check Added, Changed, Deprecated, Removed, Fixed and Security as applicable. Include migration steps for changed imports, features or save formats. Preserve dated history. Keep pending work under `## Unreleased`; a development commit date is insufficient evidence of publication.
3. Compare inherited versions, internal dependency requirements and lockfile entries. Check old consumer imports, default and minimal features, and relevant save/replay fixtures. Inspect [API checks](../../../.github/ci/api.sh) and [version rules](../../../.github/ci/versions.jq). With a verified baseline and prerequisites, run `bash .github/ci/api.sh <baseline>` from the root. Record uncovered packages or configurations.
4. Follow [CI reproduction steps](../../../.github/CI.md#reproduce-a-failure). Check `bash .github/ci/quality.sh`, `cargo xtest` and `cargo xdoctest` as appropriate. Separate local results from hosted platform checks. Never run benchmarks without explicit permission.

For an audit, leave files unchanged. For an authorized release edit, move only confirmed entries under the supplied version and date, retaining an empty `## Unreleased`. Report package, evidence, migration, checks and blockers. Require explicit authorization for commits, tags, pushes or publication.
