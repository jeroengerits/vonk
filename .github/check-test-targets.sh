#!/usr/bin/env bash
set -euo pipefail

registered=$(cargo metadata --locked --format-version 1 --no-deps |
    jq -r '.packages[] | .manifest_path as $manifest | .targets[] | select(.kind == ["test"]) |
        "\($manifest) \(.name) \(.src_path)"' | sort)

expected_targets() {
    for test_file in "$PWD"/crates/vonk-event/tests/*.rs; do
        [[ -f "$test_file" ]] || continue
        name=${test_file##*/}
        echo "$PWD/crates/vonk-event/Cargo.toml ${name%.rs} $test_file"
    done
    for source in "$PWD"/crates/*/src/*.rs "$PWD"/games/*/src/*.rs; do
        case "$source" in
            */vonk-sandbox/src/main.rs|*.test.rs) continue ;;
        esac
        package=${source%/src/*}
        module=${source##*/}
        test_file=${source%.rs}.test.rs
        if [[ ! -f "$test_file" ]]; then
            echo "Missing sibling: $test_file" >&2
            exit 1
        fi
        echo "$package/Cargo.toml ${module%.rs} $test_file"
    done
}

expected=$(expected_targets | sort)

for test_file in "$PWD"/crates/*/src/*.test.rs "$PWD"/games/*/src/*.test.rs; do
    if [[ ! -f "${test_file%.test.rs}.rs" ]]; then
        echo "Test without source module: $test_file" >&2
        exit 1
    fi
done

diff -u <(echo "$expected") <(echo "$registered")
