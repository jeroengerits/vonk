# vonk-sandbox

This minimal binary checks that an application can depend on
[vonk-core](../vonk-core/README.md) alone. Its [manifest](Cargo.toml) shows
the dependency and its [entry point](src/main.rs) is intentionally empty.

## Check the build

Run from the workspace root:

```sh
cargo run --locked -p vonk-sandbox
```

Cargo builds and links the executable. A successful run exits immediately
without printing game output or opening a window.

For a working example, try the [core examples](../vonk-core/README.md#pick-a-build).
To create a playable project, use [vonk-console](../vonk-console/README.md).
