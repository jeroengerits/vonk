# Chunk: sparse world partition

Follow the [parallel contract](README.md) in `crates/vonk-chunk`.

1. Map signed 2D cells to chunk keys and local offsets by Euclidean division with a positive side length.
2. Store generic loaded payloads, support lookup, replacement and unloading, and track changed chunks for incremental rebuilds in deterministic order.
3. Test negative seams, exact multiples, zero size, unloaded access, repeated edits, removal and draining changes twice.
4. Coalesce unload and reload of a key before draining into one dirty key.
