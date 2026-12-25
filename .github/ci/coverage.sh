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
    /^SF:/ { math = index($0, "crates/vonk-math/src/") }
    math && /^LF:/ { lines += $2 }
    math && /^LH:/ { hits += $2 }
    END {
        printf "vonk-math: %d of %d lines covered\n", hits, lines
        if (!lines || 100 * hits < 95 * lines) exit 1
    }
' target/coverage/lcov.info
cargo llvm-cov report "${filter[@]}" --show-missing-lines --fail-under-lines 95 |
    tee target/coverage/summary.txt
