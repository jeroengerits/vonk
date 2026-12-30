#!/usr/bin/env bash
set -euo pipefail

edge() {
    local result
    result=$(jq -n -r --arg owner "$2" --arg target "$3" --arg kind "$4" \
        --argjson optional "${5:-true}" --argjson defaults "${6:-false}" \
        '{packages:[{name:$owner, manifest_path:"/crates/example/Cargo.toml",
          dependencies:[{name:$target, kind:$kind, optional:$optional, uses_default_features:$defaults}]}]}' |
        jq -r -f .github/ci/dependencies.jq)
    if [[ $1 == allow && -n $result || $1 == deny && -z $result ]]; then
        echo "Expected $1: $2 -> $3 ($4), got: $result" >&2
        exit 1
    fi
}
edge allow vonk-collision vonk-spatial dev
edge deny vonk-collision vonk-spatial normal
edge deny vonk-math external normal
edge allow vonk-network vonk-math normal
edge deny vonk-network vonk-routing normal
edge deny vonk-flow vonk-graph normal
edge deny vonk-routing vonk-graph normal
edge deny vonk-geometry vonk-collision dev
edge deny vonk-recording vonk-event normal
edge deny vonk-event vonk-recording normal
edge allow vonk-recording vonk-event dev
edge deny vonk-session vonk-render normal
edge deny vonk-render vonk-core normal
edge allow vonk-render vonk-shader normal
edge deny vonk-shader wgpu normal
edge allow vonk-shader naga dev
edge deny vonk-app vonk-window build
edge allow vonk-session vonk-recording normal
edge deny vonk-render sdl2 normal
edge deny vonk-audio cpal normal
edge deny vonk-animation winit build
edge deny vonk-ecs sdl2 normal
edge deny vonk-ecs winit dev
edge deny vonk-text wgpu normal
edge deny vonk-particle sdl2-sys normal
edge deny vonk-tilemap glfw normal
edge allow vonk-window sdl2 normal
edge allow vonk-ecs criterion dev
edge deny vonk-ecs criterion normal
edge allow vonk-runtime vonk-audio normal
edge deny vonk-runtime vonk-audio normal false
edge deny vonk-runtime vonk-window normal false true
edge deny vonk-core vonk-runtime normal true true
echo "Dependency policy fixtures passed."
