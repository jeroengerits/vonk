#!/usr/bin/env bash
set -euo pipefail

msrv=$(cargo metadata --locked --format-version 1 --no-deps | jq -er '
    [.packages[].rust_version] | unique |
    if length != 1 then error("Expected a shared rust-version") else .[0] end |
    if test("^[0-9]+\\.[0-9]+$") then . + ".0" else . end')

echo "msrv=$msrv"
jq -nr --argjson packages "${1:?supply selected packages}" \
    --rawfile release .github/ci/release-packages.txt '
    $release | split("\n") | map(select(. as $p | $packages | index($p))) |
    "release=\(join(" "))"'
