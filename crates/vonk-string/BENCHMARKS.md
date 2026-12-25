# vonk-string benchmarks

Compile with `cargo check --locked -p vonk-string --benches`.
The [suite](benches/vonk-string/main.rs) uses `str/operation` names.
Keep the input text and bindings fixed when comparing label formatting.

For an explicitly requested comparison, use the same filter before and after the change:

```sh
cargo bench --locked -p vonk-string --bench vonk-string -- 'str/format_named' --save-baseline before
cargo bench --locked -p vonk-string --bench vonk-string -- 'str/format_named' --baseline before
```
