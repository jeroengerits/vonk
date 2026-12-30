---
description: Verify changed packages or a selected scope
---
Interpret $ARGUMENTS as a package or options documented in docs/opencode.md. Default to --changed. Validate arguments as data, never evaluate shell fragments. Preview with bash scripts/verify.sh --dry-run and the chosen options, then run that selection unless preview only was requested. Report scope, first actionable failure and skipped checks. Do not edit files or run benchmarks.
