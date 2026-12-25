#!/usr/bin/env bash
set -euo pipefail

bash .github/ci/windows-test.sh

scope() {
    printf '%s\0' "$@" | bash .github/ci/scope.sh --stdin
}
all=$(bash .github/ci/scope.sh)
[[ $(scope games/emberfall/src/main.rs) == '["emberfall"]' ]]
[[ $(scope games/lantern/src/main.rs) == '["lantern"]' ]]
engine() {
    jq -cn --args '["emberfall", "lantern", "vonk-core", "vonk-sandbox", ($ARGS.positional[] | "vonk-" + .)] | sort' "$@"
}
[[ $(scope crates/vonk-checksum/src/lib.rs) == "$(engine checksum event score serialization session)" ]]
[[ $(scope crates/vonk-math/src/vectors.rs) == "$(engine collision geometry math spatial)" ]]
[[ $(scope crates/vonk-spatial/src/bvh.rs) == "$(engine spatial)" ]]
[[ $(scope crates/vonk-core/src/lib.rs) == "$(engine)" ]]
[[ $(scope crates/vonk-string/src/words.rs crates/vonk-collection/src/lib.rs) == "$(engine collection string)" ]]
[[ $(scope crates/vonk-time/src/fixed.rs) == "$(engine app time)" ]]
[[ $(scope crates/vonk-render/src/lib.rs) == "$(engine render text)" ]]
[[ $(scope crates/vonk-input/src/lib.rs) == "$(engine input runtime window)" ]]
[[ $(scope crates/vonk-window/src/lib.rs) == "$(engine window runtime)" ]]
[[ $(scope crates/vonk-board/src/lib.rs) == "$(engine board pathfinding)" ]]
[[ $(scope crates/vonk-event/src/lib.rs) == "$(engine event session)" ]]
for crate in storage serialization; do
    [[ $(scope "crates/vonk-$crate/src/lib.rs") == "$(engine "$crate" score)" ]]
done
for crate in config id app asset audio random state text ui animation particle pathfinding runtime score session; do
    [[ $(scope "crates/vonk-$crate/src/lib.rs") == "$(engine "$crate")" ]]
done
[[ $(scope crates/removed/src/lib.rs) == "$all" ]]
[[ $(scope crates/vonk-string/src/lib.rs Cargo.lock) == "$all" ]]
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
