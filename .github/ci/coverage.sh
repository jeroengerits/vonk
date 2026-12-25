#!/usr/bin/env bash
set -euo pipefail

mkdir -p target/coverage
export CARGO_LLVM_COV_TARGET_DIR
CARGO_LLVM_COV_TARGET_DIR=$(mktemp -d "$PWD/target/coverage-build.XXXXXX")
trap 'rm -rf "$CARGO_LLVM_COV_TARGET_DIR"' EXIT
cargo llvm-cov --locked --workspace --lib --bins --tests --all-features --no-report
filter=(--ignore-filename-regex '\.test\.rs$')
cargo llvm-cov report "${filter[@]}" --lcov --output-path target/coverage/lcov.info
awk -F: '
    NR == FNR { required[$0] = 1; next }
    /^SF:/ {
        package = $0
        sub(/^.*crates\//, "", package)
        split(package, parts, "/")
        package = parts[2] == "src" ? parts[1] : ""
    }
    package in required && /^LF:/ { lines[package] += $2 }
    package in required && /^LH:/ { hits[package] += $2 }
    END {
        for (name in required) {
            printf "%s: %d of %d lines covered\n", name, hits[name], lines[name]
            if (!lines[name] || 100 * hits[name] < 95 * lines[name]) failed = 1
        }
        exit failed
    }
' .github/ci/release-packages.txt target/coverage/lcov.info
cargo llvm-cov report "${filter[@]}" --show-missing-lines --fail-under-lines 95 |
    tee target/coverage/summary.txt
