use std::path::PathBuf;

use crate::gido_paths;
use crate::muse::copula::indexers::{CodeIndexer, ConfigIndexer, DocsIndexer, MappingIndexer, SpecIndexer};
use crate::muse::copula::manifest::Manifest;
use crate::muse::copula::store::CopulaStore;

/// Copula indexing orchestrator.
pub struct CopulaIndexer {
    store: CopulaStore,
    manifest: Manifest,
    manifest_path: PathBuf,
}

/// Result of an indexing run.
#[derive(Debug)]
pub struct IndexResult {
    pub nodes_added: usize,
    pub edges_added: usize,
    pub duration_ms: u64,
}

impl CopulaIndexer {
    /// Create a new indexer.
    pub async fn new() -> Result<Self, String> {
        let store = CopulaStore::new().await?;
        let gido_dir = gido_paths::gido_dir();
        let copula_dir = gido_dir.join("copula");
        std::fs::create_dir_all(&copula_dir)
            .map_err(|e| format!("Create copula dir: {}", e))?;
        let manifest_path = copula_dir.join("manifest.json");
        let manifest = Manifest::load_or_create(&manifest_path);

        Ok(Self {
            store,
            manifest,
            manifest_path,
        })
    }

    /// Run full indexing of all sources.
    ///
    /// Clears existing copula data first to prevent WAL bloat, then re-indexes
    /// all sources from scratch.
    pub async fn index_full(&mut self) -> Result<IndexResult, String> {
        let start = std::time::Instant::now();
        let gido_dir = gido_paths::gido_dir();
        let project_root = gido_paths::project_root();

        // Recreate backing store to avoid WAL bloat from duplicate URIs.
        // memvid is append-only — tombstones also consume capacity.
        // Replacing the file is the only way to reclaim space.
        self.store = crate::muse::copula::store::CopulaStore::new_recreate().await?;

        // Collect all nodes and edges first, then write in bulk commits
        let mut all_nodes: Vec<crate::muse::copula::types::CopulaNode> = Vec::new();
        let mut all_edges: Vec<crate::muse::copula::types::CopulaEdge> = Vec::new();

        // 1. Specs
        let (spec_nodes, spec_edges) = SpecIndexer::index(&gido_dir)?;
        all_edges.extend(spec_edges);

        // 2. Mappings
        let (map_edges, _) = MappingIndexer::index(&gido_dir)?;
        all_edges.extend(map_edges);

        // 3. Config (constitution rules + intra-chapter + cross-chapter edges)
        let (config_nodes, config_edges) = ConfigIndexer::index(&gido_dir)?;
        all_edges.extend(config_edges);

        // 4. Docs (plans + intra-domain edges)
        let (docs_nodes, docs_edges) = DocsIndexer::index(&project_root)?;
        all_edges.extend(docs_edges);

        // 5. Code (Rust source files)
        let gido_cli_dir = gido_paths::project_root().join("GIDO");
        let (code_nodes, code_edges) = CodeIndexer::index(&gido_cli_dir)?;
        all_edges.extend(code_edges);

        // 6. Cross-source edges: Rule → Spec (ValidatedBy)
        ConfigIndexer::link_to_specs(&config_nodes, &spec_nodes, &mut all_edges);

        // 7. Cross-source edges: Code → Spec (Implements)
        CodeIndexer::link_to_specs(&code_nodes, &spec_nodes, &mut all_edges);

        // Now move all nodes (after cross-source linking needed the references)
        all_nodes.extend(spec_nodes);
        all_nodes.extend(config_nodes);
        all_nodes.extend(docs_nodes);
        all_nodes.extend(code_nodes);

        let total_nodes = all_nodes.len();
        let total_edges = all_edges.len();

        // Write in bulk — one commit per batch
        self.store.add_nodes_bulk(&all_nodes).await?;
        self.store.add_edges_bulk(&all_edges).await?;

        let duration = start.elapsed().as_millis() as u64;

        self.manifest.update_stats(
            self.store.node_count(),
            self.store.edge_count(),
            5, // sources indexed (was 4)
        );
        self.manifest.save(&self.manifest_path)?;

        Ok(IndexResult {
            nodes_added: total_nodes,
            edges_added: total_edges,
            duration_ms: duration,
        })
    }

    /// Get reference to the underlying store.
    pub fn store(&self) -> &CopulaStore {
        &self.store
    }

    /// Get reference to the manifest.
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_result_debug() {
        let result = IndexResult {
            nodes_added: 42,
            edges_added: 18,
            duration_ms: 150,
        };
        let debug = format!("{:?}", result);
        assert!(debug.contains("42"));
        assert!(debug.contains("18"));
    }
}
