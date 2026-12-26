# Prove the loop

For each requirement write `seed + initial state → ordered actions and ticks → observable result`. Reproduce a bug before fixing it. Use the matching maintenance guide and owning sibling test.

| Scope | Distinguishing scenarios |
|---|---|
| Controls | Spawn, tap across a zero-update frame, hold, cap, brake, reverse, wall, focus loss, delayed frame, paused input and idle turn |
| Contact | Touch versus overlap, normal direction, crossing, simultaneous contacts and one reward |
| Economy | Exact cost, insufficient funds, capacity, refill, repeated purchase, damage cooldown and depletion tie |
| Lifecycle | Denied transition preserves state, pause freezes, resume continues, victory and loss fire once, retry clears effects, timers and controls |
| Generation | Repeat seed, boundary seeds, player clearance, objective and return under resource limits, bounded failure |
| Replay and data | Include empty real-time steps, compare suffix after restore, reject truncated or foreign records without changing live state |
| Presentation | Compare pixels at edges, text bounds, animation and particle expiry, muted output and simultaneous sample peaks |

From the root replace names with registered targets. Run the smallest configuration independently. Example:

```sh
cargo test --locked -p abyss --no-default-features --test game
cargo test --locked -p abyss
cargo run --locked -p abyss --no-default-features -- --smoke
bash .github/check-test-targets.sh
cargo fmt --all -- --check
```

For broader changes run `cargo xtest` and `cargo xdoctest`. Check [workspace verification](../../../../AGENTS.md#verification). Keep benchmarks out of ordinary checks. Console checks use `cargo test --locked -p vonk-console --test main` with a fake provider. Live generation needs separate consent.

Manual pass: launch a trusted build, read instructions unaided, try invalid input, reach first reward, pause and refocus, mute, fill the screen, fail, retry, finish, restore records and quit. Observe actual sound and readability. A dummy display verifies presentation calls only.

Record `revision | target/features | seed | inputs | expected | observed | command/status | manual notes | unverified risks`. Distinguish unavailable prerequisites from rule failures. Recheck regressions after every change.
