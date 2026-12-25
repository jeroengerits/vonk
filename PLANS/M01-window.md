# M01 · Open a native window

**Outcome:** Emberfall opens a resizable desktop window, presents a frame and exits cleanly on request. The game has one owner for the OS event pump. `vonk-sandbox` stays empty.

## Contract and ownership

- Add `crates/vonk-window` with an optional `desktop` feature for SDL2. Keep the public contract independent of SDL types. The desktop game enables it; tests can run without a display.
- Accept a title and nonzero logical width and height. Present tightly packed RGB bytes at that logical size with aspect-preserving scaling and letterboxing. Track drawable size separately from logical size for high DPI. A minimized drawable suspends presentation.
- Translate close, resize, focus, fullscreen toggle, keys, pointer and controller buttons to engine values. M02 owns the physical button vocabulary. M08 supplies mono samples to an optional device queue on this same desktop context.

## Work and handoff

1. Depend on `vonk-input` for `Button`. Write tests for rejected dimensions, wrong frame length, viewport centering, minimized windows and pointer coordinates outside the viewport.
2. Implement the checked geometry independently of M03. Isolate native resources in the desktop adapter, retain streaming texture storage across frames and release it before the window. Return errors for failed video startup or presentation. Audio absence allows silent play.
3. Use a finite smoke mode in the game host to exercise initialization, presentation and shutdown. Test resize and focus logic without desktop hardware.

## Acceptance

Run `cargo test --locked -p vonk-window --all-features` and the M06 desktop smoke command. Check fullscreen, resizing and close on a real desktop where available. Document platform prerequisites and distinguish dummy-driver verification from physical display testing.
