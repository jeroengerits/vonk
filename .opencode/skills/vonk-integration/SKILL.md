---
name: vonk-integration
description: Verify Vonk consumer imports, minimal builds, desktop and GPU platform compatibility, debug tools, sandbox linkage and console game creation or restart. Use for missing exports or feature-specific build failures.
---

# Verify the application boundary

For [profiling](../../../crates/vonk-debug/README.md#capture-a-profile),
run the `profile` test in `vonk-debug`. Compare ordinary and instrumented
pixels and count GPU samples separately from host scopes and dropped events.

Identify the consumer and its enabled features. Compare its manifest with the owning crate's public exports. Exercise the smallest consumer that can observe the issue.

From the root isolate the failed configuration:

1. Check `cargo check --locked -p vonk-core --no-default-features`, then add the consumer's exact feature list. Compare against defaults. Check `required-features` before interpreting a skipped target. For example, `cargo test --locked -p vonk-core --no-default-features --features session,data --test lib` exercises the gated exports.
2. Test `render3d`, `geometry`, `collision` and `spatial` separately. Run `bash .github/ci/architecture.sh` to verify isolated imports and dependencies. Compare `ecs`, `hierarchy` and `prefab` incrementally for missing entity APIs. Route changes to dependency ownership or feature defaults to `vonk-architecture`.
3. For platform issues compare headless, `desktop` and `gpu` builds on the reported OS. With defaults disabled, compare `desktop` and `desktop,audio` to isolate device playback. Follow feature forwarding through `vonk-runtime` and `vonk-window`. Record SDL initialization, video/audio availability and first presentation separately; compilation alone cannot verify a working window.

- **vonk-core:** Check `src/lib.rs` and `src/lib.test.rs` through the engine import path. Keep clock creation, environment access and persistence policy with the game. Compare default builds with the relevant `debug-tools` or `desktop` feature enabled. Check the leaf crate independently so feature unification cannot hide a missing dependency.
- **vonk-sandbox:** Preserve the empty entry point and sole `vonk-core` dependency. Use `cargo check --locked -p vonk-sandbox` for linkage-facing changes and put behavior tests in the owning library.
- **vonk-debug:** Toggle controls independently and compare gameplay input with tools enabled and disabled. Check metrics, draw output and overlay composition separately. For replay controls distinguish a changed viewing position from changed recorded commands.
- **vonk-console:** Follow the create or edit flow in its README and `src/main.test.rs`. Use isolated fixtures to check rejected requests, failed checks and successful restarts. Confirm a failed edit leaves the previous game running. Run `cargo test --locked -p vonk-console --test main` before considering a live generation request. Keep external generation and changes to real games limited to explicit user requests.

Report which consumer and feature combinations were verified. Identify any missing desktop prerequisites separately from failures in default builds.
