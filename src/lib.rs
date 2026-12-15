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
    /// Removes the oldest snapshots beyond `max_snapshots`, keeping the
    /// newest entries (snapshot ids are timestamps, so id order is age
    /// order). Returns the dropped snapshots so callers can delete their
    /// archives.
    pub fn prune(&mut self) -> Vec<Snapshot> {
        let overflow = self
            .snapshots
            .len()
            .saturating_sub(self.max_snapshots as usize);
        if overflow == 0 {
            return Vec::new();
        }
        let mut ids: Vec<String> = self.snapshots.keys().cloned().collect();
        ids.sort();
        ids.into_iter()
            .take(overflow)
            .filter_map(|id| self.snapshots.remove(&id))
            .collect()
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

    #[test]
    fn test_prune_keps_newest_max_snapshots() {
        // Arrange
        let mut cfg = SnapshotConfig {
            max_snapshots: 2,
            ..SnapshotConfig::new()
        };
        for id in ["20240101-000000", "20240102-000000", "20240103-000000"] {
            cfg.add_snapshot(Snapshot {
                id: id.to_string(),
                name: format!("snap-{id}"),
                timestamp: id.to_string(),
                size: 1,
                path: format!("/snap/{id}"),
            })
            .unwrap();
        }

        // Act
        let dropped = cfg.prune();

        // Assert — oldest id dropped, newest two kept
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].id, "20240101-000000");
        assert_eq!(cfg.list_snapshots().len(), 2);
        assert!(cfg.snapshots.contains_key("20240103-000000"));
    }

    #[test]
    fn test_prune_noop_under_limit() {
        // Arrange
        let mut cfg = SnapshotConfig::new();
        cfg.add_snapshot(Snapshot {
            id: "1".to_string(),
            name: "only".to_string(),
            timestamp: "t".to_string(),
            size: 0,
            path: "/snap/1".to_string(),
        })
        .unwrap();

        // Act + Assert
        assert!(cfg.prune().is_empty());
        assert_eq!(cfg.list_snapshots().len(), 1);
    }
}
