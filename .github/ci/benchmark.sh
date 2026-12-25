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
measure collection 'CollectionExt/group_by_key'
measure collision 'Penetration/translation'
measure geometry 'Aabb3/from_points'
measure math 'Matrix4/mul_matrix'
measure spatial 'Bvh/ray_candidates/3d_sparse'
measure string 'str/natural_cmp'
bash .github/ci/compare.sh "$results" | tee "$results/changes.txt"
