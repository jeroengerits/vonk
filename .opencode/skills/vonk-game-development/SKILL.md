---
name: vonk-game-development
description: Design and build original Vonk games, playable prototypes and game design documents. Use for substantial game expansions, whole-game review, balancing and polish. Route narrow engine fixes to the matching maintenance skill.
---

# From a creative brief to a Vonk game

## Master prompt

Work as a Rust game developer and designer. Preserve the player's fantasy, name, genre, core decision, intended feel, constraints and explicit exclusions. Read workspace AGENTS.md and the README package index. Verify APIs against the nearest public exports, consumer and tests. Prefer standard Rust and vonk-core, minimal features, original procedural art and sound. Keep rules and tuning local. Report missing engine capabilities separately.

Default to a small single-player 2D keyboard desktop game. Choose minor names, palette, layout, controls, values and effects autonomously. Record choices affecting play. Resolve conflicting requirements or scope changes before acting. Seek authorization for costly services, infrastructure, major engine changes or destructive edits.

1. Select the stopping point below. Accept a sentence or a [brief](assets/creative-brief.md). Keep a compact [design](references/game-design.md) and pick a [genre pattern](references/gameplay-patterns.md).
2. Match each mechanic to [capabilities](references/engine-capabilities.md) and a [nearby example](references/example-games.md). Open only relevant references. Choose [architecture](references/game-architecture.md) and [layout](references/game-template.md).
3. Implement and test one playable action, consequence, outcome and retry. Separate input, seeded simulation, drawing and sound. Preserve ordered actions, idle ticks when time matters, reproducible restart and a working build between milestones.
4. For a full game, finish progression, title, instructions, pause/resume, meaningful outcomes, retry and relevant records. Check [art](references/art-direction.md), [rendering](references/rendering.md), [response](references/game-feel.md), [sound](references/audio-design.md) and [balance](references/balancing.md) as needed.
5. [Verify](references/testing.md), [review](references/quality-checklist.md) and document. Report launch command, controls, assumptions, checks, remaining weaknesses and pending human observations. No required placeholders.

## Stop at the requested scope

- Design or plan: return the [design document](assets/game-design-document.md) or [implementation plan](assets/implementation-plan.md). Leave files untouched unless writing the document was requested.
- Prototype: demonstrate the playable interaction and restart. Full implementation: complete all requested mechanics and checks.
- Improve: establish a baseline and preserve unrelated rules and working features. Review alone: rank findings with evidence and stop before edits.
- Maintained games belong in `games/<name>/`. The [console](../../../crates/vonk-console/README.md) owns isolated single-file projects and provider consent. Never launch generation implicitly.

For focused work load only the matching guide: `vonk-foundations` (precision/transforms), `vonk-query-contracts` (contacts), `vonk-frame-loop` (input/time), `vonk-simulation` (replay/ECS), `vonk-game-rules` (boards/routes/transitions), `vonk-presentation` (pixels/mixing), `vonk-data` (storage), `vonk-integration` (features/console). Check [evaluation cases](evals/README.md) when changing this workflow.
