---
name: vonk-quality
description: Assess Vonk crate production readiness, compare maturity or prioritize hardening work.
---
Bound the audit to named packages and concrete consumers. Stay read-only for assessments. Check the README, exports, gated targets, tests, examples, bench registration and changelog against the workspace rules. Use the behavior skill to identify one distinguishing edge case. For feature boundaries consult vonk-architecture.

Report a matrix with rows for API stability, correctness and failure behavior, test gaps, example accuracy, minimal dependencies, benchmark coverage and release compatibility. Mark each supported, gap or unknown. Cite path:line and the relevant consumer or counterexample. Separate inspected evidence from executed checks. Never run benchmarks without explicit authorization.

State readiness for a named use case. Prioritize blockers, then improvements, giving each a verification criterion. Apply the same criteria to every package in comparisons; avoid numeric scores without a defined rubric.
