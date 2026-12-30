# vonk-board

Check piece footprints and compact rows on a row-major board. Coordinates
start at the top left: `(x, y)` addresses `rows[y][x]`.

## Clear a completed line

```rust
use vonk_board::{compact_rows, fits};

let mut rows = [[1, 0], [1, 1], [0, 1]];
assert!(fits(&rows, [(1, 0)], &0));
assert!(!fits(&rows, [(-1, 0)], &0));
compact_rows(&mut rows, [0, 0], |row| row.iter().all(|&cell| cell != 0));
assert_eq!(rows, [[0, 0], [1, 0], [0, 1]]);
```

`fits` checks every cell before you place a piece. `compact_rows` keeps
surviving rows in order and fills the top with the supplied empty row.
Its removal and adjacency counts describe the original board.

`neighbors` visits left, right, up and down, skipping out-of-bounds cells.
[Pathfinding](../vonk-pathfinding/README.md) uses that order to break ties.

## Integration and checks

For `vonk_core::board`, enable `rules` on `vonk-core`.

```sh
cargo test --locked -p vonk-board
```
