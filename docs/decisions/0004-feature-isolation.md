# 4. Feature isolation

**Context and decision.** [Core](../../crates/vonk-core/Cargo.toml) defaults to `standard`. Keep optional dependencies, exports and gated targets aligned. Test smaller consumers with defaults disabled.

**Alternative and consequences.** An always-enabled facade simplifies imports but hides dependency costs. Workspace builds can mask missing gates, so compare isolated imports with [architecture checks](../../.github/ci/architecture.sh).

**Revisit** when changing defaults or adding a transitive feature. Document the smallest consumer before and after.
