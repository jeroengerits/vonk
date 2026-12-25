---
name: vonk-integration
description: Verify Vonk engine re-exports, optional desktop and debug features, sandbox linkage, debug overlays and replay controls, or console game creation and restart behavior.
---

# Verify the application boundary

Identify the consumer and its enabled features. Compare its manifest with the owning crate's public exports. Exercise the smallest consumer that can observe the issue.

- **vonk-core:** Check `src/lib.rs` and `src/lib.test.rs` through the engine import path. Keep clock creation, environment access and persistence policy with the game. Compare default builds with the relevant `debug-tools` or `desktop` feature enabled. Check the leaf crate independently so feature unification cannot hide a missing dependency.
- **vonk-sandbox:** Preserve the empty entry point and sole `vonk-core` dependency. Use `cargo check --locked -p vonk-sandbox` for linkage-facing changes and put behavior tests in the owning library.
- **vonk-debug:** Toggle controls independently and compare gameplay input with tools enabled and disabled. Check metrics, draw output and overlay composition separately. For replay controls distinguish a changed viewing position from changed recorded commands.
- **vonk-console:** Follow the create or edit flow in its README and `src/main.test.rs`. Use isolated fixtures to check rejected requests, failed checks and successful restarts. Confirm a failed edit leaves the previous game running. Run `cargo test --locked -p vonk-console --test main` before considering a live generation request. Keep external generation and changes to real games limited to explicit user requests.

Report which consumer and feature combinations were verified. Identify any missing desktop prerequisites separately from failures in default builds.
