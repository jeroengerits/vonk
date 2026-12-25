---
name: vonk-query-contracts
description: Diagnose, change or review Vonk shape queries, spatial candidate selection and collision results, including test assertions. Use for missed hits, duplicate candidates, touching boundaries, ray distances and contact normals. Skip routine imports, formatting, documentation typos and standalone math.
---

# Diagnose a Vonk query

Paths below start at the workspace root. Read only the branch relevant to the observation. Use `README.md#imports` and the owning crate's `src/lib.rs` to resolve unfamiliar operations, including geometry traits on math types.

Record the inputs, expected result and actual result. Distinguish an error, a miss and an absent optional value. If the report lacks a reproducer, propose the smallest distinguishing fixture and say what remains unknown.

## A pair disappears

1. Freeze the same two shapes, transforms, IDs and query settings at one instant. For a boundary case use two unit boxes sharing an edge and a separated control.
2. Inspect the raw candidate IDs before filtering. Independently run the exact predicate directly on the same pair, even if the candidate is absent. A pipeline trace alone cannot show what the skipped predicate would return.
3. If an expected ID is missing, compare the indexed bounds with the query bounds and check updates before changing the index. If the ID is present and the exact result disagrees with the shape contract, isolate that predicate. Overlapping bounds can contain disjoint shapes. If both stages pass, inspect downstream filters such as a positive-depth requirement. Report separate failures if both stages fail.

Keep cross-stage regression fixtures in collision tests or examples. `vonk-spatial` is a development dependency of `vonk-collision` only.

## Select an assertion

- **Candidates:** Check `crates/vonk-spatial/src/spatial.rs` (`AabbQuery`) and `src/spatial.test.rs` in that crate. Touching and flat bounds count. Compare sorted raw IDs with an independently derived, unique expected list. Preserve multiplicity: a set alone hides repeated IDs. An explicit duplicate check diagnoses repeated output; internal visits require separate evidence.
- **Rays:** Check `crates/vonk-geometry/README.md` and `crates/vonk-geometry/src/bounds.test.rs`. Test `intersects_ray` separately from `ray_intersection`. A forward hit beyond the representable distance can return `true` and `None`. Check grazing, a representable hit and a miss before changing precision or tolerances. Verify the actual shape or wrapper's contract.
- **Contacts:** Check `crates/vonk-collision/README.md` and `crates/vonk-collision/src/query.test.rs`. Touching counts; distinguish intersection from positive penetration. For coincident centers or symmetric features, check repeatability for fixed inputs and a unit normal. Apply `normal * depth` to B and verify contact with no remaining positive depth within the fixture's tolerance. A separate asymmetric fixture can catch reversed orientation. Avoid pinning a fallback axis.

## Finish at the owning boundary

Cite the public contract and a test that actually asserts it. Flag conflicts before changing semantics. For review, give a counterexample or a check that distinguishes the alternatives and state what remains unverified.

For implementation, reproduce the failure in the owner's `src/<module>.test.rs` before fixing it. Match the file to its `[[test]]` entry in `Cargo.toml`. Run `cargo test --locked -p <package> --test <module>` and the affected package tests. Follow root `AGENTS.md` for exports, new targets and benchmark permissions.
