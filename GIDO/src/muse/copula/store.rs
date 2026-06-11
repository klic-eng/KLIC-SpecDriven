use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::types::{CopulaEdge, CopulaNode, NodeFilter};
use crate::muse::memvid_store::MuseStore;
use crate::muse::shared_store::shared_muse_store;

const COPOULA_SCOPE: &str = "gido://copula/";

/// Persistent store for Copula knowledge graph nodes and edges.
///
/// Backed by MuseStore (memvid) using the `gido://copula/` scope.
/// Maintains an in-memory index for fast queries.
#[derive(Clone)]
pub struct CopulaStore {
    muse: Arc<MuseStore>,
    nodes: HashMap<String, CopulaNode>,
    edges: HashMap<String, CopulaEdge>,
    loaded: bool,
    skipped_entries: usize,
}

impl CopulaStore {
    /// Create a new CopulaStore using the shared MuseStore singleton.
    pub async fn new() -> Result<Self, String> {
        let muse = shared_muse_store()?;
        let mut store = Self {
            muse,
            nodes: HashMap::new(),
            edges: HashMap::new(),
            loaded: false,
            skipped_entries: 0,
        };
        store.load().await?;
        Ok(store)
    }

    /// Create a CopulaStore by recreating the backing muse file.
    ///
    /// Used when the existing file hits capacity limits and tombstone-based
    /// clear is not possible. Deletes the old file and starts fresh.
    pub async fn new_recreate() -> Result<Self, String> {
        let path = crate::gido_paths::muse_memvid();

        // Step 1: Drop the singleton first (releases file handle)
        {
            let mut guard = crate::muse::shared_store::SHARED_MUSE
                .lock()
                .map_err(|e| format!("Lock poisoned: {}", e))?;
            *guard = None;
        }

        // Step 2: Delete the old file
        remove_file_if_real(&path).map_err(|e| format!("Remove old muse file: {}", e))?;

        // Step 3: Reopen — shared_muse_store() will call open_or_create → create
        Self::new().await
    }

    /// Create a CopulaStore from a specific MuseStore instance (for testing).
    pub async fn from_store(muse: Arc<MuseStore>) -> Result<Self, String> {
        let mut store = Self {
            muse,
            nodes: HashMap::new(),
            edges: HashMap::new(),
            loaded: false,
            skipped_entries: 0,
        };
        store.load().await?;
        Ok(store)
    }

    // ── Node CRUD ──────────────────────────────────────────

    pub async fn add_node(&mut self, node: &CopulaNode) -> Result<(), String> {
        let content = serde_json::to_vec(node).map_err(|e| format!("Serialize node: {}", e))?;
        self.muse
            .put_and_commit(&node.id, &node.label, &content, vec![])
            .await?;
        self.nodes.insert(node.id.clone(), node.clone());
        Ok(())
    }

    pub fn get_node(&self, id: &str) -> Option<&CopulaNode> {
        self.nodes.get(id)
    }

