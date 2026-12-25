# vonk-config benchmarks

Compile the [Criterion suite](benches/vonk-config/main.rs) with
`cargo clippy --locked -p vonk-config --all-targets -- -D warnings`.

| Benchmark | Timed work |
|---|---|
| `Settings/apply` | Parse a health value on a fresh candidate. Reset is outside timing. |
| `Settings/validate` | Check a resolved health value. |
| `Settings/resolve` | Resolve one supplied entry and one override. |
| `Settings/from_env` | Filter an unrelated name and resolve a matching override. |
| `Settings/from_process` | Read the process environment and resolve supplied health. |

Use the same host environment for both runs. Leave `VONK_CONFIG_BENCH_`
variables unset so the process case measures a scan without matching entries.
When explicitly requested, compare an operation using the same filter:

```sh
cargo bench --locked -p vonk-config --bench vonk-config -- 'Settings/resolve' --save-baseline before
cargo bench --locked -p vonk-config --bench vonk-config -- 'Settings/resolve' --baseline before
```
