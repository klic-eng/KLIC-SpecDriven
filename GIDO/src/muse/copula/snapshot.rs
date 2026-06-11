use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::types::{CopulaEdge, CopulaNode};

/// A snapshot of the graph at a point in time.
#[derive(Debug, Serialize, Deserialize)]
pub struct GraphSnapshot {
    pub timestamp: String,
    pub nodes: Vec<CopulaNode>,
    pub edges: Vec<CopulaEdge>,
    pub node_count: usize,
    pub edge_count: usize,
}

/// Difference between two graph snapshots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphDiff {
    pub nodes_added: Vec<CopulaNode>,
    pub nodes_removed: Vec<String>,
    pub nodes_updated: Vec<NodeDiff>,
    pub edges_added: Vec<CopulaEdge>,
    pub edges_removed: Vec<String>,
    pub health_delta: f64,
}

/// A change to a single node field.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeDiff {
    pub node_id: String,
    pub field: String,
    pub before: String,
    pub after: String,
}

/// Manages graph snapshots for change tracking.
pub struct SnapshotManager {
    snapshot_dir: PathBuf,
}

impl SnapshotManager {
    /// Create a new manager pointing to the snapshot directory.
    pub fn new(snapshot_dir: PathBuf) -> Self {
        Self { snapshot_dir }
    }

    /// Save a snapshot of the current graph.
    pub fn save_snapshot(
        &self,
        nodes: &[CopulaNode],
        edges: &[CopulaEdge],
    ) -> Result<PathBuf, String> {
        ensure_snapshot_dir(&self.snapshot_dir)?;

        let timestamp = chrono::Utc::now().format("%Y-%m-%dT%H-%M-%S").to_string();
        let filename = format!("{}.json", timestamp);
        let path = self.snapshot_dir.join(&filename);
        writable_snapshot_file(&path)?;

        let snapshot = GraphSnapshot {
            timestamp: timestamp.clone(),
            nodes: nodes.to_vec(),
            edges: edges.to_vec(),
            node_count: nodes.len(),
            edge_count: edges.len(),
        };

        let json = serde_json::to_string_pretty(&snapshot)
            .map_err(|e| format!("Serialize snapshot: {}", e))?;

        std::fs::write(&path, json).map_err(|e| format!("Write snapshot: {}", e))?;

        Ok(path)
    }

    /// List recent snapshots, newest first.
    pub fn list_snapshots(&self, limit: usize) -> Vec<PathBuf> {
        if !is_real_dir_path(&self.snapshot_dir) {
            return vec![];
        }

        let mut entries: Vec<PathBuf> = std::fs::read_dir(&self.snapshot_dir)
            .ok()
            .map(|rd| {
                rd.flatten()
                    .filter(|e| {
                        e.file_type().map(|ft| ft.is_file()).unwrap_or(false)
                            && e.path()
                                .extension()
                                .map(|ext| ext == "json")
                                .unwrap_or(false)
                    })
                    .map(|e| e.path())
                    .collect()
            })
            .unwrap_or_default();

        entries.sort_by(|a, b| b.cmp(a));
        entries.truncate(limit);
        entries
    }

    /// Load a snapshot from a file.
    pub fn load_snapshot(&self, path: &Path) -> Result<GraphSnapshot, String> {
        existing_snapshot_file(path)?;
        let content = std::fs::read_to_string(path).map_err(|e| format!("Read snapshot: {}", e))?;
        serde_json::from_str(&content).map_err(|e| format!("Parse snapshot: {}", e))
    }

