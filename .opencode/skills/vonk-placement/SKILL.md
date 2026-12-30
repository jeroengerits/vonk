---
name: vonk-placement
description: Check Vonk construction previews, rotated footprints, snap candidates, spline distances and map camera picking.
---
Start at the first incorrect coordinate. Read the corresponding crate README and test the public operation separately.

1. `vonk-camera`: compare a known map point and screen position under pan and zoom in both projections. Route depth and clipping to vonk-3d.
2. `vonk-spline`: compare endpoints and an uneven curve sampled by distance versus parameter. In `vonk-snap`, check just inside and outside the tolerance and an equidistant pair.
3. `vonk-placement`: rotate an asymmetric footprint near a boundary, then move one occupied cell into its path. Compare preview cells, custom rejection and committed occupancy in the consumer.

Use documented tie behavior and suite tolerances. Route board compaction to vonk-game-rules.
