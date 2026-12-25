# Binary record benchmarks

Run `cargo bench --locked -p vonk-serialization --bench vonk-serialization`.
Field cases start from a fresh cursor or empty writer; the first write includes
buffer allocation. Frame cases use 1 KiB of input, except `Frame/upgrade`,
which widens one legacy byte. The standalone
[checksum suite](../vonk-checksum/BENCHMARKS.md) owns `Frame/crc32c/1k`.
Compare identical workloads on an idle machine:

```sh
cargo bench --locked -p vonk-serialization --bench vonk-serialization -- 'Frame/encode' --save-baseline before
cargo bench --locked -p vonk-serialization --bench vonk-serialization -- 'Frame/encode' --baseline before
```
