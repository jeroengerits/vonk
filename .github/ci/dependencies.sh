#!/usr/bin/env bash
set -euo pipefail

cargo deny --locked --workspace --all-features check advisories bans sources
cargo machete
cargo metadata --locked --format-version 1 --all-features | jq -e '
    .workspace_members as $members |
    [.packages[] | select(.id as $id | $members | index($id) == null) |
        select(.license as $license | [
            "Apache-2.0", "MIT", "MIT OR Apache-2.0", "Apache-2.0 OR MIT",
            "MIT/Apache-2.0", "Unlicense OR MIT", "Unlicense/MIT",
            "Apache-2.0/MIT", "0BSD OR MIT OR Apache-2.0", "BSD-3-Clause OR Apache-2.0",
            "Zlib OR Apache-2.0 OR MIT", "MIT OR Apache-2.0 OR Zlib", "MIT OR Zlib OR Apache-2.0",
            "Apache-2.0 OR MIT OR Zlib",
            "ISC", "CC0-1.0",
            "Zlib", "MIT AND Zlib", "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
            "MIT OR Apache-2.0 OR LGPL-2.1-or-later", "Apache-2.0 OR GPL-2.0-only",
            "BSD-2-Clause OR Apache-2.0 OR MIT", "(MIT OR Apache-2.0) AND Unicode-3.0"
        ] | index($license) == null) | {name,version,license}] |
    if length > 0 then error("Review dependency licenses: \(.)")
    else "All dependency license expressions approved" end'
