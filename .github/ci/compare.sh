#!/usr/bin/env bash
set -euo pipefail

root=${1:?expected a directory with base and head measurements}
failed=0
packages=(collection collision geometry math spatial string)
for package in checksum config id serialization time; do
    if [[ -d "$root/base/$package" || -d "$root/head/$package" ]]; then
        packages+=("$package")
    fi
done
for package in "${packages[@]}"; do
    files=$(find "$root/base/$package" -path '*/new/estimates.json' -type f)
    if [[ -z $files ]]; then
        echo "Missing baseline for $package" >&2
        exit 1
    fi
    while IFS= read -r file; do
        relative=${file#"$root/base/"}
        current="$root/head/$relative"
        jq -ers --arg name "${relative%/new/estimates.json}" '
            if length != 2 then error("Expected two measurements") else . end |
            map(.median | [.confidence_interval.lower_bound, .point_estimate,
                .confidence_interval.upper_bound]) |
            if all(.[]; all(.[]; type == "number" and . > 0) and .[0] <= .[1] and .[1] <= .[2])
            then . else error("Invalid estimates for \($name)") end |
            ((.[1][1] / .[0][1] - 1) * 1000 | round / 10) as $delta |
            "\($name): \($delta)% median change",
            if .[1][0] > (.[0][2] * 1.10) then "REGRESSION: \($name)" else empty end
        ' "$file" "$current" > "$root/result.txt"
        cat "$root/result.txt"
        if grep -q '^REGRESSION:' "$root/result.txt"; then failed=1; fi
    done <<<"$files"
done
exit "$failed"
