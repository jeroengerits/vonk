# vonk-collection benchmarks

Compile the Criterion suite with `cargo check --locked -p vonk-collection --benches`.
Each `CollectionExt/<method>` case uses a range of 1,024 integers. The
grouping cases distribute items across 32 keys. Set inputs overlap by half.
Ranking selects 16 entries from a permutation. Lazy adapters are consumed
with `count`, and selection includes early exits. Range iterators can skip
directly to an index, so threshold timings apply to this input type.

When a measurement run is explicitly requested, use a filter such as:

```sh
cargo bench --locked -p vonk-collection --bench vonk-collection -- 'CollectionExt/top_by' --save-baseline before
cargo bench --locked -p vonk-collection --bench vonk-collection -- 'CollectionExt/top_by' --baseline before
```
