---
name: vonk-frame-loop
description: Trace Vonk fixed updates, deferred ticks, missed or repeated input, menu hits, focus changes, desktop events and quit handling across frames.
---

# Reproduce a frame sequence

For [play in editor](../../../docs/editor.md#play-in-editor), check taps
across the 100 ms boundary and a focus loss before the next tick. Run
`bash scripts/verify.sh --package vonk-core --features editor --test editor`.
On a GPU host include the ignored editor tests for exact restoration.

For retained forms run `bash scripts/verify.sh --package vonk-ui --test widgets`.
Compare layout before and after the responsive breakpoint. Test release
outside the original button, blur during a drag and focus reveal after
scrolling. For desktop text, trace `Window::poll_ui` through the
[properties panel](../../../docs/editor.md#entity-properties).

Write down ordered events, elapsed nanoseconds, updates actually run and presentation decisions per frame. Start with `vonk-runtime`'s windowless `advance` for event delivery. Supply fixed deltas so a host clock cannot hide an ordering error.

1. **vonk-window / vonk-runtime:** Compare the translated event with what the application receives. Check focus changes and a quit followed by elapsed time; quit skips update. For pointer errors check the centered viewport and odd padding in `src/frame.test.rs`. Desktop translation tests require `cargo test --locked -p vonk-window --features desktop --test desktop` and the desktop prerequisites.
2. **vonk-app / vonk-time:** Supply elapsed time once per frame. Test just below a step, exactly one step and a delta above the update budget. Compare equal totals after draining deferred work. Check fractional time separately from whole ticks still owed. If the first of two updates opens a modal, stop gameplay immediately, process menus separately and present once if `App::should_draw` permits it.
3. **vonk-input / vonk-ui:** Forward transitions in arrival order. Consume input once per simulation update. Press and release on a frame with no update, then run two updates and inspect each activation. For a missed selection compare the raw action with menu state, disabled entries, wraparound and gaps between hit regions.

Keep the regression at the first incorrect stage. Report whether desktop behavior was exercised or only the supplied event sequence.
