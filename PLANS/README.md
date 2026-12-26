# Parallel implementation of 15 simulation foundations

Each linked plan owns `crates/vonk-<name>/` exclusively. Run all columns and rows concurrently after registering the packages. None requires another new crate to build. Use existing `vonk-math` for points, vectors and transforms where specified; otherwise use standard Rust. Use zero-based `usize` node indices and `u64` costs or capacities for network interchange. A graph snapshot can feed routing and flow without requiring either algorithm to own the topology.

| World | Infrastructure | Interaction and simulation |
|---|---|---|
| [Graph](graph.md) | [Network](network.md) | [Placement](placement.md) |
| [Spline](spline.md) | [Routing](routing.md) | [Snap](snap.md) |
| [Noise](noise.md) | [Flow](flow.md) | [Camera](camera.md) |
| [Terrain](terrain.md) | [Region](region.md) | [Resource](resource.md) |
| [Chunk](chunk.md) | [Field](field.md) | [Ledger](ledger.md) |

## Shared work, owned by the integrator

1. Register package manifests, library, test and bench targets, workspace dependencies and `Cargo.lock` once. Preserve default features and existing paths. The integrator exposes each module via an optional `vonk-core` feature of the same name and includes them in `full`.
2. Each owner implements `src/lib.rs`, sibling `src/lib.test.rs`, README with a runnable example, Unreleased changelog and Criterion coverage for each public operation. Document units, invalid input, ordering and mutation guarantees. Test with `cargo test --locked -p vonk-<name> --test lib` then the complete package. Compile benchmarks only.
3. Join the work in a core consumer test. Check minimal features independently, update the package index, imports, release selection and maintenance guidance. Run test registration, formatting, workspace checks, lint, tests, doctests and strict docs. Keep game policy, assets, storage and desktop I/O outside these libraries.

## Interchange tests

The integrator maps live junctions to dense indices, routes over directed parallel roads, changes restrictions and checks the new route. A directed edge is identified by its source and zero-based outgoing insertion ordinal. Graph preserves parallel edges in insertion order. Flatten by source then ordinal for flow, supplying capacities independently of travel cost. Rebuild the mapping and change revision after edits. Use signed `(i32, i32)` cells for placement and chunks.
