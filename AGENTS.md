# Workspace

Find the owner in the [package index](README.md#packages). Use singular `crates/vonk-<name>` and `vonk_<name>` in Rust. Keep engine integration in `vonk-core` and game policy in `games/<name>`. Read [workspace rules](docs/workspace.md) before package, dependency, feature or public API changes. Consult [decisions](docs/decisions/README.md) for architectural context and [OpenCode workflows](docs/opencode.md) for commands.

Check workspace, owner and consumer manifests, exports and callers. Change the owner first. Preserve public paths and preludes, default features, save formats and replay compatibility. Document and test migrations for intentional breaks. Keep math runtime-independent, geometry over math, spatial and collision over both. Collision uses spatial only in development. Keep the sandbox an independent empty binary depending only on core.

## Engine features

Start with the [feature guide](docs/features.md) for Cargo flags and examples,
the [import table](README.md#imports) for public paths and the
[evidence inventory](docs/engine-evidence.md) for regression names. Keep the
[roadmap](docs/engine-roadmap.md) aligned with verified behavior and remaining
limits. Inventory numbers are local; they do not establish original recommendation coverage.

| Workflow | Maintenance checks |
|---|---|
| [Scenes, plugins, tasks, asset reload and input](docs/features.md#scenes-assets-and-input) | Check scene round trips, dependency invalidation, failed reload recovery, worker ordering, alternate bindings, axis thresholds and profile migration. |
| [Editor, widgets, fonts, scripts and cinematics](docs/features.md#editor-and-gameplay-events) | Compare undo/redo and reopened scenes. Check isolated Play, event-time slider/text values, failed-tick rollback, timeline markers and cached labels. |
| [GPU rendering, animation and particles](docs/features.md#rendering-and-animation) | Test `gpu3d` without the importer, then `gltf` for source assets. Compare depth, PBR, HDR, instancing, particle occlusion, skeletal materials and IK poses. Preserve VSKN v1 and v2. |
| [Physics, agents, abilities and audio](docs/features.md#gameplay) | Exercise character motion, joints, navigation and ability replay. Check stereo output separately from mono device playback. |
| [World graphs, streaming, LOD, weather and water](docs/features.md#large-worlds) | Check shared heights and normals, eviction, stale jobs, mesh reuse and restored pixels. Compare vegetation coverage in camera and shadow passes. Check shoreline volume and buoy replay. |
| [Multiplayer, profiling and packaging](docs/features.md#multiplayer-and-production) | Check prediction, rollback, delta baselines, periodic snapshots and reconnect. Verify profiler output and compare source and cooked renders. |

## Maintenance skills

Before diagnosis, edits or review (including test assertions), load the skill matching the observed behavior. Add skills only when crossing boundaries. Skip routine imports, formatting and prose. If unavailable, read `.opencode/skills/<id>/SKILL.md`; if missing, inspect public contracts and tests and disclose assumptions. Use `rust-skills` for Rust.

| Behavior | Skill |
|---|---|
| Math, transforms, iterators, UTF-8 | `vonk-foundations` |
| Queries, contacts, spatial indexes | `vonk-query-contracts` |
| Integration, forces, contact response, 3D bodies, characters and joints | `vonk-physics` |
| Hierarchies, prefabs, scene documents, editor scene state | `vonk-world` |
| Timing, input, rebinding, menus, widget interaction and focus | `vonk-frame-loop` |
| ECS, plugins, tasks, events, scripts, abilities, timelines, randomness, snapshots, replay, multiplayer and rollback | `vonk-simulation` |
| Assets, dependency reload, packages, settings, SQLite, scores | `vonk-data` |
| Boards, grid paths, state transitions | `vonk-game-rules` |
| Pixels, layers, scalable text, UI drawing, animation, particles and spatial audio | `vonk-presentation` |
| Projection, clipping, depth, GPU materials, lighting, shadows, object LOD, GPU particles, skinning and IK | `vonk-3d` |
| Chunks, regions, noise, fields, erosion, world graphs, streaming, vegetation and water | `vonk-terrain` |
| Graphs, trips, flow, navigation meshes and agents | `vonk-navigation` |
| Junctions and segments | `vonk-networking` |
| Resources and ledgers | `vonk-economy` |
| Construction, snapping, splines, map camera | `vonk-placement` |
| Imports, consumer builds, desktop, editor launch, profiling, debug, console | `vonk-integration` |
| Ownership, dependencies, features | `vonk-architecture` |
| Production readiness | `vonk-quality` |
| Versions, changelogs, release CI | `vonk-release` |

Resolve maintenance paths from the owner. Check README, public docs and tests. Reviews cite a contract and distinguishing test or counterexample. Keep plans, questions and reviews read-only. Delegate only when explicitly requested.

## Game creation

Use `vonk-game-development` for design, builds, substantial expansions, polish and whole-game reviews. Honor the requested stopping point. Isolate `vonk create` drafts under `generated/`; register maintained games under `games/`. Reuse minimal core features. Separate input, seeded simulation, drawing and sound. Follow the [game checks](.opencode/skills/vonk-game-development/references/testing.md). Report launch command, controls and unverified desktop behavior.

## Math conventions

Follow [math conventions](.opencode/skills/vonk-foundations/SKILL.md#math-conventions) before changing math or tests.

## Changelogs

Every crate and game needs `CHANGELOG.md` with `## Unreleased`. Update every affected package, including downstream behavior changes. Preserve history, use applicable Keep a Changelog headings and explain breaking migrations. Only record confirmed releases. Keep README, public docs, examples, index, import table, guides and skills aligned. Verify links, commands and features.

## Verification

Reproduce fixes in the owning target. Keep modules flat; pair top-level sources with sibling `.test.rs` except the sandbox entry point. Register each sibling and integration suite as `[[test]]` outside the library tree. Preserve nested families and use exact fixtures or the target tolerance.

Start with `bash scripts/verify.sh --package NAME --test TARGET`, then `--package NAME` including doctests. Follow the [verification checklist](docs/workspace.md#verification) for feature isolation, consumers, workspace and CI checks. Always test recording backend changes with `sqlite`. Use `--changed` for local work or `--workspace` for workspace checks. Confirm test registration and changelog coverage.

For feature-gated work, check the owning target with its minimal features
and then the combination used by the consumer. See [feature verification](docs/workspace.md#feature-verification)
for editor, GPU and streaming commands. Report which adapter ran ignored
GPU tests and distinguish hardware checks from compilation.

## Benchmarks

Never run benchmarks directly or indirectly without explicit permission to run them, including filtered runs, `--test` and `--list`. Adding, editing or optimizing benchmarks grants no such permission. Follow [benchmark conventions](docs/workspace.md#benchmarks) for every public operation. Compile with `cargo check --locked --workspace --benches`.

## Completion checklist

Review the diff, preserve unrelated work and report results, skipped checks and unresolved limitations. Never commit or push without explicit authorization.
