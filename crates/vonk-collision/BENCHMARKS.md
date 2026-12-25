# vonk-collision benchmarks

Compile with `cargo check --locked -p vonk-collision --benches`.
The [query suite](benches/vonk-collision/query.rs) separates casts and contact
queries from conversion of already computed results. Filter by operation,
for example `Penetration/try_translation_vector` or `Query/shape_cast_vector/ball`.
`Ray2/at/CollisionRay` measures the collision trait. Geometry's `Ray2/at`
has a separate report for the inherent method.

For an explicitly requested comparison, use the same filter before and after the change:

```sh
cargo bench --locked -p vonk-collision --bench vonk-collision -- 'Query/shape_cast_vector/ball' --save-baseline before
cargo bench --locked -p vonk-collision --bench vonk-collision -- 'Query/shape_cast_vector/ball' --baseline before
```
