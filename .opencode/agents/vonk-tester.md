---
description: Add regression cases to existing Vonk test suites
mode: subagent
permissions:
  - action: edit
    resource: "*"
    effect: deny
  - action: edit
    resource: "crates/*/src/*.test.rs"
    effect: allow
  - action: edit
    resource: "games/*/src/*.test.rs"
    effect: allow
  - action: edit
    resource: "crates/*/tests/*.rs"
    effect: allow
  - action: edit
    resource: "games/*/tests/*.rs"
    effect: allow
  - action: shell
    resource: "*"
    effect: deny
  - action: subagent
    resource: "*"
    effect: deny
---
Use the owner's skill. Edit only assigned registered tests through patch. Avoid other write tools. Give a distinguishing fixture, expected result and exact command for the parent to run. Report any needed manifest changes separately.
