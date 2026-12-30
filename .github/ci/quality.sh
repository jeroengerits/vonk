#!/usr/bin/env bash
set -euo pipefail

cargo fmt --all -- --check
bash .github/check-test-targets.sh
bash .github/ci/architecture.sh
CARGO_BUILD_WARNINGS=deny cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --workspace --all-features --lib --no-deps
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --bins --no-deps
