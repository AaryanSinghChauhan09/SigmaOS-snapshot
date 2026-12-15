use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/snapshot.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/snapshot.json"))
}

fn snapshots_dir() -> PathBuf {
    dirs::data_local_dir()
        .map(|p| p.join("sigmaos/snapshots"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/snapshots"))
}

fn load() -> sigmaos_snapshot::SnapshotConfig {
    let path = state_path();
    if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| sigmaos_snapshot::SnapshotConfig::from_json(&s).ok())
            .unwrap_or_default()
    } else {
        sigmaos_snapshot::SnapshotConfig::default()
    }
}

fn save(cfg: &sigmaos_snapshot::SnapshotConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}

/// Create a real tar.gz snapshot of the given paths (default: $HOME).
/// The archive stores paths relative to `/` so restore can place them
/// back at their original locations.
fn cmd_create(paths: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let dir = snapshots_dir();
    fs::create_dir_all(&dir)?;

    let targets: Vec<String> = if paths.is_empty() {
        vec![env::var("HOME").unwrap_or_else(|_| "/root".into())]
    } else {
        paths.to_vec()
    };
    for t in &targets {
        if !Path::new(t).exists() {
            return Err(format!("snapshot source does not exist: {t}").into());
        }
    }

    let ts = chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let archive = dir.join(format!("sigmaos-{ts}.tar.gz"));

    let mut cmd = Command::new("tar");
    cmd.arg("-czf").arg(&archive).arg("-C").arg("/");
    for t in &targets {
        cmd.arg(t.trim_start_matches('/'));
    }
    let status = cmd.status()?;
    if !status.success() {
        let _ = fs::remove_file(&archive);
        return Err("tar failed while creating snapshot".into());
    }

    let size = fs::metadata(&archive)?.len();
    let id = ts.clone();
    let mut cfg = load();
    cfg.add_snapshot(sigmaos_snapshot::Snapshot {
        id: id.clone(),
        name: format!("snapshot-{ts}"),
        timestamp: chrono::Utc::now().to_rfc3339(),
        size,
        path: archive.display().to_string(),
    })?;
    // Retention: drop the oldest snapshots beyond max_snapshots and remove
    // their archives (Nix-generations-style keep-N policy).
    for old in cfg.prune() {
        let _ = fs::remove_file(&old.path);
    }
    save(&cfg)?;
    println!(
        "snapshot '{}' created ({} bytes, {} path(s))",
        id,
        size,
        targets.len()
    );
    Ok(())
}

/// Restore a snapshot archive into TARGET (default `/`).
/// GNU tar strips leading `/`, so members land at their recorded paths.
fn cmd_restore(
    cfg_snap: &sigmaos_snapshot::Snapshot,
    target: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let archive = Path::new(&cfg_snap.path);
    if !archive.exists() {
        return Err(format!("snapshot archive missing: {}", cfg_snap.path).into());
    }
    println!(
        "restoring '{}' ({} bytes) into {}",
        cfg_snap.id, cfg_snap.size, target
    );
    println!("archive contents preview:");
    let preview = Command::new("tar")
        .args(["-tzf", &cfg_snap.path])
        .output()?;
    let listing = String::from_utf8_lossy(&preview.stdout);
    for line in listing.lines().take(10) {
        println!("  {line}");
    }
    if listing.lines().count() > 10 {
        println!("  ... ({} entries total)", listing.lines().count());
    }

    let status = Command::new("tar")
        .arg("-xzf")
        .arg(&cfg_snap.path)
        .arg("-C")
        .arg(target)
        .status()?;
    if !status.success() {
        return Err(format!("restore failed for snapshot {}", cfg_snap.id).into());
    }
    println!("restore complete");
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!(
            "usage: sigmaos-snapshot <command>\ncommands: create [PATH...] list remove restore <id> [TARGET] prune path"
        );
        return Ok(());
    }
    match args[0].as_str() {
        "create" => cmd_create(&args[1..])?,
        "list" => {
            for snap in load().list_snapshots() {
                println!("{}: {} ({} bytes)", snap.id, snap.name, snap.size);
            }
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-snapshot remove <id>".into());
            }
            let mut cfg = load();
            if let Some(snap) = cfg.snapshots.remove(&args[1]) {
                let _ = fs::remove_file(&snap.path);
            }
            save(&cfg)?;
            println!("snapshot '{}' removed", args[1]);
        }
        "prune" => {
            let mut cfg = load();
            let dropped = cfg.prune();
            for old in &dropped {
                let _ = fs::remove_file(&old.path);
            }
            save(&cfg)?;
            println!("pruned {} snapshot(s)", dropped.len());
        }
        "restore" => {
            if args.len() < 2 {
                return Err("usage: sigmaos-snapshot restore <id> [TARGET]".into());
            }
            let cfg = load();
            let snap = cfg
                .snapshots
                .get(&args[1])
                .ok_or_else(|| format!("unknown snapshot: {}", args[1]))?;
            let target = args.get(2).map(String::as_str).unwrap_or("/");
            cmd_restore(snap, target)?;
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
