#!/usr/bin/env bash
set -euo pipefail

msrv=$(cargo metadata --locked --format-version 1 --no-deps | jq -er '
    [.packages[].rust_version] | unique |
    if length != 1 then error("Expected a shared rust-version") else .[0] end |
    if test("^[0-9]+\\.[0-9]+$") then . + ".0" else . end')

jq -cnr --arg msrv "$msrv" --arg event "${GITHUB_EVENT_NAME:-local}" --argjson packages "${1:-[]}" '
    def job($os; $rust; $features): {os:$os, rust:$rust, features:$features};
    {include: [
        job("ubuntu-latest"; "stable"; "all"),
        job("ubuntu-latest"; $msrv; "default"),
        if $event != "pull_request" then
            job("ubuntu-latest"; "stable"; "minimal"),
            job("macos-latest"; "stable"; "default"),
            job("windows-latest"; "stable"; "default")
        elif $packages | index("vonk-math") then
            job("macos-latest"; "stable"; "math-release"),
            job("windows-latest"; "stable"; "math-release")
        else empty end
    ]} | "matrix=\(tojson)"'
