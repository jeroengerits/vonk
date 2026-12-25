# CRC-32C benchmark

Run `cargo bench --locked -p vonk-checksum --bench vonk-checksum`.
`Frame/crc32c/1k` retains the original serialization benchmark name and
1 KiB input for comparisons. It excludes allocation and framing.
