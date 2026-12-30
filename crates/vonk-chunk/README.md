# vonk-chunk

`ChunkMap<T>` partitions signed `(i32, i32)` world cells into square chunks.
Each loaded chunk owns one payload of your choice. The map uses only the Rust
standard library.

## Example

```rust
use vonk_chunk::ChunkMap;

let mut chunks = ChunkMap::new(4).expect("positive side length");
let (key, local) = chunks.locate((-1, 4));
assert_eq!(key, (-1, 1));
assert_eq!(local, (3, 0));

chunks.load(key, vec![local]);
chunks.get_mut(key).expect("loaded chunk").push((0, 0));
assert_eq!(chunks.drain_dirty(), [key]);
assert_eq!(chunks.get(key).unwrap().len(), 2);

chunks.unload(key);
assert_eq!(chunks.drain_dirty(), [key]);
assert!(chunks.get(key).is_none());
```

Keep a mesh cache keyed by chunk coordinates. After `drain_dirty`, look up each
key again before rebuilding: an unloaded chunk needs its old mesh removed.

## Coordinates and rebuilds

`new` returns `None` unless the side length in cells is positive. `locate`
uses Euclidean division on each axis: the quotient is the chunk coordinate
and the remainder is a local offset in `0..side`. Payload operations take
chunk keys directly. Looking up a cell never loads a chunk.

Loads, replacements, successful mutable borrows and successful unloads mark
the key dirty. Shared reads and missing lookups or unloads leave tracking
unchanged. Use `get_mut` even for payloads with interior mutability if the
change should trigger a rebuild.

`drain_dirty` clears the pending keys and returns them in ascending x then y
order. For each key, call `get` to rebuild from the latest payload or discard
cached data if the chunk is absent. Repeated edits, including an unload and
reload, produce one key per drain.

## Integration and checks

For `vonk_core::chunk`, enable `chunk` on `vonk-core`.

```sh
cargo test --locked -p vonk-chunk
```
