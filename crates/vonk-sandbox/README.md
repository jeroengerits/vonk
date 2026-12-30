# vonk-sandbox

This minimal binary checks that an application can depend on
[vonk-core](../vonk-core/README.md) alone. Its [manifest](Cargo.toml) shows
the dependency and its [entry point](src/main.rs) is intentionally empty.

## Check the build

Run from the workspace root:

```sh
cargo check --locked -p vonk-sandbox
cargo run --locked -p vonk-sandbox
```

Use `check` to verify the dependency in isolation. Use `run` to build and
link the executable. A successful run exits immediately
without printing game output or opening a window.

For a working example, try the [core examples](../vonk-core/README.md#pick-a-build).
To create a playable project, use [vonk-console](../vonk-console/README.md).
