---
name: vonk-foundations
description: Diagnose or change Vonk math precision and transform conventions, collection iterator ordering and ties, or string slicing and label formatting. Use vonk-query-contracts for shape results.
---

# Check a primitive in isolation

## Math conventions

- `crates/vonk-math/src/geometry.rs` owns isometries, bases and projections. Edit shared dimension macros in `vectors.rs`, `matrices.rs`, `transforms.rs` and `affines.rs`.
- Matrices store rows and act on column vectors. Matrix, rotation and affine products apply the right operand first. Matrices and raw quaternions default to zero; unit quaternions, transforms and affine maps default to `IDENTITY`.
- `Radians` preserves complete turns. Pass it to `Vector2::rotate_angle`, `Matrix2::from_angle` and `Matrix3`/`Matrix4` axis constructors `from_angle_x/y/z`. Keep raw `f32` rotation methods and `Vector2::rotate_sin_cos(angle.sin_cos())`. Quaternions use `[x, y, z, w]`; `UnitQuaternion` enforces unit length for right-handed rotations.
- `Transform2/3` apply local scale → rotation → translation. Compose or invert via `to_affine()` to retain shear. Use `Point2/3` for positions and `Vector2/3` for directions where supported; only points receive translation.
- Preserve `f64` intermediates in geometry, products and inversion. Never gate `try_inverse()` on the public `f32` determinant: it can overflow or underflow for an invertible matrix.

## Diagnosis

Reduce the caller's example to the smallest public operation that still differs. Keep the original input and compare against an independently computed result.

- **vonk-math:** Read the shared family implementation. For composition, apply translation and a quarter turn to an off-origin point in both orders. Repeat with a direction to isolate translation. For inversion, test a singular control and an invertible diagonal matrix whose determinant exceeds `f32` range. Check the round trip with the family tolerance. Exercise every affected dimension when editing a shared macro.
- **vonk-collection:** Find the method through `CollectionExt` and check its family test. Use distinct payloads with equal keys, a repeated item and an empty iterator. Assert the documented winner, multiplicity and order separately. For grouped output check order within each group; only assert key iteration order when guaranteed. Exercise borrowed items to expose new ownership requirements.
- **vonk-string:** Identify whether the operation counts bytes, characters or words. Use `aé中` and a combining mark to check boundaries in `src/characters.test.rs`. Compare borrowed slices with the input range. Check display normalization in `src/labels.test.rs` separately from asset matching in `src/assets.test.rs`.

For changes to imports exposed to callers, check the owning `lib` test through the public root and any affected prelude.
