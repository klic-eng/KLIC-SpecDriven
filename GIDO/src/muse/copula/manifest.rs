use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use super::fingerprint::Fingerprint;

/// Indexing manifest tracking state and fingerprints.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub last_full_index: Option<String>,
    pub fingerprints: Fingerprint,
    pub stats: ManifestStats,
    /// Reverse index: source file path → node IDs produced by that file.
    /// Used for incremental re-indexing to delete stale nodes before re-adding.
    #[serde(default)]
    pub file_nodes: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestStats {
    pub nodes: usize,
    pub edges: usize,
    pub sources_indexed: usize,
}

impl Default for ManifestStats {
    fn default() -> Self {
        Self {
            nodes: 0,
            edges: 0,
            sources_indexed: 0,
        }
    }
}

impl Manifest {
    pub fn new() -> Self {
        Self {
            version: "1.0.0".to_string(),
            last_full_index: None,
            fingerprints: Fingerprint::new(),
            stats: ManifestStats::default(),
            file_nodes: HashMap::new(),
        }
    }

    /// Load manifest from a JSON file, or create a new one if not found.
    pub fn load_or_create(path: &PathBuf) -> Self {
        if path.exists() {
            let content = std::fs::read_to_string(path).unwrap_or_default();
            serde_json::from_str(&content).unwrap_or_else(|_| Self::new())
        } else {
            Self::new()
        }
    }

    /// Save manifest to a JSON file.
    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Create manifest dir: {}", e))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Serialize manifest: {}", e))?;
        std::fs::write(path, json)
            .map_err(|e| format!("Write manifest: {}", e))
    }

    /// Update stats after indexing.
    pub fn update_stats(&mut self, nodes: usize, edges: usize, sources: usize) {
        self.stats.nodes = nodes;
        self.stats.edges = edges;
        self.stats.sources_indexed = sources;
        self.last_full_index = Some(chrono::Utc::now().to_rfc3339());
    }

    /// Record which nodes were produced by a source file.
    pub fn record_file_nodes(&mut self, source: &str, node_ids: Vec<String>) {
        self.file_nodes.insert(source.to_string(), node_ids);
    }

    /// Get node IDs produced by a source file.
    pub fn get_file_nodes(&self, source: &str) -> &[String] {
        self.file_nodes.get(source).map_or(&[], |v| v)
    }

    /// Remove the record for a source file.
    pub fn remove_file_nodes(&mut self, source: &str) {
        self.file_nodes.remove(source);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_new_manifest() {
        let m = Manifest::new();
        assert_eq!(m.version, "1.0.0");
        assert!(m.last_full_index.is_none());
        assert_eq!(m.stats.nodes, 0);
        assert_eq!(m.stats.edges, 0);
    }

    #[test]
    fn test_save_and_load() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("manifest.json");

        let mut m = Manifest::new();
        m.update_stats(42, 18, 6);
        m.save(&path).unwrap();

        let loaded = Manifest::load_or_create(&path);
        assert_eq!(loaded.stats.nodes, 42);
        assert_eq!(loaded.stats.edges, 18);
        assert_eq!(loaded.stats.sources_indexed, 6);
        assert!(loaded.last_full_index.is_some());
    }

    #[test]
    fn test_load_nonexistent_creates_new() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("no-such-file.json");

        let m = Manifest::load_or_create(&path);
        assert_eq!(m.version, "1.0.0");
        assert!(m.last_full_index.is_none());
    }

    #[test]
    fn test_load_corrupted_creates_new() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("bad.json");
        std::fs::write(&path, "not json").unwrap();

        let m = Manifest::load_or_create(&path);
        assert_eq!(m.version, "1.0.0");
    }
}
