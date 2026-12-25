---
name: vonk-foundations
description: Diagnose or change Vonk math precision and transform conventions, collection iterator ordering and ties, or string slicing and label formatting. Use vonk-query-contracts for shape results.
---

# Check a primitive in isolation

Reduce the caller's example to the smallest public operation that still differs. Keep the original input and compare against an independently computed result.

- **vonk-math:** Read the workspace math conventions and the shared family implementation. For composition, apply translation and a quarter turn to an off-origin point in both orders. Repeat with a direction to isolate translation. For inversion, test a singular control and an invertible diagonal matrix whose determinant exceeds `f32` range. Check the round trip with the family tolerance. Exercise every affected dimension when editing a shared macro.
- **vonk-collection:** Find the method through `CollectionExt` and check its family test. Use distinct payloads with equal keys, a repeated item and an empty iterator. Assert the documented winner, multiplicity and order separately. For grouped output check order within each group; only assert key iteration order when guaranteed. Exercise borrowed items to expose new ownership requirements.
- **vonk-string:** Identify whether the operation counts bytes, characters or words. Use `aé中` and a combining mark to check boundaries in `src/characters.test.rs`. Compare borrowed slices with the input range. Check display normalization in `src/labels.test.rs` separately from asset matching in `src/assets.test.rs`.

For changes to imports exposed to callers, check the owning `lib` test through the public root and any affected prelude.
