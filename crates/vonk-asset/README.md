# vonk-asset

## Package a scene

Declare direct dependencies explicitly. `pack` walks the selected root's
dependencies in lexical order, writes each reachable asset once after its
inputs and omits unrelated sources. Source order and dependency declaration
order have no effect on the bytes. Logical names are case-sensitive UTF-8;
use `/` between components and avoid empty components, `.` and `..`,
backslashes, colons and control characters.

```rust
use vonk_asset::{Package, Source, pack};
let inputs = [
    Source { name: "level", dependencies: &["tiles"], bytes: b"tiles" },
    Source { name: "tiles", dependencies: &[], bytes: &[4, 8] },
];
let bytes = pack("level", &inputs)?;
let package = Package::open(&bytes, 1024)?;
assert_eq!(package.entries()[0].name, "tiles");
assert_eq!(package.get("level").unwrap().dependencies, ["tiles"]);
# Ok::<(), vonk_asset::PackageError>(())
```

Bound the file read before calling `Package::open`. The limit includes
metadata and the checksum. Entries borrow payloads from the validated
buffer. Iterate in order to install typed importers in `Catalog`.
CRC-32C detects accidental corruption. Authenticate untrusted downloads
separately.

### VPAK version 1

All integers are little-endian. `VPAK`, version (`u16`) and record count
(`u16`) precede a sequence of manifest records with inline payloads.
Each holds a byte length (`u16`) and UTF-8 name, dependency count (`u16`),
that many zero-based earlier record indices (`u16`, sorted by dependency
name), payload length (`u32`) and raw bytes. The final record is the root.
A CRC-32C (`u32`, initial value zero) covers all preceding bytes. The
loader rejects unknown versions, duplicate names, orphan records,
forward references, unsorted or repeated edges and trailing bytes.

See the [runnable packaged scene](../vonk-core/README.md#packaged-scene).

## Compressed packages

`compress_package` validates a VPAK and wraps it in VPKZ v1. The envelope
contains `VPKZ`, a little-endian `u16` version, a little-endian `u64`
expanded byte count, a single level-six zlib stream and a little-endian
CRC-32C over all preceding bytes. The encoder version is pinned for
repeatable builds. Original VPAK files remain readable as before.

Limit the file read independently. `expand_package` checks integrity and
the expanded size limit before allocating the output. It requires exact
stream consumption and validates the inner package. Keep that buffer
alive while using `Package::open`. The limit covers the expanded bytes;
allow additional memory for the compressed file, index and imported assets.
See the [cooked gallery](../vonk-core/README.md#cooked-scene).

## Load and reload typed assets

For automatic reload, create `FileWatch::new(quiet, per_file_limit)` and
call `poll` with elapsed time and the same set of regular file paths each
scan. The initial scan establishes a baseline. Each scan reads file contents
synchronously and retains up to the limit per path. Choose a polling interval
that fits your files. Missing files and their return both count as changes.

When `poll` returns true, pass **all** watched `(name, path)` pairs to
`Catalog::reload_files`. This retries earlier failed edits alongside new
ones. The catalog checks the combined source budget, skips unchanged inputs
and rebuilds dependent entries once in installation order. A failed read or
import leaves the previous sources, links and values intact. Keep importers
free of external side effects. Keep polling after an error.

Use `Catalog` for imported resources. Store `Handle<T>::name()` in a scene
and construct the same typed handle when loading. Install dependencies
first. Each importer calls `Dependencies::get` for its inputs; reloads use
those reads to rebuild affected entries once in installation order. Keep
importers pure because external side effects cannot be rolled back.

```rust
use vonk_asset::{Catalog, Handle};
let mut catalog = Catalog::new(1024);
let text = Handle::<String>::new("title");
catalog.install(&text, b"Village".to_vec(), |bytes, _| {
    String::from_utf8(bytes.to_vec())
        .map_err(|e| vonk_asset::LoadError::Invalid(e.to_string()))
})?;
catalog.reload(&text, b"Harbor".to_vec())?;
assert_eq!(catalog.get(&text).map(String::as_str), Some("Harbor"));
# Ok::<(), vonk_asset::LoadError>(())
```

For file changes, supply a reader to `read_async`, then join the finished
worker and pass the bytes to `reload` between frames. Each read starts a
thread. Limit concurrent jobs and account for decoded and temporary memory
separately from the source budget.

## Store raw bytes

Keep named byte resources under one payload budget. Names are case-sensitive.
The limit covers the bytes you store, excluding keys and map overhead.

## Load a palette and mask

```rust
use vonk_asset::Assets;

let mut assets = Assets::new(4);
assets.insert("palette", &[32, 96, 255]).unwrap();
assets.load("mask", &[128][..]).unwrap();
assert!(assets.insert("extra", &[0]).is_err());
assert_eq!(assets.get("mask"), Some(&[128][..]));
```

`insert` copies a slice. `load` reads from a reader within the remaining
budget. A duplicate name, oversized payload or read failure leaves the
existing resources and budget intact.

Decode the retrieved bytes with a format-specific reader such as
[`Font::decode`](../vonk-text/README.md) before drawing.

## Integration and checks

For `vonk_core::asset`, enable `data` on `vonk-core`.

```sh
cargo test --locked -p vonk-asset
```
