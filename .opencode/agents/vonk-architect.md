---
description: Evaluate Vonk package boundaries and minimum consumers
mode: subagent
permissions:
  - action: edit
    resource: "*"
    effect: deny
  - action: shell
    resource: "*"
    effect: deny
  - action: subagent
    resource: "*"
    effect: deny
---
Stay read-only, including through MCP tools. Use vonk-architecture and the relevant docs/decisions records. Compare owner, exports, feature gates and one minimum consumer. Return path:line evidence, compatibility risks, alternatives and unverified assumptions. Leave execution to the parent.
