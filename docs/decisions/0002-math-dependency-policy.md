# 2. Math dependencies

**Context and decision.** [Math](../../crates/vonk-math/Cargo.toml) underpins independent consumers. Keep runtime dependencies empty. Geometry owns shapes and queries, while spatial and collision build on geometry and math.

**Alternative and consequences.** Putting query traits in math would couple numeric consumers to shape policy. Callers import geometry traits explicitly, including for operations on math types.

**Revisit** only with an isolated consumer demonstrating a missing numeric primitive and a dependency impact analysis.
