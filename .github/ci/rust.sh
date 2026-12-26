#!/usr/bin/env bash
set -euo pipefail

mode=${1:-default}
case "$mode" in
    default) features=() ;;
    all) features=(--all-features) ;;
    minimal) features=(--no-default-features) ;;
    *) echo "Expected default, all or minimal" >&2; exit 2 ;;
esac

metadata=$(cargo metadata --locked --format-version 1 --no-deps)
selected=${PACKAGES:-$(bash .github/ci/scope.sh)}
names=$(jq -er 'if length == 0 then error("empty selection") else .[] end' <<<"$selected" | tr -d '\r')
targets=()
libs=()
while IFS= read -r name; do
    targets+=(-p "$name")
    if jq -e --arg name "$name" '.packages[] | select(.name == $name) |
        any(.targets[]; .kind | index("lib"))' <<<"$metadata" >/dev/null; then
        libs+=(-p "$name")
    fi
done <<<"$names"

args=(--locked "${targets[@]}" ${features[@]+"${features[@]}"})
cargo build "${args[@]}"
cargo test "${args[@]}" --bins --tests
if ((${#libs[@]})); then
    cargo test --locked "${libs[@]}" --doc ${features[@]+"${features[@]}"}
fi
cargo check "${args[@]}" --examples
examples=$(jq -r --argjson selected "$selected" '
    .packages[] | .name as $pkg | select($selected | index($pkg)) |
    .targets[] | select(.kind | index("example")) |
    [$pkg,.name,((."required-features" // []) | join(","))] | @tsv' <<<"$metadata" | tr -d '\r')
if [[ -n $examples ]]; then
    while IFS=$'\t' read -r package example required; do
        run=(cargo run --locked -p "$package" --example "$example" ${features[@]+"${features[@]}"})
        if [[ -n $required && $mode != all ]]; then
            run+=(--features "$required")
        fi
        if [[ $package == vonk-recording && $example == save_load ]]; then
            "${run[@]}" -- memory
            if [[ $mode == all ]]; then "${run[@]}" -- sqlite; fi
        else
            "${run[@]}"
        fi
    done <<<"$examples"
fi