    pub fn query_nodes(&self, filter: &NodeFilter) -> Vec<&CopulaNode> {
        self.nodes
            .values()
            .filter(|n| {
                if let Some(ref nt) = filter.node_type {
                    if n.node_type != *nt {
                        return false;
                    }
                }
                if let Some(ref c) = filter.community {
                    if n.community.as_deref() != Some(c.as_str()) {
                        return false;
                    }
                }
                if let Some(ref t) = filter.tier {
                    if n.tier.as_deref() != Some(t.as_str()) {
                        return false;
                    }
                }
                if let Some(min) = filter.min_confidence {
                    if n.confidence_score < min {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    /// Remove a node by ID (tombstone — marks as removed in memory and persisted).
    pub async fn remove_node(&mut self, id: &str) -> Result<(), String> {
        if !self.nodes.contains_key(id) {
            return Err(format!("Node not found: {}", id));
        }
        // Persist tombstone FIRST — if this fails, in-memory state is unchanged
        let tombstone = b"{\"__tombstone__\":true}";
        self.muse
            .put_and_commit(id, "__tombstone__", tombstone, vec![])
            .await?;
        // Only remove from memory after successful persist
        self.nodes.remove(id);
        Ok(())
    }

    // ── Edge CRUD ──────────────────────────────────────────

    /// Add multiple nodes in a single WAL transaction.
    ///
    /// Uses `put` (no commit) per node, then a single `commit` at the end.
    /// Rebuilds scope index after commit so subsequent loads can find the nodes.
    pub async fn add_nodes_bulk(&mut self, nodes: &[CopulaNode]) -> Result<usize, String> {
        for node in nodes {
            let content = serde_json::to_vec(node)
                .map_err(|e| format!("Serialize node {}: {}", node.id, e))?;
            self.muse
                .put(&node.id, &node.label, &content, vec![])
                .await?;
            self.nodes.insert(node.id.clone(), node.clone());
        }
        self.muse.commit().await?;
        // Rebuild scope index with correct post-commit frame IDs
        self.muse.rebuild_scope_index().await?;
        Ok(nodes.len())
    }

    /// Add multiple edges in a single WAL transaction.
    ///
    /// Same pattern as `add_nodes_bulk` — one commit for all edges,
    /// then scope index rebuild.
    pub async fn add_edges_bulk(&mut self, edges: &[CopulaEdge]) -> Result<usize, String> {
        for edge in edges {
            let uri = if edge.id.starts_with(COPOULA_SCOPE) {
                edge.id.clone()
            } else {
                format!("{}edge/{}", COPOULA_SCOPE, edge.id)
            };
            let content = serde_json::to_vec(edge)
                .map_err(|e| format!("Serialize edge {}: {}", edge.id, e))?;
            self.muse
                .put(
                    &uri,
                    &format!("edge:{:?}", edge.edge_type),
                    &content,
                    vec![],
                )
                .await?;
            self.edges.insert(edge.id.clone(), edge.clone());
        }
        self.muse.commit().await?;
        // Rebuild scope index with correct post-commit frame IDs
        self.muse.rebuild_scope_index().await?;
        Ok(edges.len())
    }

    pub async fn add_edge(&mut self, edge: &CopulaEdge) -> Result<(), String> {
        let uri = if edge.id.starts_with(COPOULA_SCOPE) {
            edge.id.clone()
        } else {
            format!("{}edge/{}", COPOULA_SCOPE, edge.id)
        };
        let content = serde_json::to_vec(edge).map_err(|e| format!("Serialize edge: {}", e))?;
        self.muse
            .put_and_commit(
                &uri,
                &format!("edge:{:?}", edge.edge_type),
                &content,
                vec![],
            )
            .await?;
        self.edges.insert(edge.id.clone(), edge.clone());
        Ok(())
    }

    pub fn get_edges(&self, node_id: &str) -> Vec<&CopulaEdge> {
        self.edges
            .values()
            .filter(|e| e.source == node_id || e.target == node_id)
            .collect()
    }

    /// Remove an edge by ID (tombstone — persisted).
    pub async fn remove_edge(&mut self, id: &str) -> Result<(), String> {
        if !self.edges.contains_key(id) {
            return Err(format!("Edge not found: {}", id));
        }
        // Persist tombstone FIRST
        let tombstone = b"{\"__tombstone__\":true}";
        self.muse
            .put_and_commit(id, "__tombstone__", tombstone, vec![])
            .await?;
        self.edges.remove(id);
        Ok(())
    }

    /// Clear all copula nodes and edges from memory and persist tombstones.
    ///
    /// If tombstone writes fail due to capacity, returns an error so the caller
    /// can decide to recreate the file. Otherwise returns the tombstone counts.
    pub async fn clear(&mut self) -> Result<(usize, usize), String> {
        let mut nodes_tombstoned = 0usize;
        let mut edges_tombstoned = 0usize;

        if !self
            .try_tombstone_all(&mut nodes_tombstoned, &mut edges_tombstoned)
            .await
        {
            // Tombstone writes failed — return error so caller can recreate file
            return Err("Capacity exceeded — cannot tombstone existing data".to_string());
        }

        // Clear in-memory state
        self.nodes.clear();
        self.edges.clear();
        self.loaded = true;

        Ok((nodes_tombstoned, edges_tombstoned))
    }

    /// Try to tombstone all existing entries. Returns false on failure.
    async fn try_tombstone_all(&mut self, nodes_out: &mut usize, edges_out: &mut usize) -> bool {
        let tombstone = b"{\"__tombstone__\":true}";

        for (id, _) in self.nodes.drain() {
            if self
                .muse
                .put(&id, "__tombstone__", tombstone, vec![])
                .await
                .is_err()
            {
                return false;
            }
            *nodes_out += 1;
        }
        for (id, _) in self.edges.drain() {
            let uri = if id.starts_with(COPOULA_SCOPE) {
                id.clone()
            } else {
                format!("{}edge/{}", COPOULA_SCOPE, id)
            };
            if self
                .muse
                .put(&uri, "__tombstone__", tombstone, vec![])
                .await
                .is_err()
            {
                return false;
            }
            *edges_out += 1;
        }

        if *nodes_out + *edges_out > 0
            && (self.muse.commit().await.is_err() || self.muse.rebuild_scope_index().await.is_err())
        {
            return false;
        }
        true
    }

    // ── Bulk access ────────────────────────────────────────

    pub fn all_nodes(&self) -> Vec<&CopulaNode> {
        self.nodes.values().collect()
    }

    pub fn all_edges(&self) -> Vec<&CopulaEdge> {
        self.edges.values().collect()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Number of entries skipped during load due to deserialization failure.
    pub fn skipped_entries(&self) -> usize {
        self.skipped_entries
    }

    /// Delete nodes by source file and their connected edges.
    ///
    /// Used for incremental re-indexing: removes stale nodes from a changed file,
    /// plus any edges connected to those nodes.
    /// Returns (nodes_removed, edges_removed).
    pub async fn delete_by_source(
        &mut self,
        node_ids: &[String],
    ) -> Result<(usize, usize), String> {
        let node_set: std::collections::HashSet<&String> = node_ids.iter().collect();

        // Find edges connected to any of these nodes
        let edges_to_remove: Vec<String> = self
            .edges
            .iter()
            .filter(|(_, edge)| node_set.contains(&edge.source) || node_set.contains(&edge.target))
            .map(|(id, _)| id.clone())
            .collect();

        let edges_removed = edges_to_remove.len();

        // Remove edges (tombstone each)
        for edge_id in &edges_to_remove {
            self.remove_edge(edge_id).await?;
        }

        // Remove nodes (tombstone each)
        let mut nodes_removed = 0;
        for node_id in node_ids {
            if self.nodes.contains_key(node_id) {
                self.remove_node(node_id).await?;
                nodes_removed += 1;
            }
        }

        Ok((nodes_removed, edges_removed))
    }

    // ── Internal ───────────────────────────────────────────

    async fn load(&mut self) -> Result<(), String> {
        if self.loaded {
            return Ok(());
        }

        let entries = self.muse.get_json_by_scope(COPOULA_SCOPE).await?;
        for value in entries {
            // Skip tombstoned entries
            if value.get("__tombstone__").is_some() {
                continue;
            }
            // Try as node first (has node_type field), then as edge
            if let Ok(node) = serde_json::from_value::<CopulaNode>(value.clone()) {
                self.nodes.insert(node.id.clone(), node);
            } else if let Ok(edge) = serde_json::from_value::<CopulaEdge>(value) {
                self.edges.insert(edge.id.clone(), edge);
            } else {
                self.skipped_entries += 1;
            }
        }

        self.loaded = true;
        Ok(())
    }
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn remove_file_if_real(path: &Path) -> Result<bool, String> {
    if !path_exists_no_follow(path) {
        return Ok(false);
    }
    if !is_real_file(path) {
        return Err(format!("path is not a real file: {}", path.display()));
    }
    std::fs::remove_file(path)
        .map(|_| true)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::copula::types::{Confidence, EdgeType, NodeType};
    use tempfile::TempDir;

    fn tmp_store() -> (TempDir, Arc<MuseStore>) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test.muse");
        let store = MuseStore::create(path).unwrap();
        (dir, Arc::new(store))
    }

    #[cfg(unix)]
    #[test]
    fn remove_file_if_real_rejects_symlinked_file() {
        let dir = TempDir::new().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let link = dir.path().join("knowledge.muse");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        assert!(remove_file_if_real(&link).is_err());
        assert!(outside.path().exists());
    }

    fn sample_node(id: &str) -> CopulaNode {
        CopulaNode {
            id: id.to_string(),
            label: "Test node".to_string(),
            node_type: NodeType::Spec,
            confidence: Confidence::Extracted,
            confidence_score: 1.0,
            source: ".gido/specs/test/requirements.md".to_string(),
            domain: "core".to_string(),
            community: None,
            tier: Some("mvp".to_string()),
            summary: "Test summary".to_string(),
            fingerprint: None,
            created_at: "2026-04-12T00:00:00Z".to_string(),
            updated_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    fn sample_edge(id: &str, source: &str, target: &str) -> CopulaEdge {
        CopulaEdge {
            id: id.to_string(),
            source: source.to_string(),
            target: target.to_string(),
            edge_type: EdgeType::DependsOn,
            confidence: Confidence::Inferred,
            confidence_score: 0.6,
            evidence: Some("Test evidence".to_string()),
            created_at: "2026-04-12T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn test_add_and_get_node() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let node = sample_node("gido://copula/spec/TEST-001");
        store.add_node(&node).await.unwrap();

        let retrieved = store.get_node("gido://copula/spec/TEST-001").unwrap();
        assert_eq!(retrieved.label, "Test node");
        assert_eq!(retrieved.node_type, NodeType::Spec);
        assert_eq!(retrieved.confidence, Confidence::Extracted);
    }

    #[tokio::test]
    async fn test_get_nonexistent_node() {
        let (_dir, muse) = tmp_store();
        let store = CopulaStore::from_store(muse).await.unwrap();

        assert!(store.get_node("gido://copula/spec/NOPE").is_none());
    }

    #[tokio::test]
    async fn test_remove_node() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let node = sample_node("gido://copula/spec/TEST-002");
        store.add_node(&node).await.unwrap();
        assert_eq!(store.node_count(), 1);

        store
            .remove_node("gido://copula/spec/TEST-002")
            .await
            .unwrap();
        assert_eq!(store.node_count(), 0);
        assert!(store.get_node("gido://copula/spec/TEST-002").is_none());
    }

    #[tokio::test]
    async fn test_remove_nonexistent_node() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        assert!(store.remove_node("nonexistent").await.is_err());
    }

    #[tokio::test]
    async fn test_add_and_get_edges() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let edge = sample_edge("edge-001", "gido://copula/spec/A", "gido://copula/spec/B");
        store.add_edge(&edge).await.unwrap();

        let edges = store.get_edges("gido://copula/spec/A");
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].edge_type, EdgeType::DependsOn);

        let edges_target = store.get_edges("gido://copula/spec/B");
        assert_eq!(edges_target.len(), 1);
    }

    #[tokio::test]
    async fn test_remove_edge() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let edge = sample_edge("edge-002", "gido://copula/spec/X", "gido://copula/spec/Y");
        store.add_edge(&edge).await.unwrap();

        store.remove_edge("edge-002").await.unwrap();
        assert_eq!(store.edge_count(), 0);
    }

    #[tokio::test]
    async fn test_query_nodes_by_type() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let spec_node = sample_node("gido://copula/spec/SPEC-001");
        let mut code_node = sample_node("gido://copula/code/auth.rs::login");
        code_node.node_type = NodeType::Code;

        store.add_node(&spec_node).await.unwrap();
        store.add_node(&code_node).await.unwrap();

        let filter = NodeFilter {
            node_type: Some(NodeType::Spec),
            ..Default::default()
        };
        let results = store.query_nodes(&filter);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].node_type, NodeType::Spec);
    }

