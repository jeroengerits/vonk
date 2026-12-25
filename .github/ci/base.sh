#!/usr/bin/env bash
set -euo pipefail

if [[ -n ${BASE_SHA:-} && ! $BASE_SHA =~ ^0+$ ]]; then
    git rev-parse --verify "${BASE_SHA}^{commit}"
elif git rev-parse --verify --quiet HEAD^ >/dev/null; then
    if ! git describe --tags --match 'v[0-9]*' --abbrev=0 HEAD^ 2>/dev/null; then
        git rev-parse HEAD^
    fi
else
    echo "Initial commit: no earlier revision to compare." >&2
fi
