# vonk-input

Bind physical buttons to game actions and collect presses in arrival order.
The simulation consumes them on ticks, so even a short tap between updates
can trigger an action.

```rust
use vonk_input::{Button, Input, Key};

let mut input = Input::new(8);
let key = Button::Key(Key::Space);
input.bind(key, "jump");
input.press(key);
input.release(key);
assert_eq!(input.tick(), ["jump"]);
assert!(input.tick().is_empty());
```

## Integrate with the frame loop

Forward presses and releases as they arrive. Call `tick` once per simulation
update, skipping frames with no updates. Use `held` for continuous movement
and `set_repeat` for tick-based repeats. Call `clear` on focus loss to
discard pending actions and held buttons.

See [vonk-window](../vonk-window/README.md) for platform events.
