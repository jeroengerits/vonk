# vonk-score

Rank a result against earlier attempts or store a personal best. Use
`Order::Highest` for points and `Order::Lowest` for times or move counts.

```rust
use vonk_score::{Order, rank};

let turns = [8, 8, 12];
assert_eq!(rank(&turns, Order::Lowest, 8), 1);
assert_eq!(rank(&turns, Order::Lowest, 10), 3);
```

Equal results share a place. Two better results make the next place third.

## Save a record

The default `persistence` feature provides `load` and `record`. Choose a
game-specific path and four-byte tag. `record` locks the file update and
writes only a first result or a strict improvement. Propagate errors when
an existing record is malformed or belongs to another game.

For ranking alone, disable default features. Through `vonk-core`, select
`rules` for ranking and add `data` for persistence. See
[Lantern](../../games/lantern/src/main.rs) for a lowest-turns example.

## Integration and checks

For `vonk_core::score`, enable `rules` on `vonk-core`.

```sh
cargo test --locked -p vonk-score
cargo test --locked -p vonk-score --no-default-features
```
