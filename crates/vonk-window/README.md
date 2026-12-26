# vonk-window

Use `Event` for platform input and `Window` for desktop presentation.
Event handling can be tested without opening a window.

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
