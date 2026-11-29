# SigmaOS-snapshot

Btrfs system snapshot and rollback controller for SigmaOS — create, list,
restore, delete, diff, and clean snapshots, with pacman hook integration
and subvolume rollbacks.

- **Category:** Storage
- **Kind:** system_tool
- **Language:** Bash

## Usage

```sh
sigmaos-snapshot create [description] [--read-write]
sigmaos-snapshot list [--json]
sigmaos-snapshot rollback <snapshot-name-or-id>
sigmaos-snapshot delete <snapshot-name-or-id>
sigmaos-snapshot diff <snapshot-name-or-id>
sigmaos-snapshot clean [--keep <count>]
sigmaos-snapshot hook <pre|post> [description]
sigmaos-snapshot status
```

Snapshots are stored as Btrfs subvolumes/snapshots and can be rolled back
before boot for system recovery. Pacman hooks can trigger automatic
pre/post-transaction snapshots.

## Build & Test

```sh
bash -n sigmaos-snapshot
./sigmaos-snapshot status
```

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [[SigmaOS-btrfs-subvols]] - Btrfs subvolume manager
- [[SigmaOS-timeshift]] - Snapshot scheduling tool
- [[SigmaOS-ab-boot]] - A/B boot slots
- [[SigmaOS-generations]] - System generations
