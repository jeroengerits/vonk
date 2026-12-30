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
names=$(jq -er --argjson selected "$selected" '
    .packages | INDEX(.name) as $packages |
    if ($selected | length) == 0 then error("empty selection") else
        $selected[] as $name |
        ($packages[$name] // error("unknown package: \($name)")) |
        [$name, any(.targets[]; .kind | index("lib"))] | @tsv
    end' <<<"$metadata" | tr -d '\r')
targets=()
libs=()
while IFS=$'\t' read -r name library; do
    targets+=(-p "$name")
    if [[ $library == true ]]; then
        libs+=(-p "$name")
    fi
done <<<"$names"

args=(--locked "${targets[@]}" ${features[@]+"${features[@]}"})
cargo build "${args[@]}"
cargo test "${args[@]}" --bins --tests
if ((${#libs[@]})); then
    cargo test --locked "${libs[@]}" --doc ${features[@]+"${features[@]}"}
fi
examples=$(jq -r --argjson selected "$selected" '
    .packages[] | .name as $pkg | select($selected | index($pkg)) |
    .targets[] | select(.kind | index("example")) |
    [$pkg,.name,((."required-features" // []) | join(","))] | @tsv' <<<"$metadata" | tr -d '\r')
if [[ -n $examples ]]; then
    mkdir -p target
    output=$(mktemp -d "target/examples-$mode.XXXXXX")
    trap 'rm -rf "$output"' EXIT
    while IFS=$'\t' read -r package example required; do
        run=(cargo run --locked -p "$package" --example "$example" ${features[@]+"${features[@]}"})
        if [[ -n $required && $mode != all ]]; then
            run+=(--features "$required")
        fi
        if [[ $package == vonk-render && $example == particles ]]; then
            "${run[@]}" -- "$output/particles.ppm" world=true tick=90 seed=17
        elif [[ $package == vonk-core && $example == scene_file ]]; then
            "${run[@]}" -- crates/vonk-core/examples/village.json
        elif [[ $package == vonk-core && $example == editor ]]; then
            "${run[@]}" -- crates/vonk-core/examples/editor/ui.json "$output/editor.ppm" --ui
        elif [[ $package == vonk-core && $example == profile ]]; then
            "${run[@]}" -- "$output/profile.json"
        elif [[ $package == vonk-core && $example == cooked_scene ]]; then
            "${run[@]}" --features gltf -- cook "$output/gallery.vpkz" "$output/source.rgba"
            "${run[@]}" -- load "$output/gallery.vpkz" "$output/cooked.rgba"
            cmp "$output/source.rgba" "$output/cooked.rgba"
        elif [[ $package == vonk-core && $example == packaged_scene ]]; then
            "${run[@]}" --features gltf -- build "$output/stage.vpak"
            "${run[@]}" -- render "$output/stage.vpak" "$output/stage.ppm"
        elif [[ $package == vonk-recording && $example == save_load ]]; then
            "${run[@]}" -- memory
            if [[ $mode == all ]]; then "${run[@]}" -- sqlite; fi
        else
            "${run[@]}"
        fi
    done <<<"$examples"
fi
