use std::env;
use std::fs;
use std::path::PathBuf;
fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/snapshot.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/snapshot.json"))
}
fn load() -> sigmaos_snapshot::SnapshotConfig {
    let path = state_path();
    if path.exists() {
        sigmaos_snapshot::SnapshotConfig::from_json(&fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|_| sigmaos_snapshot::SnapshotConfig::new())
    } else {
        sigmaos_snapshot::SnapshotConfig::new()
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
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-snapshot <command>\ncommands: create list remove restore path");
        return Ok(());
    }
    match args[0].as_str() {
        "create" => {
            let mut cfg = load();
            let id = chrono::Utc::now().to_rfc3339();
            cfg.add_snapshot(sigmaos_snapshot::Snapshot {
                id: id.clone(),
                name: format!("snapshot-{}", id),
                timestamp: id.clone(),
                size: 0,
                path: "/snap".to_string(),
            })?;
            save(&cfg)?;
            println!("snapshot '{}' created", id);
        }
        "list" => {
            for snap in load().list_snapshots() {
                println!("{}: {} ({})", snap.id, snap.name, snap.timestamp);
            }
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-snapshot remove <id>".into());
            }
            let mut cfg = load();
            cfg.snapshots.remove(&args[1]);
            save(&cfg)?;
            println!("snapshot '{}' removed", args[1]);
        }
        "restore" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-snapshot restore <id>".into());
            }
            println!("would restore snapshot '{}'", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
