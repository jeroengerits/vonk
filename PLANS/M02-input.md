# M02 · Map physical input to actions

**Outcome:** A quick tap between frames is applied once, held directions repeat on simulation ticks, and switching focus cannot leave a movement stuck.

## Contract and ownership

`crates/vonk-input` has no native dependencies. M01 converts native events to `Button` values. The game supplies its own ordered action enum to `Input<A>`. Support keyboard, mouse buttons and controller buttons. Keep pointer coordinates and platform event polling in M01.

## Work and handoff

1. Write sibling tests for press/release between updates, duplicate OS keydown, a frame with no ticks, two buttons mapped to one action, focus loss and rebinding. Include an explicit queue limit and test overflow behavior.
2. Bind physical controls to actions. Preserve activation order in a bounded queue. Expose a held query and drain newly pressed actions once per simulation tick. Track transitions across aliases so releasing one button leaves the other active.
3. Implement optional per-action repeat with a delay and positive interval in ticks. Clear held state and pending edges on focus loss or a modal transition. Keep one-shot actions such as rotate and drop free of repeat.
4. Bind arrows, rotation, drop and menu navigation in M06/M09. Only resolved game commands enter M10 recordings.

## Acceptance

Run `cargo test --locked -p vonk-input`. Compare ordered actions for identical event/tick boundaries under single and batched updates. Verify release stops repeat, rejected presses cannot become stuck and reset discards pre-pause input. M01 can implement native translation against this vocabulary in parallel.
