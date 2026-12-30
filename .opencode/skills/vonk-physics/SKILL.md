---
name: vonk-physics
description: Diagnose or change Vonk 2D rigid body motion, fixed-step gravity, accumulated forces, impulses, restitution and contact response. Use for wrong bounces, drift, tunneling or unstable stacks. Route incorrect raw contacts to vonk-query-contracts.
---

# Reproduce one physics step

For `Character3` run `bash scripts/verify.sh --package vonk-physics --test character`.
Compare the bottom center, vertical speed and support before and after
the first differing input. Check overhead clearance, slope limits and
the [recorded GPU course](../../../docs/3d.md#character-controller).

For `step3_with_joints`, reconstruct each world anchor from the body's
position plus its rotated local offset. Check both hinge stops, the rod
length, loaded spring equilibrium and contact with an unlinked floor.
Run the [joint demo](../../../docs/3d.md#joints) to measure drift over time.

For 3D use `bash scripts/verify.sh --package vonk-physics --test rigid`.
Compare the torque from an offset impulse with the rotated inverse inertia,
then check both operand orders against a rotated wall. Measure stack drift
over 600 ticks at 120 Hz. For a visual check run the
[GPU example](../../../docs/3d.md#rigid-bodies) and compare the reported
heights and rebound velocity. The single-pass notes below apply to 2D.

Start with `crates/vonk-physics/src/lib.rs` and `src/lib.test.rs` in that crate. Capture the ordered body slice, circle radii or box dimensions, masses, velocities, forces, restitution, gravity and `dt`. Compare the returned pair count and every body's state before and after `step`.

1. **Motion:** Remove contacts. With mass 2, horizontal force 8, zero initial velocity and gravity, a half-second step gives velocity 2 and displacement 1. Repeat without adding force: velocity persists and displacement is again 1. Contrast an impulse applied once with a force reapplied each tick. A failed step must preserve all bodies and pending forces.
2. **Response:** Compare touching, overlapping and separated pairs. Include a zero-mass fixed body and a fixed pair. Separate positional correction from bounce: overlapping bodies moving apart should separate by inverse mass without a second impulse. Inspect the raw normal and depth with `vonk-query-contracts` if the correction direction is suspect.
3. **Stability:** Keep slice order fixed. The discrete solver visits pairs once and later pairs see earlier corrections. For a missed fast collision, compare smaller steps over the same elapsed time, preserving force duration. Record residual overlap in stacks. Check actual tick delivery with `vonk-frame-loop` if isolated steps agree.

Run `cargo test --locked -p vonk-physics --test lib` from the workspace root. Report the first differing step, body pair and measured state. Distinguish a solver limitation from a regression before changing integration order.
