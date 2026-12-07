//! SigmaOS snapshot manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum SnapshotError {
    InvalidSnapshot(String),
}
impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSnapshot(e) => write!(f, "invalid snapshot: {e}"),
        }
    }
}
impl std::error::Error for SnapshotError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub name: String,
    pub timestamp: String,
    pub size: u64,
    pub path: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SnapshotConfig {
    pub max_snapshots: u32,
    pub snapshots: BTreeMap<String, Snapshot>,
}

impl Default for SnapshotConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl SnapshotConfig {
    pub fn new() -> Self {
        Self {
            max_snapshots: 10,
            snapshots: BTreeMap::new(),
        }
    }
    pub fn add_snapshot(&mut self, snapshot: Snapshot) -> Result<(), SnapshotError> {
        if snapshot.name.is_empty() {
            return Err(SnapshotError::InvalidSnapshot("name empty".into()));
        }
        self.snapshots.insert(snapshot.id.clone(), snapshot);
        Ok(())
    }
    pub fn list_snapshots(&self) -> Vec<&Snapshot> {
        self.snapshots.values().collect()
    }
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_snapshot() {
        let mut cfg = SnapshotConfig::new();
        cfg.add_snapshot(Snapshot {
            id: "1".to_string(),
            name: "backup".to_string(),
            timestamp: "2024-01-01".to_string(),
            size: 1000000,
            path: "/snap/1".to_string(),
        })
        .unwrap();
        assert_eq!(cfg.list_snapshots().len(), 1);
    }
}
