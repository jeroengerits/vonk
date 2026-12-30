# Measuring iterator operations

The [Criterion target](benches/vonk-collection/main.rs) starts each case
with a fresh iterator over the same 256 integers. Multiplication by 37
modulo 71 produces repeated keys in a reproducible order. Input generation
stays outside the timed loop.

| Family | What the case includes |
|---|---|
| Grouping and indexing | Building the result, including allocations. `try_key_by` encounters a duplicate. |
| Selection | Consuming the prefix needed to decide the result. `sole` rejects the second item. |
| Uniqueness and sets | `count` consumes lazy results. Value comparisons use `32..96` on the right. Keyed comparisons use `32..64` modulo 48, leaving 16 absent and 32 shared keys. |
| Ranking | Selecting eight items. Repeated keys exercise ties. |

The [contract tests](src/lib.test.rs) use the [same sample](tests/support/sample.rs)
to check the order and identity of the returned values. Counts alone cannot
distinguish the first representative of a key from a later one.

From the workspace root, compile without taking measurements:

```sh
cargo check --locked -p vonk-collection --benches
```

For an explicitly requested measurement, use
`cargo bench --locked -p vonk-collection --bench vonk-collection -- CollectionExt/top_by`.
Change the filter to compare another operation. Keep the fixture, toolchain
and hardware fixed when comparing revisions.
