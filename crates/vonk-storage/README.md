# vonk-storage

Store small records in an application-owned directory. `directory` creates
the configured location or a home-relative fallback. Give each game its own
directory and each save slot its own path.

## Initialize a slot once

```rust
use std::{io, path::Path};
use vonk_storage::{read, update};

fn initialize(path: &Path) -> io::Result<()> {
    update(path, || {
        match read(path, 1024)? {
            Some(_) => Ok(None),
            None => Ok(Some(vec![0; 8])),
        }
    })
}

let dir = tempfile::tempdir()?;
let slot = dir.path().join("slot");
initialize(&slot)?;
assert_eq!(read(&slot, 1024)?, Some(vec![0; 8]));
update(&slot, || Ok(Some(vec![42])))?;
initialize(&slot)?;
assert_eq!(read(&slot, 1024)?, Some(vec![42]));
# Ok::<(), io::Error>(())
```

The example uses the `tempfile` development dependency for an isolated slot.
Read the current value inside the `update` closure so the lock covers the
decision and replacement. `read` returns `None` for a missing file and an
error for an oversized file. Returning `None` from the closure skips the write.

The sibling lock is nonblocking. Handle contention and reserve the `.lock`
and `.tmp.0` through `.tmp.127` suffixes. For versioned payloads, see
[vonk-serialization](../vonk-serialization/README.md).

## Integration and checks

For `vonk_core::storage`, enable `data` on `vonk-core`.

```sh
cargo test --locked -p vonk-storage
```
