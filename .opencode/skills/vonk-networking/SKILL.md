---
name: vonk-networking
description: Verify planar junction and segment edits, intersection splits and handle stability in vonk-network. Excludes multiplayer transport.
---
Read `crates/vonk-network/README.md` and the public edit contract. Draw two crossing segments plus a distant segment. Save original handles and coordinates. Compare incidence, endpoints, split results and unaffected handle lookups before and after one edit. Repeat at a shared endpoint and for a rejected operation. Assert invalidation only where specified.

Separate snapping inputs (vonk-placement) from topology and derived route caches (vonk-navigation). Keep adapters in consumers. Verify the owner's registered target and the isolated core network feature when exports change.
