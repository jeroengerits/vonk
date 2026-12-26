#!/usr/bin/env bash
set -euo pipefail

base=$(git rev-parse --verify "${1:?supply a baseline revision}^{commit}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
git archive "$base" | tar -x -C "$dir"
if [[ ! -f "$dir/Cargo.toml" && ! -d "$dir/crates" ]]; then
    cargo metadata --locked --format-version 1 --no-deps >/dev/null
    echo "The baseline predates the workspace. This revision establishes the API baseline."
    exit 0
fi
cargo metadata --manifest-path "$dir/Cargo.toml" --locked --format-version 1 --no-deps > "$dir/base.json"
cargo metadata --locked --format-version 1 --no-deps > "$dir/head.json"
jq -L .github/ci -ers 'include "versions"; check_versions' "$dir/base.json" "$dir/head.json"
libraries() {
    jq -r '.packages[] | select(any(.targets[]; .kind | index("lib"))) | .name' "$1" | sort
}
before=$(libraries "$dir/base.json")
after=$(libraries "$dir/head.json")
args=()
while IFS= read -r name; do
    if grep -Fxq -- "$name" <<<"$after"; then
        args+=(-p "$name")
    else
        echo "Removed library: $name (baseline $base)" >&2
        exit 1
    fi
done <<<"$before"
comm -13 <(echo "$before") <(echo "$after") | sed 's/^/New library: /'
if git diff --quiet "$base" -- . ':(exclude).github/**'; then
    echo "No changes outside .github; skipping Rust API comparison."
    exit 0
fi
cargo semver-checks --baseline-root "$dir" --release-type patch --all-features "${args[@]}"
