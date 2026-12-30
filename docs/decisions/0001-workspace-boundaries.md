# 1. Workspace boundaries

**Context and decision.** Consumers need individual capabilities. Keep one owner per reusable concept in the [workspace](../../Cargo.toml); expose groups through `vonk-core` and keep game tuning local.

**Alternative and consequences.** A monolithic engine would simplify registration but tie unrelated builds together. Separate crates require coordinated exports, documentation, release selection and dependency checks.

**Revisit** when two owners require a dependency cycle. Show a concrete consumer and evaluate extracting the shared primitive.
