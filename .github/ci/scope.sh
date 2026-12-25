#!/usr/bin/env bash
set -euo pipefail

metadata=$(cargo metadata --locked --format-version 1 --no-deps)
packages=$(jq -r '.packages[].name' <<<"$metadata" | tr -d '\r')
changed=()
if [[ -n ${1:-} ]]; then
    files=$(mktemp)
    trap 'rm -f "$files"' EXIT
    if [[ $1 == --stdin ]]; then
        cat > "$files"
    else
        git diff --no-renames --name-only -z "$1" HEAD > "$files"
    fi
    while IFS= read -r -d '' path; do
        case "$path" in
            crates/*/*|games/*/*)
                name=${path#*/}
                name=${name%%/*}
                if grep -Fxq -- "$name" <<<"$packages"; then
                    changed+=("$name")
                    continue
                fi
                ;;
        esac
        changed=()
        break
    done < "$files"
fi

if ((${#changed[@]})); then
    packages=$(jq -r --args '
        .packages as $all |
        def expand:
            . as $known |
            (. + [$all[] | select(any(.dependencies[]; .path and
                (.name as $dep | $known | index($dep)))) | .name] | unique) |
            if . == $known then . else expand end;
        $ARGS.positional | expand[]' "${changed[@]}" <<<"$metadata" | tr -d '\r')
fi
printf '%s\n' "$packages" | jq -Rsc 'split("\n") | map(select(length > 0)) | sort' | tr -d '\r'
