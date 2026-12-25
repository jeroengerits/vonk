# vonk-checksum

Incremental CRC-32C shared by event streams and serialized records. This
`no_std` crate has no runtime dependencies. It consumes bytes in the order
provided. Each format owns its byte order, length fields and checksum coverage.

```rust
use vonk_checksum::crc32c;

let prefix = crc32c(0, b"1234");
assert_eq!(crc32c(prefix, b"56789"), 0xe306_9283);
```

An empty slice preserves the previous checksum. Use CRC-32C to detect
accidental corruption. It provides no protection against deliberate changes.
