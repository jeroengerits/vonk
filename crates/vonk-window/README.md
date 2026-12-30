# vonk-window

Desktop tools can use `Window::poll_ui` in place of `poll` to enable text
input and receive committed strings, Backspace, Tab with shift direction,
wheel deltas and ordinary `UiEvent::Platform` events in order. Drain one
API per frame. The [scene editor](../../docs/editor.md#entity-properties)
routes text to the active form and suppresses scene shortcuts while editing.

Use `Event` for platform input and `Window` for desktop presentation.
Event handling can be tested without opening a window.

## Controller directions

Both polling methods deliver `Event::Button(Button::Axis(id, axis, positive), down)`.
Axes 0–3 are left X/Y and right X/Y; 4–5 are the left and right triggers.
Absolute values of 16,384 or more press a direction. Values at or below
8,192 release it. Reversing direction releases the previous direction
first. Disconnect releases active directions. Focus loss clears axis state;
clear application holds on `Focus(false)` too.

## Clear pending input on focus loss

```rust
use vonk_input::{Button, Input, Key};
use vonk_window::Event;

let mut input = Input::new(8);
let key = Button::Key(Key::Space);
input.bind(key, "confirm");
for event in [Event::Button(key, true), Event::Focus(false)] {
    match event {
        Event::Button(button, true) => { input.press(button); }
        Event::Button(button, false) => { input.release(button); }
        Event::Focus(false) => input.clear(),
        _ => {}
    }
}
assert!(input.tick().is_empty());
```

## Open a desktop window

Enable `desktop`. On macOS, install SDL2 and pkg-config with
`brew install sdl2 pkgconf`. Other platforms need CMake and a C compiler
for bundled SDL2. Include the [SDL notices](NOTICES.md) with distributions.

Create `Window::new` on the main thread. Call `poll` for events and
`present` with an RGB24 frame matching the logical dimensions. The default
`audio` feature adds audio output with `desktop`. Enable `gpu` to try
native scene presentation. For a managed loop, use
[vonk-runtime](../vonk-runtime/README.md).

## Integration and checks

For `vonk_core::window`, enable `platform` on `vonk-core`.

The desktop tests use dummy video and exercise both available and missing
audio devices. The benchmark target requires `desktop` and `audio`. Queue
cases require a working playback device. With `gpu`, the scene case also
requires a drawable matching the logical frame size. The tests compare
scene pixels using readback; the timed submission omits readback.

```sh
cargo test --locked -p vonk-window
cargo test --locked -p vonk-window --features desktop
```
