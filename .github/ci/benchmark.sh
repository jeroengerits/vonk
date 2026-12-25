#!/usr/bin/env bash
set -euo pipefail

base=$(git rev-parse --verify "${1:?supply a baseline revision}^{commit}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
git archive "$base" | tar -x -C "$dir"
mkdir -p target/comparison
results=$(mktemp -d "$PWD/target/comparison/run.XXXXXX")
measure() {
    local package=$1 filter=$2
    local revision source
    if [[ ${3:-} == new && ! -f "$dir/crates/vonk-$package/Cargo.toml" ]]; then
        echo "No baseline package for vonk-$package at $base"
        return
    fi
    mkdir -p "$results/base/$package"
    for revision in base head; do
        source=$PWD
        if [[ $revision == base ]]; then source=$dir; fi
        (
            cd "$source"
            CRITERION_HOME="$results/$revision/$package" \
                cargo bench --locked -p "vonk-$package" --bench "vonk-$package" -- \
                "^${filter}$" --warm-up-time 2 --measurement-time 5 --sample-size 60
        )
    done
}
measure checksum 'Frame/crc32c/1k' new
measure collection 'CollectionExt/group_by_key'
measure collision 'Penetration/translation'
measure config 'Settings/resolve' new
measure geometry 'Aabb2/from_points'
measure id 'HandlePool/allocate/reuse' new
measure math 'Matrix2/mul_matrix'
measure serialization 'Frame/encode/1k' new
measure spatial 'Bvh/ray_candidates/2d_sparse'
measure string 'str/natural_cmp'
measure time 'FixedStep/advance/frame' new
bash .github/ci/compare.sh "$results" | tee "$results/changes.txt"
