# vonk-id

Use `Id<T>` for a stable name in a saved world and `Handle<T>` for a
recyclable slot in a live object store. Choose a marker type for each kind of
object. The allocators own only their counters and slot metadata.

## Resolve a delayed contact

Give the spatial index the ID's raw `u64` key. Keep the corresponding handle
in the world. Check the generation before applying a contact that may have
outlived its original body.

```rust
use std::collections::BTreeMap;
use vonk_id::{HandlePool, IdGenerator};

# fn main() -> Result<(), &'static str> {
struct Body;
let mut ids = IdGenerator::<Body>::default();
let mut pool = HandlePool::<Body>::default();
let body = ids.issue().ok_or("ID space exhausted")?;
let original = pool.allocate().ok_or("slot space exhausted")?;
let by_key = BTreeMap::from([(body.get(), original)]);
let pending_contact = by_key[&body.get()];

assert!(pool.release(original));
let replacement = pool.allocate().ok_or("slot space exhausted")?;
assert_eq!(pending_contact.slot(), replacement.slot());
assert!(!pool.contains(pending_contact));
assert!(pool.contains(replacement));
# Ok(())
# }
```

`Id::new` rejects zero. Issuance starts at one, includes `u64::MAX` once,
then returns `None`. Slots start at zero. Each release makes the slot next
in line for reuse with an incremented generation. Releasing generation
`u32::MAX` retires the slot permanently.

Store a durable ID in a save or delayed message. Resolve it to a live handle in
the destination world before applying the command, even when the slot number
looks familiar.

## Save and restore

Persist `IdGenerator::snapshot()` (next raw ID or `None` for exhaustion),
`HandlePool::snapshot()` (slot states and the ordered free list), and the
objects and their mappings at the same tick. Store handles using `slot()`
and `generation()`. `Handle::from_parts` checks the representation; use
`contains` to check liveness.

Bound input lengths before decoding snapshots. Build both allocators with
`from_snapshot`, verify that the stream, kind, cursor and live mappings agree
with the saved objects, then swap in the whole world. `HandlePool::restore`
also supports replacing a single pool and leaves it unchanged on validation
failure.

Each stream owns its own generator and pool per kind. Equal values can occur
in independent worlds and across a rollback. A restored branch can reissue a
discarded future's exact handle. Clear pending external work on rollback or
check an application-owned timeline identifier before accepting it.

Run `cargo run --locked -p vonk-id --example identity` for a checkpoint and
replay with a delayed contact.

## Integration and checks

For `vonk_core::id`, enable `simulation` or `foundation` on `vonk-core`.

```sh
cargo test --locked -p vonk-id
```
