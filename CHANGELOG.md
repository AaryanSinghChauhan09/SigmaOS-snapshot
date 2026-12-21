# Changelog

## Unreleased

### Added

- enforce snapshot retention and add prune command (2026-12-15, `6b48dc3`)
- Implement real tar.gz snapshots; fix restore stub + state panic (2026-12-07, `3a8a434`)
- Add CONTRIBUTING.md (2026-12-02, `4abd634`)
- Add SECURITY.md (2026-12-02, `ee8206b`)
- Add docs directory (2026-12-02, `3daa238`)
- Add CHANGELOG.md (2026-12-02, `c837858`)
- Add CI workflow and normalize formatting (2026-11-30, `28ab8e5`)
- Add missing component files (2026-11-30, `ad34d4d`)
- initial snapshot implementation (2026-11-30, `4a2a1ca`)

### Fixed

- add chrono dependency (2026-11-30, `cb23313`)

### Changed

- sigmaos-snapshot: validate target names in rollback/delete/diff (2026-12-07, `a30ad4f`)
- sigmaos-snapshot: sanitize desc in snap_name (path traversal); quote btrfs args (2026-12-07, `4ee456c`)
- Ignore cargo target directory (2026-12-01, `cb29330`)
- Initial SigmaOS-snapshot component (2026-11-29, `8f564cb`)
