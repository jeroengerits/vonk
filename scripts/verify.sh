#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

usage() {
    echo "Usage: bash scripts/verify.sh [--dry-run] [--changed | --package NAME [--test TARGET] | --consumers NAME | --workspace | --release] [--features LIST]" >&2
    exit 2
}

mode='' package='' target='' features='' dry=no
while (($#)); do
    case "$1" in
        --dry-run) dry=yes ;;
        --changed|--workspace|--release) [[ -z $mode ]] || usage; mode=$1 ;;
        --package|--consumers)
            [[ -z $mode && $# -ge 2 ]] || usage
            mode=$1 package=$2
            shift ;;
        --test|--features)
            [[ $# -ge 2 && $2 =~ ^[a-zA-Z0-9_][a-zA-Z0-9_,.-]*$ ]] || usage
            if [[ $1 == --test ]]; then target=$2; else features=$2; fi
            shift ;;
        *) usage ;;
    esac
    shift
done
mode=${mode:---changed}
[[ -z $target || $mode == --package ]] || usage
[[ -z $features || $mode == --package || $mode == --consumers ]] || usage

run() {
    printf '%q ' "$@"
    printf '\n'
    if [[ $dry == no ]]; then "$@"; fi
}

metadata=$(cargo metadata --locked --format-version 1 --no-deps)
check_package() {
    local name=$1
    run cargo test --locked -p "$name"
    if [[ $name == vonk-recording && $mode == --package ]]; then
        run cargo test --locked -p "$name" --features sqlite
    fi
    if [[ -n $features && $name == "$package" ]]; then
        run cargo test --locked -p "$name" --no-default-features
        run cargo test --locked -p "$name" --no-default-features --features "$features"
        run cargo test --locked -p "$name" --all-features
    fi
}

case "$mode" in
    --package|--consumers)
        [[ $package =~ ^[a-zA-Z0-9_-]+$ ]] || usage
        manifest=$(jq -er --arg name "$package" '.packages[] | select(.name==$name) | .manifest_path' <<<"$metadata") || usage
        if [[ -n $target ]]; then
            if [[ -n $features ]]; then
                run cargo test --locked -p "$package" --test "$target" --no-default-features --features "$features"
            else
                run cargo test --locked -p "$package" --test "$target"
            fi
            exit 0
        fi
        check_package "$package"
        if [[ $mode == --package ]]; then exit 0; fi
        scope=$(printf '%s\0' "${manifest#"$PWD/"}" | bash .github/ci/scope.sh --stdin)
        ;;
    --changed)
        files=$(mktemp)
        trap 'rm -f "$files"' EXIT
        git diff --no-renames --name-only -z HEAD > "$files"
        git ls-files --others --exclude-standard -z >> "$files"
        if [[ ! -s $files ]]; then echo "No local changes."; exit 0; fi
        packages_only=yes
        while IFS= read -r -d '' path; do
            case "$path" in
                crates/*/*|games/*/*) ;;
                *) packages_only=no; break ;;
            esac
        done < "$files"
        if [[ $packages_only == yes ]]; then
            scope=$(bash .github/ci/scope.sh --stdin < "$files")
        else
            echo "Workspace paths changed; using workspace checks."
            scope='[]'
        fi
        ;;
    *) scope='[]' ;;
esac

names=$(jq -er 'if length>0 then .[] else "" end' <<<"$scope")
if [[ -n $names ]]; then
    while IFS= read -r name; do
        if [[ $name != "$package" ]]; then check_package "$name"; fi
    done <<<"$names"
fi

if [[ $mode == --release ]]; then
    run bash .github/ci/quality.sh
    run bash .github/ci/dependencies.sh
else
    run cargo fmt --all -- --check
    run bash .github/check-test-targets.sh
    run bash .github/ci/architecture.sh
fi
if [[ $mode == --workspace || $mode == --release || $scope == '[]' || $names == *vonk-recording* ]]; then
    run cargo test --locked -p vonk-recording --features sqlite
fi
run cargo xcheck
run cargo xlint
run cargo xtest
run cargo xdoctest
run env 'RUSTDOCFLAGS=-D warnings -D missing_docs' cargo xdocs
