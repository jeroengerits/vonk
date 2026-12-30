---
name: vonk-world
description: Trace Vonk entity parenting, inherited world transforms, prefab instantiation and scene stack lifecycle. Use for reparenting cycles, missing or shared prefab children, overlay transitions and unexpected load, pause, resume or unload callbacks.
---

# Trace world ownership and scene lifetime

For [cinematics](../../../docs/editor.md#cinematic-timeline), run
`bash scripts/verify.sh --package vonk-core --features timeline --test timeline`.
Compare keys at both boundaries, silent seeks and cue order across wraps.
Check the editor test with `--include-ignored` on a graphics adapter for
scrubbing, inherited motion, undo and save/reopen pixel equivalence.

For [visual scripting](../../../docs/editor.md#visual-scripting), run
`bash scripts/verify.sh --package vonk-core --features scripting --test script`.
Check both branches, invalid links, overflow and execution-limit rollback.
Run the `editor` integration suite with `--include-ignored` on a graphics
host to check pointer wiring, execution, inherited transforms and saved state.

For the [scene editor](../../../docs/editor.md), compare the selected
entity's registered components before and after undo. Check descendant
transforms, a rejected reload and a conflicting save with the `editor`
integration target in `vonk-core`. Check mesh assignment and removal across
save and undo. Use `vonk-3d` for GPU preview and depth picking failures.

Choose the owner below and compare its `src/lib.rs` with `src/lib.test.rs`. Keep a short record of entity handles, parent links or callback order before and after the operation.

- **vonk-hierarchy:** Build a root, child and grandchild. Combine a rotated parent and translated child so reversed multiplication is observable. Compare `world_transform` with parent affine times local affine. Attempt a cycle and verify `reparent` fails without changing links. Despawn the parent and reuse its slot; stale links must never attach to the replacement. Use `vonk-simulation` for handle or deferred visibility errors.
- **vonk-prefab:** Spawn the same nested `Prefab` twice. Compare each child's nearest parent, then edit one instance and inspect the other. On a failed spawn, check for orphaned descendants and verify pre-existing entities survive. Check rollback in `spawn` before changing hierarchy code.
- **vonk-scene:** Log `(scene, event)` from `SceneStack::apply`. Push pauses the current top before loading the overlay. Replace unloads that top and loads its successor. Pop unloads and resumes the exposed scene. Clear unloads top first without intermediate resumes. For guards inside a single game state use `vonk-game-rules`.

From the root run `cargo test --locked -p vonk-hierarchy -p vonk-prefab -p vonk-scene --test lib`. For engine consumers, `prefab` includes `hierarchy` and `ecs`; scene exports use `simulation`. Check `cargo check --locked -p vonk-core --features prefab --example platform` for their combined use.
