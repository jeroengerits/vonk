# vonk-input

## Runtime rebinding

Call `input.rebind(old, new, false)` on a captured press. An occupied
destination returns `Err(Some(action))` without changing the map. After
confirmation, pass `true` to swap the two actions. `Err(None)` means the
source has no base binding. `resolve(button)` includes active contexts.
Changing an effective binding releases the hold and preserves queued taps.

Bind several buttons to the same action with `input.bind`. The first
press activates it and the final release ends its hold. `Button::Axis(id,
axis, positive)` identifies a controller direction. Handle this variant
in exhaustive matches. See [desktop thresholds](../vonk-window/README.md#controller-directions)
for the transition rules.

Enable `serde` to serialize `Button` and `Key` in an application profile.
Keep defaults, reserved buttons and the save policy in the application.
See the [editor controls](../../docs/editor.md#runtime-rebinding) for a
versioned profile with interactive capture.

## Contexts and axes

Overlay a menu with `push_context([(key, Some(confirm)), (fire, None)])`.
Omitted buttons use the next lower mapping. `bind` edits the base layer
even while an overlay is active. `pop_context` restores the previous layer.
Changed holds stop repeating; pending presses retain their original action.

Use `digital_axis(left, right)` for opposing actions. Feed normalized device
values to `set_axis(move_x, sample, 0.15)` and read `axis(move_x)` on ticks.
Samples persist independently of button contexts. Call `clear` on focus loss.

## Bind buttons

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

## Integration and checks

For `vonk_core::input`, enable `platform` on `vonk-core`.

```sh
cargo run --locked -p vonk-input --example tap
cargo test --locked -p vonk-input
```
