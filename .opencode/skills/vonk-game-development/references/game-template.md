# Smallest working layout

For a maintained game, start from the [Abyss manifest](../../../../games/abyss/Cargo.toml). Use workspace metadata, an original package name, `publish = false`, workspace lints and `vonk-core.workspace = true`. Forward `desktop` for a window. Register once in root members and the README games table, update the lockfile locally, and keep CI game fixtures current.

- `games/<name>/README.md`: launch, controls, prerequisites, objective, reset and storage. Use `DESIGN.md` for larger scope.
- `src/main.rs`: initialization, host, shutdown and bounded smoke path.
- `src/game.rs`: state, actions, outcomes, transition rules and tuning.
- `src/render.rs`: read-only view. Split input, world, player, session, progression, balance or audio only when useful.
- Pair every source with `src/<module>.test.rs` and register `[[test]]` with `name = "<module>"` and `path = "src/<module>.test.rs"`. Keep tests outside the library tree.

For `generated/game-N`, the console manages the manifest and files. Return one complete Rust 2024 `src/main.rs` including headless gameplay tests, keyboard instructions and procedural graphics. Use std and desktop core only. No external assets, unsafe, filesystem, network, subprocesses or stdin. See [generation contract](../../../../crates/vonk-console/prompts/generation.md).