    #[tokio::test]
    async fn test_query_nodes_by_tier() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let mvp_node = sample_node("gido://copula/spec/MVP-001");
        let mut core_node = sample_node("gido://copula/spec/CORE-001");
        core_node.tier = Some("core".to_string());

        store.add_node(&mvp_node).await.unwrap();
        store.add_node(&core_node).await.unwrap();

        let filter = NodeFilter {
            tier: Some("mvp".to_string()),
            ..Default::default()
        };
        let results = store.query_nodes(&filter);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].tier.as_deref(), Some("mvp"));
    }

    #[tokio::test]
    async fn test_query_nodes_by_confidence() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let extracted = sample_node("gido://copula/spec/EXT-001");
        let mut inferred = sample_node("gido://copula/spec/INF-001");
        inferred.confidence = Confidence::Inferred;
        inferred.confidence_score = 0.6;

        store.add_node(&extracted).await.unwrap();
        store.add_node(&inferred).await.unwrap();

        let filter = NodeFilter {
            min_confidence: Some(0.8),
            ..Default::default()
        };
        let results = store.query_nodes(&filter);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].confidence_score, 1.0);
    }

    #[tokio::test]
    async fn test_all_nodes_and_edges() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        store
            .add_node(&sample_node("gido://copula/spec/A"))
            .await
            .unwrap();
        store
            .add_node(&sample_node("gido://copula/spec/B"))
            .await
            .unwrap();
        store
            .add_edge(&sample_edge(
                "edge-1",
                "gido://copula/spec/A",
                "gido://copula/spec/B",
            ))
            .await
            .unwrap();

        assert_eq!(store.node_count(), 2);
        assert_eq!(store.edge_count(), 1);
        assert_eq!(store.all_nodes().len(), 2);
        assert_eq!(store.all_edges().len(), 1);
    }

    #[tokio::test]
    async fn test_empty_store() {
        let (_dir, muse) = tmp_store();
        let store = CopulaStore::from_store(muse).await.unwrap();

        assert_eq!(store.node_count(), 0);
        assert_eq!(store.edge_count(), 0);
        assert!(store.all_nodes().is_empty());
        assert!(store.all_edges().is_empty());
        assert!(store.get_node("nothing").is_none());
        assert!(store.get_edges("nothing").is_empty());
    }

    #[tokio::test]
    async fn test_node_persistence_across_store_instances() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("persist.muse");
        let muse = Arc::new(MuseStore::create(path).unwrap());

        // Instance 1: write
        let mut store1 = CopulaStore::from_store(muse.clone()).await.unwrap();
        store1
            .add_node(&sample_node("gido://copula/spec/PERSIST-001"))
            .await
            .unwrap();

        // Instance 2: read from same backing store
        let store2 = CopulaStore::from_store(muse.clone()).await.unwrap();
        // Need to reload since store2 was created after store1's write
        // (scope index is already updated in shared muse)
        let node = store2.get_node("gido://copula/spec/PERSIST-001");
        assert!(node.is_some());
        assert_eq!(node.unwrap().label, "Test node");
    }

    #[tokio::test]
    async fn test_add_nodes_bulk() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let nodes: Vec<CopulaNode> = (0..20)
            .map(|i| sample_node(&format!("gido://copula/spec/BULK-{:03}", i)))
            .collect();

        let added = store.add_nodes_bulk(&nodes).await.unwrap();
        assert_eq!(added, 20);
        assert_eq!(store.node_count(), 20);

        // Verify all nodes are accessible
        for i in 0..20 {
            let id = format!("gido://copula/spec/BULK-{:03}", i);
            assert!(store.get_node(&id).is_some(), "Missing node {}", id);
        }
    }

    #[tokio::test]
    async fn test_add_edges_bulk() {
        let (_dir, muse) = tmp_store();
        let mut store = CopulaStore::from_store(muse).await.unwrap();

        let nodes: Vec<CopulaNode> = (0..10)
            .map(|i| sample_node(&format!("gido://copula/spec/EBULK-{:03}", i)))
            .collect();
        store.add_nodes_bulk(&nodes).await.unwrap();

        let edges: Vec<CopulaEdge> = (0..9)
            .map(|i| {
                sample_edge(
                    &format!("edge-bulk-{}", i),
                    &format!("gido://copula/spec/EBULK-{:03}", i),
                    &format!("gido://copula/spec/EBULK-{:03}", i + 1),
                )
            })
            .collect();

        let added = store.add_edges_bulk(&edges).await.unwrap();
        assert_eq!(added, 9);
        assert_eq!(store.edge_count(), 9);
    }
}
