# vonk-asset changelog

## Unreleased

### Changed

- Updated package compression and bounded decompression to miniz_oxide 0.9.1 while retaining the zlib archive format.

### Changed

- Updated the package compression dependency to miniz_oxide 0.9.1. The archive format is unchanged.

### Added

- `FileWatch` debounces file edits, deletions and recovery. `Catalog::reload_files`
  commits multiple sources and their dependent resources together.

- Tests and benchmarks fill a shared 1,024-byte budget with indices and
  an RGB palette. Tests check copy ownership, case-sensitive lookup and
  a successful retry after the first excess byte.

- Deterministic VPKZ v1 compression and bounded expansion of VPAK archives.

- `pack` resolves explicit dependencies into deterministic VPAK v1 archives.
  `Package::open` verifies the checksum and manifest before exposing borrowed payloads.

- Catalog tests verify named handles and repeated dependency reads across
  reloads. Dependency timing excludes catalog installation and decoding setup.

- Typed handles and a source-budgeted catalog support background reads and
  atomic reimport of changed assets and their dependents.

- Guidance on choosing between buffered and streamed asset loading. Added a
  [benchmark target](benches/vonk-asset/main.rs).

- [Loading guide](README.md) showing how resources share a byte budget.

## Development history

- 2026-12-25 (`0ae1ed9`): Hardened bounded loading against readers reporting more bytes than fit in the supplied buffer.
- 2026-12-25 (`9deeb92`): Added named resources and limits on asset loading.
