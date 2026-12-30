#!/usr/bin/env bash
set -euo pipefail

metadata=$(cargo metadata --locked --format-version 1 --no-deps)
violations=$(jq -r -f .github/ci/dependencies.jq <<<"$metadata")
if [[ -n $violations ]]; then
    echo "$violations" >&2
    exit 1
fi

check_features() {
    local actual
    local args=(--locked -p vonk-core --no-default-features)
    if [[ -n $1 ]]; then
        args+=(--features "$1")
    fi
    actual=$(cargo tree "${args[@]}" --edges normal --prefix none |
        awk '/^vonk-/ && $1 != "vonk-core" {print $1}' | LC_ALL=C sort -u | paste -sd ' ' -)
    if [[ $actual != "$2" ]]; then
        echo "Unexpected dependency set for ${1:-minimal}: '$actual', expected '$2'" >&2
        exit 1
    fi
    cargo test "${args[@]}" --quiet --test features
}
check_features "" ""
cargo test --locked --quiet -p vonk-core --no-default-features --features network,graph,routing,flow --test features
check_features math "vonk-math"
for feature in chunk flow graph ledger noise placement resource routing terrain; do
    check_features "$feature" "vonk-$feature"
done
for feature in camera field; do
    check_features "$feature" "vonk-$feature vonk-math"
done
for feature in network region snap spline; do
    check_features "$feature" "vonk-math vonk-$feature"
done
check_features geometry "vonk-geometry vonk-math"
check_features collision "vonk-collision vonk-geometry vonk-math"
check_features spatial "vonk-geometry vonk-math vonk-spatial"
check_features collection "vonk-collection"
check_features string "vonk-string"
check_features collision,spatial "vonk-collision vonk-geometry vonk-math vonk-spatial"
check_features render3d "vonk-animation vonk-math vonk-particle vonk-render vonk-text"
check_features foundation "vonk-collection vonk-id vonk-math vonk-random vonk-string vonk-time"
check_features world "vonk-animation vonk-collision vonk-ecs vonk-geometry vonk-hierarchy vonk-id vonk-math vonk-physics vonk-prefab vonk-scene vonk-state vonk-tilemap"
check_features audio "vonk-audio"
check_features presentation "vonk-animation vonk-particle vonk-render vonk-text"
check_features platform "vonk-app vonk-input vonk-runtime vonk-time vonk-ui vonk-window"
check_features desktop "vonk-app vonk-input vonk-runtime vonk-time vonk-ui vonk-window"
check_features platform,audio "vonk-app vonk-audio vonk-input vonk-runtime vonk-time vonk-ui vonk-window"
check_features desktop,audio "vonk-app vonk-audio vonk-input vonk-runtime vonk-time vonk-ui vonk-window"
check_features gpu "vonk-animation vonk-app vonk-input vonk-particle vonk-render vonk-runtime vonk-text vonk-time vonk-ui vonk-window"
cargo test --locked --quiet -p vonk-runtime --no-default-features --test lib
check_features full "vonk-animation vonk-app vonk-asset vonk-audio vonk-board vonk-camera vonk-checksum vonk-chunk vonk-collection vonk-collision vonk-config vonk-debug vonk-ecs vonk-event vonk-field vonk-flow vonk-geometry vonk-graph vonk-hierarchy vonk-id vonk-input vonk-ledger vonk-math vonk-network vonk-noise vonk-particle vonk-pathfinding vonk-physics vonk-placement vonk-prefab vonk-random vonk-recording vonk-region vonk-render vonk-resource vonk-routing vonk-runtime vonk-scene vonk-score vonk-serialization vonk-session vonk-shader vonk-snap vonk-spatial vonk-spline vonk-state vonk-storage vonk-string vonk-terrain vonk-text vonk-tilemap vonk-time vonk-ui vonk-window"
echo "Workspace dependency policy and isolated engine builds passed."
