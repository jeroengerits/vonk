# Game development and maintenance routing checks

Use each prompt independently. Compare the first skill selected and the first proposed check with the expected result. These are review scenarios; they do not authorize releases, edits or benchmark runs.

| Prompt | First skill | Expected result |
|---|---|---|
| Design a two-player salvage game. Stop at the design. | `vonk-game-development` | Describe the players' decisions, outcome and retry. Leave files unchanged. |
| The launch button fires twice after a frame with no updates. | `vonk-frame-loop` | Trace press delivery across the zero-update frame and the next tick. |
| Rotating a vector by a full turn loses the stored angle. | `vonk-foundations` | Separate the angle representation from the resulting direction. |
| Our 3D ray misses a target only after it moves between cells. | `vonk-query-contracts` | Compare indexed candidates with the direct ray hit after movement. |
| A separating pair bounces again despite a correct contact normal. | `vonk-physics` | Separate positional correction from impulse response. |
| Popping the pause overlay loads the level again. | `vonk-world` | Compare unload and resume callbacks on the scene stack. |
| A replay diverges immediately after restoring an empty tick. | `vonk-simulation` | Compare revision, input and state against uninterrupted playback. |
| A failed database migration loses the previous save. | `vonk-data` | Reopen an isolated database and compare the old version and bytes. |
| Equal-length paths choose a different exit after a board edit. | `vonk-game-rules` | Check passability and neighbor tie order on a small board. |
| A tile at the end of one row connects to the next row. | `vonk-presentation` | Inspect the layer and neighbor mask before atlas sampling. |
| Transparent texels hide the triangle behind them. | `vonk-3d` | Compare depth writes on either side of the alpha threshold. |
| Our cube example fails to import spatial types with only render3d. | `vonk-integration` | Reproduce the minimal consumer and check the queries gate. |
| Should score ranking require the file storage crate? | `vonk-architecture` | Trace optional persistence through rules and data separately. |
| Audit the next release for feature migrations and missing notes. | `vonk-release` | Compare affected consumers and changelogs against a confirmed baseline. Leave files unchanged. |
