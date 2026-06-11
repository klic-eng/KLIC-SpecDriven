use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::ErrorKind;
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ManifestStats {
    pub nodes: usize,
    pub edges: usize,
    pub sources_indexed: usize,
}

impl Default for Manifest {
    fn default() -> Self {
        Self {
            version: "1.0.0".to_string(),
            last_full_index: None,
            fingerprints: Fingerprint::new(),
            stats: ManifestStats::default(),
            file_nodes: HashMap::new(),
        }
    }
}

impl Manifest {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load manifest from a JSON file, or create a new one if not found.
    pub fn load_or_create(path: &PathBuf) -> Self {
        if is_real_file(path) {
            let content = std::fs::read_to_string(path).unwrap_or_default();
            serde_json::from_str(&content).unwrap_or_else(|_| Self::new())
        } else {
            Self::new()
        }
    }

    /// Save manifest to a JSON file.
    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        writable_manifest_file(path)?;
        let json =
            serde_json::to_string_pretty(self).map_err(|e| format!("Serialize manifest: {}", e))?;
        std::fs::write(path, json).map_err(|e| format!("Write manifest: {}", e))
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

fn path_exists_no_follow(path: &std::path::Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &std::path::Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &std::path::Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_manifest_parent(path: &std::path::Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };

    if path_exists_no_follow(parent) {
        if is_real_dir(parent) {
            return Ok(());
        }
        return Err(format!(
            "Manifest dir is not a real directory: {}",
            parent.display()
        ));
    }

    std::fs::create_dir_all(parent).map_err(|e| format!("Create manifest dir: {}", e))?;
    if is_real_dir(parent) {
        Ok(())
    } else {
        Err(format!(
            "Manifest dir is not a real directory: {}",
            parent.display()
        ))
    }
}

fn writable_manifest_file(path: &std::path::Path) -> Result<(), String> {
    ensure_manifest_parent(path)?;

    match path.symlink_metadata() {
        Ok(_) if is_real_file(path) => Ok(()),
        Ok(_) => Err(format!(
            "Manifest path is not a real file: {}",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Check manifest path: {}", e)),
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

    #[cfg(unix)]
    #[test]
    fn load_or_create_ignores_symlinked_manifest_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let mut m = Manifest::new();
        m.update_stats(42, 18, 6);
        std::fs::write(outside.path(), serde_json::to_string(&m).unwrap()).unwrap();
        let path = dir.path().join("manifest.json");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        let loaded = Manifest::load_or_create(&path);

        assert_eq!(loaded.stats.nodes, 0);
        assert!(loaded.last_full_index.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn save_rejects_symlinked_manifest_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let path = dir.path().join("manifest.json");
        std::os::unix::fs::symlink(outside.path(), &path).unwrap();

        assert!(Manifest::new().save(&path).is_err());
    }
}