    /// Compute the diff between two snapshots.
    pub fn diff(&self, before: &GraphSnapshot, after: &GraphSnapshot) -> GraphDiff {
        let before_ids: std::collections::HashMap<&str, &CopulaNode> =
            before.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
        let after_ids: std::collections::HashMap<&str, &CopulaNode> =
            after.nodes.iter().map(|n| (n.id.as_str(), n)).collect();

        // Nodes added
        let nodes_added: Vec<CopulaNode> = after
            .nodes
            .iter()
            .filter(|n| !before_ids.contains_key(n.id.as_str()))
            .cloned()
            .collect();

        // Nodes removed
        let nodes_removed: Vec<String> = before
            .nodes
            .iter()
            .filter(|n| !after_ids.contains_key(n.id.as_str()))
            .map(|n| n.id.clone())
            .collect();

        // Nodes updated (compare key fields)
        let mut nodes_updated = Vec::new();
        for after_node in &after.nodes {
            if let Some(before_node) = before_ids.get(after_node.id.as_str()) {
                if before_node.confidence != after_node.confidence {
                    nodes_updated.push(NodeDiff {
                        node_id: after_node.id.clone(),
                        field: "confidence".to_string(),
                        before: format!("{:?}", before_node.confidence),
                        after: format!("{:?}", after_node.confidence),
                    });
                }
                if before_node.summary != after_node.summary {
                    nodes_updated.push(NodeDiff {
                        node_id: after_node.id.clone(),
                        field: "summary".to_string(),
                        before: before_node.summary.clone(),
                        after: after_node.summary.clone(),
                    });
                }
            }
        }

        // Edges
        let before_edge_ids: std::collections::HashSet<&str> =
            before.edges.iter().map(|e| e.id.as_str()).collect();
        let after_edge_ids: std::collections::HashSet<&str> =
            after.edges.iter().map(|e| e.id.as_str()).collect();

        let edges_added: Vec<CopulaEdge> = after
            .edges
            .iter()
            .filter(|e| !before_edge_ids.contains(e.id.as_str()))
            .cloned()
            .collect();

        let edges_removed: Vec<String> = before
            .edges
            .iter()
            .filter(|e| !after_edge_ids.contains(e.id.as_str()))
            .map(|e| e.id.clone())
            .collect();

        // Health delta: positive means improvement, negative means degradation
        let added_score = nodes_added.len() as f64 * 0.05;
        let removed_penalty = nodes_removed.len() as f64 * 0.1;
        let updated_bonus = nodes_updated.len() as f64 * 0.02;
        let edge_health = if edges_added.len() > edges_removed.len() {
            (edges_added.len() - edges_removed.len()) as f64 * 0.03
        } else {
            -((edges_removed.len() - edges_added.len()) as f64 * 0.05)
        };
        let health_delta = added_score + updated_bonus + edge_health - removed_penalty;

        GraphDiff {
            nodes_added,
            nodes_removed,
            nodes_updated,
            edges_added,
            edges_removed,
            health_delta,
        }
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file_path(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir_path(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn ensure_snapshot_dir(path: &Path) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir_path(path) {
            return Ok(());
        }
        return Err(format!(
            "Snapshot dir is not a real directory: {}",
            path.display()
        ));
    }

    std::fs::create_dir_all(path).map_err(|e| format!("Create snapshot dir: {}", e))?;
    if is_real_dir_path(path) {
        Ok(())
    } else {
        Err(format!(
            "Snapshot dir is not a real directory: {}",
            path.display()
        ))
    }
}

fn writable_snapshot_file(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(_) if is_real_file_path(path) => Ok(()),
        Ok(_) => Err(format!(
            "Snapshot path is not a real file: {}",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Check snapshot path: {}", e)),
    }
}

fn existing_snapshot_file(path: &Path) -> Result<(), String> {
    match path.symlink_metadata() {
        Ok(_) if is_real_file_path(path) => Ok(()),
        Ok(_) => Err(format!(
            "Snapshot path is not a real file: {}",
            path.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            Err(format!("Snapshot file not found: {}", path.display()))
        }
        Err(e) => Err(format!("Check snapshot path: {}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{Confidence, NodeType};
    use tempfile::TempDir;

    fn make_node(id: &str, summary: &str) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: format!("Node {}", id),
            node_type: NodeType::Spec,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: "test".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: summary.to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn make_edge(id: &str, src: &str, tgt: &str) -> CopulaEdge {
        CopulaEdge {
            id: id.to_string(),
            source: src.to_string(),
            target: tgt.to_string(),
            edge_type: crate::muse::copula::types::EdgeType::RelatedTo,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_save_and_list_snapshots() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        let nodes = vec![make_node("n1", "Test")];
        let edges = vec![make_edge("e1", "n1", "n2")];

        let path = mgr.save_snapshot(&nodes, &edges).unwrap();
        assert!(path.exists());

        let snapshots = mgr.list_snapshots(10);
        assert_eq!(snapshots.len(), 1);
    }

    #[test]
    fn test_load_snapshot() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        let nodes = vec![make_node("n1", "Test")];
        let path = mgr.save_snapshot(&nodes, &[]).unwrap();

        let loaded = mgr.load_snapshot(&path).unwrap();
        assert_eq!(loaded.node_count, 1);
        assert_eq!(loaded.nodes[0].id, "n1");
    }

    #[test]
    fn test_diff_added_nodes() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        let before = GraphSnapshot {
            timestamp: "t1".to_string(),
            nodes: vec![make_node("n1", "Old")],
            edges: vec![],
            node_count: 1,
            edge_count: 0,
        };
        let after = GraphSnapshot {
            timestamp: "t2".to_string(),
            nodes: vec![make_node("n1", "Old"), make_node("n2", "New")],
            edges: vec![],
            node_count: 2,
            edge_count: 0,
        };

        let diff = mgr.diff(&before, &after);
        assert_eq!(diff.nodes_added.len(), 1);
        assert_eq!(diff.nodes_added[0].id, "n2");
        assert!(diff.nodes_removed.is_empty());
    }

    #[test]
    fn test_diff_removed_nodes() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        let before = GraphSnapshot {
            timestamp: "t1".to_string(),
            nodes: vec![make_node("n1", "A"), make_node("n2", "B")],
            edges: vec![],
            node_count: 2,
            edge_count: 0,
        };
        let after = GraphSnapshot {
            timestamp: "t2".to_string(),
            nodes: vec![make_node("n1", "A")],
            edges: vec![],
            node_count: 1,
            edge_count: 0,
        };

        let diff = mgr.diff(&before, &after);
        assert_eq!(diff.nodes_removed.len(), 1);
        assert_eq!(diff.nodes_removed[0], "n2");
        assert!(diff.nodes_added.is_empty());
    }

    #[test]
    fn test_diff_updated_nodes() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        let before = GraphSnapshot {
            timestamp: "t1".to_string(),
            nodes: vec![make_node("n1", "Old summary")],
            edges: vec![],
            node_count: 1,
            edge_count: 0,
        };
        let mut after_node = make_node("n1", "New summary");
        after_node.confidence = Confidence::Inferred;
        let after = GraphSnapshot {
            timestamp: "t2".to_string(),
            nodes: vec![after_node],
            edges: vec![],
            node_count: 1,
            edge_count: 0,
        };

        let diff = mgr.diff(&before, &after);
        assert_eq!(diff.nodes_updated.len(), 2); // summary + confidence
    }

    #[test]
    fn test_diff_edges() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        let before = GraphSnapshot {
            timestamp: "t1".to_string(),
            nodes: vec![],
            edges: vec![make_edge("e1", "a", "b")],
            node_count: 0,
            edge_count: 1,
        };
        let after = GraphSnapshot {
            timestamp: "t2".to_string(),
            nodes: vec![],
            edges: vec![make_edge("e1", "a", "b"), make_edge("e2", "c", "d")],
            node_count: 0,
            edge_count: 2,
        };

        let diff = mgr.diff(&before, &after);
        assert_eq!(diff.edges_added.len(), 1);
        assert!(diff.edges_removed.is_empty());
    }

    #[test]
    fn test_list_snapshots_empty() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());
        assert!(mgr.list_snapshots(10).is_empty());
    }

    #[test]
    fn test_list_snapshots_respects_limit() {
        let dir = TempDir::new().unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        // Use distinct filenames to avoid timestamp collisions
        for i in 0..5 {
            let filename = format!("2026-04-1{}T00-00-00.json", i);
            let path = mgr.snapshot_dir.join(&filename);
            std::fs::create_dir_all(&mgr.snapshot_dir).unwrap();
            std::fs::write(&path, "{}").unwrap();
        }

        let snapshots = mgr.list_snapshots(3);
        assert_eq!(snapshots.len(), 3);
    }

    #[cfg(unix)]
    #[test]
    fn save_snapshot_rejects_symlinked_snapshot_dir() {
        let root = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();
        let snapshot_dir = root.path().join("snapshots");
        std::os::unix::fs::symlink(outside.path(), &snapshot_dir).unwrap();
        let mgr = SnapshotManager::new(snapshot_dir);

        assert!(mgr.save_snapshot(&[], &[]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn list_snapshots_skips_symlinked_snapshot_files() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let link = dir.path().join("2026-04-12T00-00-00.json");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        assert!(mgr.list_snapshots(10).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn load_snapshot_rejects_symlinked_snapshot_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            outside.path(),
            r#"{"timestamp":"t","nodes":[],"edges":[],"node_count":0,"edge_count":0}"#,
        )
        .unwrap();
        let link = dir.path().join("snapshot.json");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        let mgr = SnapshotManager::new(dir.path().to_path_buf());

        assert!(mgr.load_snapshot(&link).is_err());
    }
}
