#!/usr/bin/env bash
set -euo pipefail

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
metadata=(--locked --format-version 1 --all-features)
cargo metadata "${metadata[@]}" > "$dir/locked.json"
cp -R Cargo.toml Cargo.lock crates games "$dir/"
cargo update --manifest-path "$dir/Cargo.toml"
cargo metadata --manifest-path "$dir/Cargo.toml" "${metadata[@]}" > "$dir/updated.json"
failed=0
jq -L .github/ci -ers 'include "versions"; registry_updates' \
    "$dir/locked.json" "$dir/updated.json" || failed=1
jq -L .github/ci -r 'include "versions"; direct_dependencies' "$dir/locked.json" > "$dir/direct.tsv"
while IFS=$'\t' read -r name version; do
    crate=$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')
    case ${#crate} in
        1|2) prefix=${#crate} ;;
        3) prefix="3/${crate:0:1}" ;;
        *) prefix="${crate:0:2}/${crate:2:2}" ;;
    esac
    curl -fsS --retry 3 --max-time 30 "https://index.crates.io/$prefix/$crate" > "$dir/index.json"
    jq -L .github/ci -ers --arg name "$name" --arg locked "$version" \
        'include "versions"; check_latest($name; $locked)' "$dir/index.json" || failed=1
done < "$dir/direct.tsv"
exit "$failed"
