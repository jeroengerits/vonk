#!/usr/bin/env bash
set -euo pipefail

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
export CALLS="$dir/calls"
cat > "$dir/jq" <<'EOF'
#!/usr/bin/env bash
set -eo pipefail
"$REAL_JQ" "$@" | awk '{sub(/\r$/, ""); printf "%s\r\n", $0}'
EOF
cat > "$dir/cargo" <<'EOF'
#!/usr/bin/env bash
set -eu
if [[ $1 == metadata ]]; then
    printf '%s\r\n' '{"packages":[
        {"name":"demo","dependencies":[],"targets":[{"kind":["lib"]},
            {"kind":["example"],"name":"first"},{"kind":["example"],"name":"second","required-features":["ecs","debug"]}]},
        {"name":"app","dependencies":[{"name":"demo","path":"C:\\demo"}],"targets":[{"kind":["bin"]}]},
        {"name":"other","dependencies":[],"targets":[{"kind":["lib"]}]}
    ]}'
    exit 0
fi
printf '%s\n' "$*" >> "$CALLS"
EOF
chmod +x "$dir/jq" "$dir/cargo"
REAL_JQ=$(command -v jq)
export REAL_JQ
export PATH="$dir:$PATH"
PACKAGES=$(printf 'crates/demo/src/lib.rs\0' | bash .github/ci/scope.sh --stdin)
export PACKAGES
if [[ $PACKAGES != '["app","demo"]' ]]; then
    printf 'Incorrect CRLF selection: %q\n' "$PACKAGES" >&2
    exit 1
fi
bash .github/ci/rust.sh default
diff -u - "$CALLS" <<'EOF'
build --locked -p app -p demo
test --locked -p app -p demo --bins --tests
test --locked -p demo --doc
check --locked -p app -p demo --examples
run --locked -p demo --example first
run --locked -p demo --example second --features ecs,debug
EOF
echo "CRLF: reverse dependency selection, library doctests and both example commands passed."
