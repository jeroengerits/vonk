---
name: vonk-architecture
description: Plan or review Vonk crate boundaries, package splits, dependency direction, public API ownership, default features and cross-crate refactors. Use vonk-integration for a specific consumer build or missing export.
---

# Verify a package boundary

Consult the relevant [decision record](../../../docs/decisions/README.md) for the constraint, alternative and reason to revisit it. Verify the current manifests before relying on a record.

1. Find the responsibility in the [package index](../../../README.md#packages). Record the current and proposed owner, one concrete consumer, public import path and minimum feature set. Check the root and both package manifests, including dev dependencies, examples and test gates. For a review, cite the affected paths and a distinguishing consumer.
2. Trace the dependency direction. Keep math runtime-independent, geometry over math, and spatial and collision over both. Collision can use spatial for development. Keep `vonk-core` as the consumer-facing entry point and `vonk-sandbox` as a minimal linkage check. Keep game policy local.
3. Check optional dependency edges against `cfg` exports and target `required-features`. For example, `rules` exposes scores and `data` enables persistence only if scores are present. Test both separately and together. For recording changes, follow `vonk-session` into `vonk-recording` and check that `vonk-event` remains independent of storage.
4. Preserve established import paths and defaults where possible. For an intentional break, show the old and new consumer code, migration and impacted changelogs. For package moves, reconcile members, workspace dependencies, lockfile, index, CI scope, documentation and skill references using [workspace rules](../../../AGENTS.md#workspace).

For [world building](../../../README.md#world-building-and-infrastructure), check each same-name feature in isolation. Only `camera`, `field`, `network`, `region`, `snap` and `spline` add `math`. Keep the network, graph, routing and flow crates independently usable. Exercise their interchange through the core consumer.

Run the owner and consumer separately from the root. For example, compare `cargo check --locked -p vonk-core --no-default-features --features rules` with `cargo check --locked -p vonk-core --no-default-features --features rules,data`. Verify the specific imports through a consumer test; a successful library build alone cannot prove export availability. Follow `vonk-integration` for feature failures and `vonk-release` for versioning.
