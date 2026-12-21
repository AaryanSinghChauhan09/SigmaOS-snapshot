# SigmaOS-snapshot

SigmaOS component: **snapshot**.

## Overview
Snapshot manager for SigmaOS.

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

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
- [SigmaOS-btrfs-subvols](https://github.com/AaryanSinghChauhan09/SigmaOS-btrfs-subvols) — declared dependency
