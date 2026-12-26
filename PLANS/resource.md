# Resource: typed quantities

Follow the [parallel contract](README.md) in `crates/vonk-resource`.

1. Associate resource kinds with integer quantities in declared base units. Define capacity and availability queries.
2. Support checked production, consumption and atomic multi-resource conversion. Account for repeated inputs and outputs of the same kind.
3. Test exact exhaustion, insufficient supply, full capacity, arithmetic overflow and rollback when the last output fails.
