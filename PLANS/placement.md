# Placement: construction previews

Follow the [parallel contract](README.md) in `crates/vonk-placement`.

1. Describe irregular footprints as signed cell offsets with quarter-turn rotation. Translate with checked arithmetic.
2. Produce a read-only preview of occupied cells and report bounds, duplicate cells, occupancy and caller-defined restrictions. Keep game state changes with the caller.
3. Test an asymmetric footprint at every rotation, an off-axis blocker, empty input, coordinate overflow and a rejected terrain restriction.
