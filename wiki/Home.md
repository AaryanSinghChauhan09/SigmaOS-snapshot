# SigmaOS-snapshot

Btrfs system snapshot and rollback controller — create, list, restore, delete, diff, and clean snapshots with pacman hook integration.

## Overview

`SigmaOS-snapshot` — Btrfs system snapshot and rollback controller — create, list, restore, delete, diff, and clean snapshots with pacman hook integration. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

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

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
