# Vonk Console

`vonk create` generates a desktop game from a prompt. Install the
[desktop prerequisites](https://github.com/jeroengerits/vonk#games)
and the Codex CLI, then sign in to Codex.

Only approve a session you trust. Codex can read the checkout and send project
context and prompts to its configured provider. Its read-only sandbox applies
to generation only. Cargo builds, tests and games run with your permissions.
Use an isolated environment for untrusted requests.

From the workspace root:

```sh
cargo install --locked --path crates/vonk-console
vonk create "a falling-block puzzle where matching colors clear rows"
```

Or skip installation with `cargo run --locked -p vonk-console -- create "a lunar lander"`.

If Codex rejects your configured model, use `VONK_MODEL=<model-id> vonk create "a lunar lander"`
with a model available to your account. This overrides the model for the session
and its repair attempts without editing your Codex settings.

After launch, type a change such as `add a ghost showing where the piece will land`
and press Enter. Each request generates a complete single-file Rust game using
`vonk-core` with desktop support. The console builds it and runs its gameplay tests,
asking Codex for one repair if either fails. Failed checks leave the previous
game running. Successful edits restart the game from its initial state.

Use `/quit` or end input to close the game and console. Each session saves a
separate project under `generated/game-N`. Replay it with
`cargo run --manifest-path generated/game-1/Cargo.toml` using the printed path.
