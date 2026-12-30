# vonk-app

Use `App` to turn elapsed nanoseconds into fixed updates when your host owns
the frame loop. Supply elapsed time once per frame and draw once after updates.

## Limit catch-up work

```rust
use vonk_app::App;

let mut app = App::new(10_000_000, 2).unwrap();
assert_eq!(app.advance(35_000_000).unwrap(), 2);
assert_eq!(app.advance(0).unwrap(), 1);
app.pause();
assert_eq!(app.advance(50_000_000).unwrap(), 0);
assert!(app.should_draw());
```

At 10 ms per update, a 35 ms frame makes three updates due. The cap allows
two immediately and leaves one for the next call. Stop the update loop if a
tick opens a modal screen. A paused game can still draw its menu.

Use `Lifecycle` for pause, mute, restart and quit requests independent of
the clock. For event dispatch and window presentation, see
[vonk-runtime](../vonk-runtime/README.md).

## Integration and checks

For `vonk_core::app`, enable `platform` on `vonk-core`.

```sh
cargo test --locked -p vonk-app
```
