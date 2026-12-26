#!/usr/bin/env bash
set -euo pipefail

bash .github/ci/windows-test.sh
bash .github/ci/dependencies-test.sh

check_release() {
    local plan
    plan=$(GITHUB_EVENT_NAME="$1" bash .github/ci/matrix.sh "$2")
    [[ "${plan##*release=}" == "$3" ]]
    jq -e --arg event "$1" --arg release "$3" '
        ([.include[] | select(.features != "release") | [.os, .features]] | sort) ==
        ([["ubuntu-latest","all"], ["ubuntu-latest","default"]] +
            (if $event == "pull_request" then [] else
                [["ubuntu-latest","minimal"], ["macos-latest","default"], ["windows-latest","default"]]
            end) | sort) and
        ([.include[] | select(.features == "release") | [.os, .rust]] | sort) ==
        (if $release == "" then [] else
            [["macos-latest","stable"], ["ubuntu-latest","stable"], ["windows-latest","stable"]]
        end)
        ' \
        <<<"$(head -n 1 <<<"$plan" | cut -d= -f2-)" >/dev/null
}
check_release pull_request '["vonk-time"]' ""
check_release pull_request '["vonk-ecs","vonk-time","vonk-geometry"]' "vonk-geometry vonk-ecs"
check_release pull_request '["vonk-math"]' "vonk-math"
check_release push '["vonk-math"]' "vonk-math"

check_scope() {
    local expected=$1 actual
    shift
    actual=$(printf '%s\0' "$@" | bash .github/ci/scope.sh --stdin)
    if [[ $actual != "$expected" ]]; then
        printf 'Scope for %s: expected %s, got %s\n' "$*" "$expected" "$actual" >&2
        exit 1
    fi
}
all=$(bash .github/ci/scope.sh)
games=(abyss emberfall lantern relay ricochet starbounder)
for game in "${games[@]}"; do
    check_scope "[\"$game\"]" "games/$game/src/main.rs"
done
engine() {
    jq -cn --args '$ARGS.positional | sort' "${games[@]}" vonk-core vonk-sandbox "${@/#/vonk-}"
}
check_scope "$(engine checksum debug ecs hierarchy prefab recording score serialization session)" crates/vonk-checksum/src/lib.rs
check_scope "$(engine collision debug ecs geometry hierarchy math physics prefab render runtime spatial text window)" crates/vonk-math/src/vectors.rs
check_scope "$(engine collision debug ecs hierarchy physics prefab spatial)" crates/vonk-spatial/src/bvh.rs
check_scope "$(engine)" crates/vonk-core/src/lib.rs
check_scope "$(engine collection string)" crates/vonk-string/src/words.rs crates/vonk-collection/src/lib.rs
check_scope "$(engine app runtime time)" crates/vonk-time/src/fixed.rs
check_scope "$(engine app runtime)" crates/vonk-app/src/lib.rs
check_scope "$(engine debug ecs hierarchy prefab render runtime text window)" crates/vonk-render/src/lib.rs
check_scope "$(engine animation debug ecs hierarchy prefab render runtime text tilemap window)" crates/vonk-animation/src/lib.rs
check_scope "$(engine input runtime window)" crates/vonk-input/src/lib.rs
check_scope "$(engine window runtime)" crates/vonk-window/src/lib.rs
check_scope "$(engine board pathfinding)" crates/vonk-board/src/lib.rs
check_scope "$(engine debug ecs event hierarchy prefab recording session)" crates/vonk-event/src/lib.rs
check_scope "$(engine debug ecs hierarchy prefab recording session)" crates/vonk-recording/src/lib.rs
check_scope "$(engine debug ecs hierarchy prefab recording session score storage)" crates/vonk-storage/src/lib.rs
check_scope "$(engine ecs hierarchy prefab)" crates/vonk-ecs/src/lib.rs
check_scope "$(engine hierarchy prefab)" crates/vonk-hierarchy/src/lib.rs
check_scope "$(engine serialization score)" crates/vonk-serialization/src/lib.rs
for crate in text session; do
    check_scope "$(engine "$crate" debug ecs hierarchy prefab)" "crates/vonk-$crate/src/lib.rs"
done
for crate in debug id random; do
    check_scope "$(engine "$crate" ecs hierarchy prefab)" "crates/vonk-$crate/src/lib.rs"
done
check_scope "$(engine audio runtime)" crates/vonk-audio/src/lib.rs
for crate in config asset state ui particle pathfinding runtime score physics prefab scene tilemap; do
    check_scope "$(engine "$crate")" "crates/vonk-$crate/src/lib.rs"
done
check_scope "$all" crates/removed/src/lib.rs
check_scope "$all" crates/vonk-string/src/lib.rs Cargo.lock
echo "Package selection: direct, transitive, dev, binary, removed and global changes passed."

jq -L .github/ci -ner '
    include "versions";
    def graph($v): {packages:[{name:"fixture",version:$v,source:"registry"}]};
    def versions($a;$b): [graph($a),graph($b)] | check_versions;
    def release($v;$y): {name:"fixture",vers:$v,yanked:$y};
    def expect_failure(f;needle):
        (try (f | false) catch contains(needle)) |
        if . then "Rejected: \(needle)" else error("Expected failure: \(needle)") end;
    versions("1.2.9";"1.2.10"),
    versions("1.2.10-rc.2";"1.2.10-rc.11"),
    versions("1.2.10-rc.11";"1.2.10"),
    expect_failure(versions("0.0.2";"0.0.1");"0.0.2 -> 0.0.1"),
    expect_failure(versions("1.0.0";"1.0.0-rc.1");"1.0.0 -> 1.0.0-rc.1"),
    expect_failure(versions("1.0.0+1";"1.0.0+2");"does not increase SemVer precedence"),
    expect_failure(versions("1.1.1";"2.1.0");"reset lower components"),
    expect_failure([graph("1.0.0"),graph("1.0.1")] | registry_updates;"Cargo.lock update available"),
    ([release("1.0.0";false),release("1.1.0";true),release("2.0.0-alpha";false)] |
        check_latest("fixture";"1.0.0")),
    expect_failure([release("2.0.0";false)] | check_latest("fixture";"1.0.0");"latest stable 2.0.0"),
    expect_failure([{name:"sdl2",vers:"0.39.0",yanked:false}] | check_latest("sdl2";"0.38.1");"latest stable 0.39.0"),
    expect_failure([{name:"sdl2",vers:"0.39.1",yanked:false}] | check_latest("sdl2";"0.38.1");"latest stable 0.39.1"),
    expect_failure([] | check_latest("fixture";"1.0.0");"No stable registry releases")'
