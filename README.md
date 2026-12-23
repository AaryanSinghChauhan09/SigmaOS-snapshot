# SigmaOS-snapshot

SigmaOS component: **snapshot**.

## Overview
Btrfs system snapshot and rollback controller — create, list, restore, delete, diff, and clean snapshots with pacman hook integration.

## Commands

`sigmaos-snapshot` — Snapshot manager.

- create/list/remove/restore/path
- State persists under `$XDG_STATE_HOME/sigmaos/`.

## Scope & Sibling Components

This crate is the **snapshot metadata registry and command core** — it models
snapshot records (id/name/timestamp/size/path), persistence under
`$XDG_STATE_HOME/sigmaos/`, and the `sigmaos-snapshot` command surface.

Related but distinct components:

- **SigmaOS-timeshift** — the snapshot *engine*: rsync-style file backups and
  Btrfs subvolume snapshots with scheduling (the shipped `sigmaos-timeshift`
  tool).
- **SigmaOS-rollback** — *policy/orchestration*: decides when snapshots are
  taken (pre-update) and how restore-on-failure is triggered.
- The ISO also ships a bash `sigmaos-snapshot` (`usr/local/bin/`) that drives
  Btrfs subvolumes directly; this crate is the Rust-native core for the same
  command surface.

## What's next

- Declared next milestone: Scheduled snapshot automation
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
- [SigmaOS-btrfs-subvols](https://github.com/AaryanSinghChauhan09/SigmaOS-btrfs-subvols) — Btrfs subvolume and snapshot lifecycle manager.

## Debian-Track Readiness (Debian/Mint-style stability)

Snapshots are the Debian-track safety net for `apt` upgrades:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh`
      (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-snapshot`;
      `piuparts` + `autopkgtest` smoke green in CI.
- [ ] Keep snapshot hooks in sync with `apt` upgrade cycles; bump
      `COMPONENT.toml` `next_milestone` when a gate flips.
