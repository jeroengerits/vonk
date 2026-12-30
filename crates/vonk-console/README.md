# Vonk Console

`vonk create` generates a desktop game from a prompt. Install the
[desktop prerequisites](https://github.com/jeroengerits/vonk#games)
and the Codex CLI, then sign in to Codex.

Only approve a session you trust. Codex can read the checkout and send project
context and prompts to its configured provider. Its read-only sandbox applies
to generation only. Cargo builds, tests and games run with your permissions.
Use an isolated environment for untrusted requests.

## Create and edit a game

From the workspace root:

```sh
cargo install --locked --path crates/vonk-console
vonk create "a falling-block puzzle where matching colors clear rows"
```

Or skip installation with `cargo run --locked -p vonk-console -- create "a lunar lander"`.

For a longer request, pass a UTF-8 file in place of the prompt:
`vonk create --profile prototype --brief game.txt`. Choose `prototype` for
a first playable loop, `standard` (the default) for a regular session or
`polished` for a small game with progression and refined feedback.

If Codex rejects your configured model, use `VONK_MODEL=<model-id> vonk create "a lunar lander"`
with a model available to your account. This overrides the model for the session
and its repair attempts without editing your Codex settings.

After launch, type a change such as `add a ghost showing where the piece will land`
and press Enter. Each request generates a complete single-file Rust game using
`vonk-core` with desktop support. The console builds it and runs its gameplay tests,
asking Codex for one repair if either fails. Failed checks leave the previous
game running. Successful edits restart the game from its initial state.

| Command | Effect |
|---|---|
| `/help` | Show available commands. |
| `/test` | Check the current game locally. |
| `/review`, `/balance` | Ask Codex for advice while keeping the current game running. |
| `/polish` | Request an edit, check it and restart on success. |

Use `/quit` or end input to close the game and console. Each session saves a
separate project under `generated/game-N`. Replay it with
`cargo run --manifest-path generated/game-1/Cargo.toml` using the printed path.

## Check the edit loop locally

Run `cargo test --locked -p vonk-console --test main` from the workspace
root. The restart test uses a fixture project so you can check how the
console handles a failed edit without generating a game.
