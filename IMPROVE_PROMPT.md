# Vonk engine upgrade

Implement the next ready task in [IMPROVE_PLAN.md](IMPROVE_PLAN.md), or the task IDs I specify. Continue through runtime integration, focused verification and documentation for that scope. Stop at the batch boundary.

**Goal:** Build a playable, repeatable showcase of believable materials, lighting, motion, weather and spatial sound. Keep the engine reusable for 2D and 3D games.

1. Read applicable `AGENTS.md` instructions. Check the task’s owner, feature gates, existing example, caller and regression evidence. Reuse working behavior. Skip unrelated audits and research.
2. Select independent tasks by dependency and file ownership. Parallelize disjoint work; serialize shared edits. Delegate only when explicitly requested.
3. Implement the smallest complete change in the owning crate. Expose it through `vonk-core` where needed and exercise it in a real consumer. Preserve defaults, public paths, saves, replay, game art direction and unrelated edits.
4. Make controls affect the running scene. Report unsupported settings and provide a safe fallback. Keep simulation outcomes independent of visual quality. Use original or licensed assets.
5. Follow the plan’s verification rules. No benchmark execution without separate explicit permission. Never claim performance, hardware support or visual quality without evidence.
6. Update affected changelogs, usage docs and the plan row. Report task IDs, launch instructions, observed result, checks run, gaps and next ready work. Keep the report brief.
