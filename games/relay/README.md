# Night Relay

Install the [desktop prerequisites](https://github.com/jeroengerits/vonk#games),
then run from the workspace root:

```sh
cargo run --locked --release -p relay
```

Select **Play** for a solo match. Use Left/Right on the opponent row to
choose Rookie, Pro, Ace or Local Duel. Set the winning score to 3, 5 or 9.
Deflect with the paddle edge for a sharper angle. Moving through contact
adds spin. Each return increases ball speed.

| Action | Keyboard | Gamepad |
|---|---|---|
| Navigate / select | Arrows / Enter | D-pad / A |
| Left paddle | W/S or solo Up/Down | First pad D-pad |
| Right paddle | Up/Down | Second pad D-pad |
| Pause / resume live match | P or Space | Start |
| Restart | R | X |
| Replay from start | L | Y |
| Menu / exit from menu | Esc | B |
| Sound | M | Sound menu row |
| Fullscreen / quit | F11 / Q | Quit menu row |

Press a button on each controller in player order. Use the directional
pad, not the analog stick. Press Enter or A during replay to return to the
recorded endpoint.

## Saves and verification

The game saves one match to `~/.vonk/night-relay/match.nr` after a goal,
on pause, on return to the menu and on normal exit. Set `NIGHT_RELAY_HOME`
to change the directory.
**Continue** reconstructs the last match. **Replay** watches it from serve.
Starting another match replaces the recording on its next save.

The NR01 recording (`src/court.rs`) stores both resolved paddle directions
in one byte per 8,333,333 ns tick.

From this directory:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --release -- --verify
```

`--verify` runs an accelerated match with scripted keyboard events, presents
frames in a desktop window, checks audio samples and paddle contact, and
compares the final court with replay. It leaves the player save untouched.
