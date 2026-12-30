# vonk-serialization

Use a distinct tag for each kind of application record. Define field order
explicitly and keep format changes separate from changes to the game schema.
For incremental checksums, import `vonk_checksum::crc32c` directly.

```rust
use vonk_serialization::{Decoder, Encoder, Error, decode, encode};

let mut save = Encoder::new(64);
save.u64(120)?;
save.bytes(b"checkpoint")?;
let bytes = encode(*b"DEMO", 1, &save.finish(), 64)?;
let payload = decode(&bytes, *b"DEMO", 64)?.upgrade(1, &[], 64)?;
let mut fields = Decoder::new(&payload);
assert_eq!(fields.u64()?, 120);
assert_eq!(fields.bytes(16)?, b"checkpoint");
fields.finish()?;
# Ok::<(), Error>(())
```

Format 1 is `tag[4] | format:u16 | schema:u16 | size:u32 | payload[size] |
crc32c:u32`. Integers are little endian. Schema zero is reserved. The checksum
covers every byte before the trailer, including the tag and lengths. It detects
accidental corruption only. Decoding borrows the input. Call `upgrade` even
when no migration is available to reject unknown schemas. Each migration must
consume its entire input and use the bounded output writer. Validate the final
state privately before installing it. A byte quota does not bound application
callbacks or the memory used to read the original file.

Check the record tag and version before interpreting payload fields. After
migration, validate the decoded game state before replacing the active session.

## Integration and checks

For `vonk_core::serialization`, enable `data` on `vonk-core`.

```sh
cargo test --locked -p vonk-serialization
```
