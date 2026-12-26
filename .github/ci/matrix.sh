#!/usr/bin/env bash
set -euo pipefail

msrv=$(cargo metadata --locked --format-version 1 --no-deps | jq -er '
    [.packages[].rust_version] | unique |
    if length != 1 then error("Expected a shared rust-version") else .[0] end |
    if test("^[0-9]+\\.[0-9]+$") then . + ".0" else . end')

jq -cnr --arg msrv "$msrv" --arg event "${GITHUB_EVENT_NAME:-local}" --argjson packages "${1:-[]}" \
    --rawfile release .github/ci/release-packages.txt '
    def job($os; $rust; $features): {os:$os, rust:$rust, features:$features};
    ($release | split("\n") | map(select(. as $p | $packages | index($p)))) as $selected |
    {include: [
        job("ubuntu-latest"; "stable"; "all"),
        job("ubuntu-latest"; $msrv; "default"),
        if $event != "pull_request" then
            job("ubuntu-latest"; "stable"; "minimal"),
            job("macos-latest"; "stable"; "default"),
            job("windows-latest"; "stable"; "default")
        else empty end,
        if $selected | length > 0 then
            job("ubuntu-latest"; "stable"; "release"),
            job("macos-latest"; "stable"; "release"),
            job("windows-latest"; "stable"; "release")
        else empty end
    ]} | "matrix=\(tojson)", "release=\($selected | join(" "))"'
