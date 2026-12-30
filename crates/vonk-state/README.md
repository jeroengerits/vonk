# vonk-state

Use `State<T>` when a change depends on both the current and proposed values.
The guard runs once per request, including requests to repeat the same value.

## Only resume a paused game

```rust
use vonk_state::State;

let mut game = State::new("paused");
let resume = |from: &&str, to: &&str| *from == "paused" && *to == "playing";
assert!(game.transition("playing", resume));
assert!(!game.transition("playing", resume));
assert_eq!(*game.current(), "playing");
```

Run side effects such as restarting the clock only when `transition` returns
`true`. A rejected request drops the proposed value and keeps the current one.
For nested overlays, use [vonk-scene](../vonk-scene/README.md).

## Integration and checks

For `vonk_core::state`, enable `simulation` or `world` on `vonk-core`.

```sh
cargo test --locked -p vonk-state
```
