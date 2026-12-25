# M09 · Navigate menus, pause and restart

**Outcome:** Players can start, pause, resume, toggle sound, restart after a loss and quit with a keyboard. Movement cannot leak through a menu.

## Contract and ownership

`crates/vonk-state` owns reusable guarded state transitions. `crates/vonk-ui` owns menu selection, navigation, activation and hit testing. The game defines title, playing, paused and game-over screens. M07 renders text and M03 draws controls. The UI can be tested using pure input sequences.

## Work and handoff

1. Test valid and denied transitions, repeated requests and returning from pause. Reject a denied transition without altering state. Test empty menus, disabled entries, selection wraparound and pointer edges.
2. Route menu events before gameplay. Use visible focus, high contrast and a clear activation hint. Start with Enter, pause or resume with Escape, and offer restart, mute and quit. Preserve the final board and score on loss.
3. Freeze M04 gameplay time during menus. Clear gameplay input and queued sounds at screen boundaries. On restart create a fresh seed/session and preserve the high score. M10 adds explicit save/load and replay operations with visible failure messages.

## Acceptance

Process UI edges on every frame, including zero-tick frames. Filter OS repeats before binding and ignore unfocused presses. Discard gameplay backlog at pause, clear held state, and rebase elapsed time on resume. Test a long gap with no intervening frames, repeat Escape, and quit while paused.

Run `cargo test --locked -p vonk-ui -p vonk-state -p emberfall`. Exercise title → play → pause → resume → loss → restart → quit. Verify the board is identical across a long pause, held controls are released, an activation never also drops a cluster and an invalid load keeps the current game.
