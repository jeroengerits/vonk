---
description: Handle a Vonk engine or game request using the project's skills and source
---

Work in the Vonk workspace. If the request below is empty, ask what the user wants to do and stop.

1. Follow `AGENTS.md`. Consider the descriptions of every `vonk-*` skill in `.opencode/skills/`, including any added since this command was written. Use the skill tool to load every skill relevant to the request, starting with the primary behavior. If a skill is unavailable, read its `SKILL.md` directly. Follow its references as needed.
2. Use the package index and import table in `README.md` to locate the owning packages. Check their documentation, manifests, public exports, implementation, tests and examples as relevant. For game code, verify the required `vonk-core` features and reuse existing engine capabilities.
3. Fulfill the request at the requested scope. Keep questions, design and reviews read-only. For implementation, complete the changes, update affected documentation and changelogs, and run the applicable checks from `AGENTS.md`. Run benchmarks only on explicit request.
4. Report the result, verification and any limitations. For playable games, include the launch command and controls.

## User request

$ARGUMENTS
