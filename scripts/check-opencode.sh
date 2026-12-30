#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
for file in scripts/verify.sh scripts/opencode-metrics.sh; do bash -n "$file"; done
jq -e '.permissions and .policies' opencode.jsonc >/dev/null
for command in plan build review audit crate game docs verify release cleanup; do
    grep -Fq '$ARGUMENTS' ".opencode/commands/vonk/$command.md"
done
for agent in architect reviewer tester documenter; do
    grep -qx 'mode: subagent' ".opencode/agents/vonk-$agent.md"
done
for skill in .opencode/skills/vonk-*/SKILL.md; do
    name=${skill%/*}
    grep -Fxq "name: ${name##*/}" "$skill"
    grep -Fq "${name##*/}" AGENTS.md
done
for manifest in crates/*/Cargo.toml games/*/Cargo.toml; do
    grep -Fxq '## Unreleased' "${manifest%/*}/CHANGELOG.md"
done
preview() { bash scripts/verify.sh --dry-run "$@"; }
focused=$(preview --package vonk-math --test lib)
[[ ${focused% } == 'cargo test --locked -p vonk-math --test lib' ]]
consumers=$(preview --consumers vonk-recording)
grep -Fq 'vonk-recording --features sqlite' <<<"$consumers"
grep -Fq 'cargo test --locked -p vonk-session' <<<"$consumers"
features=$(preview --package vonk-core --features session)
grep -Fq -- '--no-default-features --features session' <<<"$features"
grep -Fq -- '--all-features' <<<"$features"
release=$(preview --release)
grep -Fq '.github/ci/quality.sh' <<<"$release"
if grep -Eq 'cargo bench|--bench' <<<"$release$features$consumers"; then exit 1; fi
if preview --package invalid-package >/dev/null 2>&1; then exit 1; fi
if preview --workspace --test lib >/dev/null 2>&1; then exit 1; fi
echo 'OpenCode files, changelog headings and verification previews passed.'
