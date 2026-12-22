# SigmaOS-snapshot Component Wiki

Btrfs system snapshot and rollback controller — create, list, restore, delete, diff, and clean snapshots with pacman hook integration

## Overview

Btrfs system snapshot and rollback controller — create, list, restore, delete, diff, and clean snapshots with pacman hook integration . **Kind:** system_tool · **Category:** sigmaos

**Provides:** `system_snapshots`

**Depends on:** `sigmaos-btrfs-subvols`

**License:** GPL-3.0-or-later · **Maturity:** Stable

**Test evidence:** Shell script syntax validated

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Scheduled snapshot automation

## Debian-Track Readiness (Debian/Mint-style stability)

Snapshots are the Debian-track safety net for `apt` upgrades:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-snapshot`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] Keep snapshot hooks in sync with `apt` upgrade cycles; bump `COMPONENT.toml` `next_milestone` when a gate flips.

## Maintenance & R&D (Debian-like stability)

- Track `snapper`/Btrfs tooling upstream and backport safe snapshot semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every snapshot subcommand vs. Debian/btrfs reference behavior, with exit-code fidelity notes.
- Regression watch: run snapshot tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible snapshot metadata (deterministic timestamps, content-addressed snapshot names) for bit-identical snapshots across rebuilds.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
