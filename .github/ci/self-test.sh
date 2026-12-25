#!/usr/bin/env bash
set -euo pipefail

bash .github/ci/windows-test.sh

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
games=(emberfall lantern ricochet starbounder)
for game in "${games[@]}"; do
    check_scope "[\"$game\"]" "games/$game/src/main.rs"
done
engine() {
    jq -cn --args '$ARGS.positional | sort' "${games[@]}" vonk-core vonk-sandbox "${@/#/vonk-}"
}
check_scope "$(engine checksum debug ecs event score serialization session)" crates/vonk-checksum/src/lib.rs
check_scope "$(engine collision debug ecs geometry math spatial)" crates/vonk-math/src/vectors.rs
check_scope "$(engine collision debug ecs spatial)" crates/vonk-spatial/src/bvh.rs
check_scope "$(engine)" crates/vonk-core/src/lib.rs
check_scope "$(engine collection string)" crates/vonk-string/src/words.rs crates/vonk-collection/src/lib.rs
check_scope "$(engine app time)" crates/vonk-time/src/fixed.rs
check_scope "$(engine debug ecs render runtime text window)" crates/vonk-render/src/lib.rs
check_scope "$(engine animation debug ecs render runtime text window)" crates/vonk-animation/src/lib.rs
check_scope "$(engine input runtime window)" crates/vonk-input/src/lib.rs
check_scope "$(engine window runtime)" crates/vonk-window/src/lib.rs
check_scope "$(engine board pathfinding)" crates/vonk-board/src/lib.rs
check_scope "$(engine debug ecs event session)" crates/vonk-event/src/lib.rs
for crate in storage serialization; do
    check_scope "$(engine "$crate" score)" "crates/vonk-$crate/src/lib.rs"
done
for crate in text session; do
    check_scope "$(engine "$crate" debug ecs)" "crates/vonk-$crate/src/lib.rs"
done
for crate in debug id random; do
    check_scope "$(engine "$crate" ecs)" "crates/vonk-$crate/src/lib.rs"
done
for crate in config app asset audio ecs state ui particle pathfinding runtime score; do
    check_scope "$(engine "$crate")" "crates/vonk-$crate/src/lib.rs"
done
check_scope "$all" crates/removed/src/lib.rs
check_scope "$all" crates/vonk-string/src/lib.rs Cargo.lock
echo "Package selection: direct, transitive, dev, binary, removed and global changes passed."

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
estimate() {
    jq -n --argjson n "$1" '{median:{point_estimate:$n,
        confidence_interval:{lower_bound:($n-1),upper_bound:($n+1)}}}'
}
for package in checksum collection collision config geometry id math serialization spatial string time; do
    mkdir -p "$dir"/{base,head}/"$package"/case/new
    estimate 100 > "$dir/base/$package/case/new/estimates.json"
    estimate 110 > "$dir/head/$package/case/new/estimates.json"
done
bash .github/ci/compare.sh "$dir" >/dev/null
sample="$dir/head/checksum/case/new/estimates.json"
estimate 130 > "$sample"
if bash .github/ci/compare.sh "$dir" > "$dir/log"; then exit 1; fi
grep -q 'REGRESSION: checksum/case' "$dir/log"
rm "$sample"
if bash .github/ci/compare.sh "$dir" >/dev/null 2>&1; then exit 1; fi
echo "Synthetic Criterion reports: tolerance, regression and missing data passed."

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
    expect_failure([] | check_latest("fixture";"1.0.0");"No stable registry releases")'
