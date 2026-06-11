use std::path::{Path, PathBuf};

use crate::gido_paths;
use crate::muse::copula::config::CopulaConfig;

use crate::muse::copula::indexers::{
    CodeIndexer, ConfigIndexer, DocsIndexer, GenericSourceIndexer, MappingIndexer, SpecIndexer,
};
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
        ensure_copula_dir(&copula_dir)?;
        let manifest_path = copula_dir.join("manifest.json");
        let manifest = Manifest::load_or_create(&manifest_path);

        Ok(Self {
            store,
            manifest,
            manifest_path,
        })
    }

    /// Smart indexing: try incremental, fallback to full.
    pub async fn index_smart(&mut self) -> Result<IndexResult, String> {
        match self.index_incremental().await {
            Ok(result) => Ok(result),
            Err(_) => self.index_full().await,
        }
    }

    /// Incremental indexing using fingerprints.
    ///
    /// Only re-indexes files that have changed since the last run.
    /// Uses per-file node tracking to delete stale nodes and edges before re-adding.
    /// Falls back to `index_full()` on first run (no fingerprints).
    pub async fn index_incremental(&mut self) -> Result<IndexResult, String> {
        let start = std::time::Instant::now();

        // Check if we have any fingerprints (first run → need full index)
        if self.manifest.fingerprints.cache.is_empty() {
            return Err("No fingerprints — first run requires full index".into());
        }

        // Collect all source files
        let all_source_files = self.collect_source_files();

        // Detect changes
        let changed = self.manifest.fingerprints.detect_changes(&all_source_files);

        if changed.is_empty() {
            return Ok(IndexResult {
                nodes_added: 0,
                edges_added: 0,
                duration_ms: start.elapsed().as_millis() as u64,
            });
        }

        let mut total_nodes_added = 0;
        let mut total_edges_added = 0;

        for file_path in &changed {
            let source_key = file_path.to_string_lossy().to_string();

            // Step 1: Delete stale nodes/edges from this file
            let old_node_ids = self.manifest.get_file_nodes(&source_key).to_vec();
            if !old_node_ids.is_empty() {
                let (nr, er) = self.store.delete_by_source(&old_node_ids).await?;
                let _ = (nr, er); // tombstoned
            }
            self.manifest.remove_file_nodes(&source_key);

            // Step 2: Re-index the changed file
            let file_name = file_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();

            let (new_nodes, new_edges): (
                Vec<crate::muse::copula::types::CopulaNode>,
                Vec<crate::muse::copula::types::CopulaEdge>,
            ) = if file_name.ends_with(".rs") {
                // Code file — use CodeIndexer
                let project_root = gido_paths::project_root();
                let gido_cli_dir = project_root.join("GIDO");
                CodeIndexer::index(&gido_cli_dir)?
            } else if file_name.ends_with(".toml") && source_key.contains("constitution") {
                // Config file
                let gido_dir = gido_paths::gido_dir();
                ConfigIndexer::index(&gido_dir)?
            } else if file_name.ends_with(".md") && source_key.contains("specs") {
                // Spec file — need full spec index (specs reference each other)
                let gido_dir = gido_paths::gido_dir();
                SpecIndexer::index(&gido_dir)?
            } else if file_name.ends_with(".md") && source_key.contains("docs/plans") {
                // Docs file
                let project_root = gido_paths::project_root();
                DocsIndexer::index(&project_root)?
            } else {
                // Mapping and other files — handled via full index
                (Vec::new(), Vec::new())
            };

            // Step 3: Write new nodes and edges
            if !new_nodes.is_empty() {
                self.store.add_nodes_bulk(&new_nodes).await?;
                total_nodes_added += new_nodes.len();

                // Record new file_nodes mapping
                let node_ids: Vec<String> = new_nodes.iter().map(|n| n.id.clone()).collect();
                self.manifest.record_file_nodes(&source_key, node_ids);
            }
            if !new_edges.is_empty() {
                self.store.add_edges_bulk(&new_edges).await?;
                total_edges_added += new_edges.len();
            }

            // Step 4: Update fingerprint for this file
            let _ = self.manifest.fingerprints.update(file_path);
        }

        // Save manifest
        self.manifest.update_stats(
            self.store.node_count(),
            self.store.edge_count(),
            self.manifest.stats.sources_indexed,
        );
        self.manifest.save(&self.manifest_path)?;

        Ok(IndexResult {
            nodes_added: total_nodes_added,
            edges_added: total_edges_added,
            duration_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Run full indexing of all sources.
    ///
    /// Clears existing copula data first to prevent WAL bloat, then re-indexes
    /// all sources from scratch.
    ///
    /// **Note:** Uses tombstone-based clear instead of `new_recreate()` because
    /// `new_recreate()` deletes the backing file while the server's Extension
    /// still holds a reference to the old store, causing corruption on shutdown.
    pub async fn index_full(&mut self) -> Result<IndexResult, String> {
        let start = std::time::Instant::now();
        let gido_dir = gido_paths::gido_dir();
        let project_root = gido_paths::project_root();
        let config = CopulaConfig::load_or_create();

        // Clear existing data using tombstones (safe with shared store).
        // If tombstone clear fails (capacity), fall back to new_recreate.
        if self.store.clear().await.is_err() {
            self.store = crate::muse::copula::store::CopulaStore::new_recreate().await?;
        }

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

        // 6. Custom sources from copula.toml
        let custom_sources = config.enabled_sources();
        let (custom_nodes, custom_edges) = if !custom_sources.is_empty() {
            GenericSourceIndexer::index(&custom_sources)?
        } else {
            (Vec::new(), Vec::new())
        };
        all_edges.extend(custom_edges);

        // 7. Cross-source edges: Rule → Spec (ValidatedBy)
        ConfigIndexer::link_to_specs(&config_nodes, &spec_nodes, &mut all_edges);

        // 8. Cross-source edges: Code → Spec (Implements)
        CodeIndexer::link_to_specs(&code_nodes, &spec_nodes, &mut all_edges);

        // Now move all nodes (after cross-source linking needed the references)
        all_nodes.extend(spec_nodes);
        all_nodes.extend(config_nodes);
        all_nodes.extend(docs_nodes);
        all_nodes.extend(code_nodes);
        all_nodes.extend(custom_nodes);

        let total_nodes = all_nodes.len();
        let total_edges = all_edges.len();

        // Write in bulk — one commit per batch
        self.store.add_nodes_bulk(&all_nodes).await?;
        self.store.add_edges_bulk(&all_edges).await?;

        // Build file_nodes reverse index from all nodes
        self.manifest.file_nodes.clear();
        for node in &all_nodes {
            self.manifest
                .file_nodes
                .entry(node.source.clone())
                .or_default()
                .push(node.id.clone());
        }

        // Update fingerprints for all source files
        let source_files = self.collect_source_files();
        let _ = self.manifest.fingerprints.update_all(&source_files);

        let duration = start.elapsed().as_millis() as u64;

        let sources_count = if custom_sources.is_empty() {
            5
        } else {
            5 + custom_sources.len()
        };
        self.manifest.update_stats(
            self.store.node_count(),
            self.store.edge_count(),
            sources_count,
        );
        self.manifest.save(&self.manifest_path)?;

        Ok(IndexResult {
            nodes_added: total_nodes,
            edges_added: total_edges,
            duration_ms: duration,
        })
    }

    /// Collect all source files for fingerprinting.
    fn collect_source_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let gido_dir = gido_paths::gido_dir();
        let project_root = gido_paths::project_root();

        // Specs
        let specs_dir = gido_dir.join("specs");
        if is_real_dir(&specs_dir) {
            if let Ok(entries) = std::fs::read_dir(specs_dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if entry.file_type().map(|t| t.is_file()).unwrap_or(false)
                        && p.extension().map(|e| e == "md") == Some(true)
                    {
                        files.push(p);
                    }
                }
            }
        }
        // Mappings
        let mappings_dir = gido_dir.join("mappings");
        if is_real_dir(&mappings_dir) {
            if let Ok(entries) = std::fs::read_dir(mappings_dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if entry.file_type().map(|t| t.is_file()).unwrap_or(false)
                        && p.extension().map(|e| e == "toml") == Some(true)
                    {
                        files.push(p);
                    }
                }
            }
        }
        // Config
        let config_path = gido_dir.join("config").join("constitution.toml");
        if is_real_file(&config_path) {
            files.push(config_path);
        }
        // Docs
        let docs_dir = project_root.join("docs").join("plans");
        if is_real_dir(&docs_dir) {
            if let Ok(entries) = std::fs::read_dir(&docs_dir) {
                for entry in entries.flatten() {
                    if entry.file_type().map(|t| t.is_file()).unwrap_or(false)
                        && entry.path().extension().map(|e| e == "md") == Some(true)
                    {
                        files.push(entry.path());
                    }
                }
            }
        }
        // Code
        let code_dir = project_root.join("GIDO").join("src");
        if is_real_dir(&code_dir) {
            Self::collect_rs_files(&code_dir, &mut files);
        }
        // Custom sources
        let config = CopulaConfig::load_or_create();
        for source in config.enabled_sources() {
            files.extend(source.collect_files());
        }
        files
    }

    /// Collect .rs files recursively.
    fn collect_rs_files(dir: &PathBuf, files: &mut Vec<PathBuf>) {
        if !is_real_dir(dir) {
            return;
        }

        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let file_type = match entry.file_type() {
                    Ok(file_type) => file_type,
                    Err(_) => continue,
                };
                if file_type.is_dir() {
                    Self::collect_rs_files(&path, files);
                } else if file_type.is_file() && path.extension().map(|e| e == "rs") == Some(true) {
                    files.push(path);
                }
            }
        }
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

fn is_real_file(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_file())
        .unwrap_or(false)
}

fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata()
        .map(|metadata| metadata.file_type().is_dir())
        .unwrap_or(false)
}

fn path_exists_no_follow(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

fn ensure_copula_dir(path: &Path) -> Result<(), String> {
    if path_exists_no_follow(path) {
        if is_real_dir(path) {
            return Ok(());
        }
        return Err(format!(
            "Copula dir is not a real directory: {}",
            path.display()
        ));
    }

    if let Some(parent) = path.parent() {
        if path_exists_no_follow(parent) {
            if !is_real_dir(parent) {
                return Err(format!(
                    "Copula parent dir is not a real directory: {}",
                    parent.display()
                ));
            }
        } else {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Create copula parent dir: {}", e))?;
            if !is_real_dir(parent) {
                return Err(format!(
                    "Copula parent dir is not a real directory: {}",
                    parent.display()
                ));
            }
        }
    }

    std::fs::create_dir(path).map_err(|e| format!("Create copula dir: {}", e))?;
    if is_real_dir(path) {
        Ok(())
    } else {
        Err(format!(
            "Copula dir is not a real directory: {}",
            path.display()
        ))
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

    #[cfg(unix)]
    #[test]
    fn collect_rs_files_rejects_symlinked_root() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        std::fs::write(outside.path().join("lib.rs"), "").unwrap();
        let link = dir.path().join("linked-src");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();

        let mut files = Vec::new();
        CopulaIndexer::collect_rs_files(&link, &mut files);

        assert!(files.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn collect_rs_files_skips_symlinked_entries() {
        let dir = tempfile::TempDir::new().unwrap();
        let src = dir.path().join("src");
        let outside_dir = tempfile::TempDir::new().unwrap();
        let outside_file = tempfile::NamedTempFile::new().unwrap();
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lib.rs"), "").unwrap();
        std::fs::write(outside_dir.path().join("leaked.rs"), "").unwrap();
        std::fs::write(outside_file.path(), "").unwrap();
        std::os::unix::fs::symlink(outside_dir.path(), src.join("linked-dir")).unwrap();
        std::os::unix::fs::symlink(outside_file.path(), src.join("linked.rs")).unwrap();

        let mut files = Vec::new();
        CopulaIndexer::collect_rs_files(&src, &mut files);

        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("lib.rs"));
    }

    #[cfg(unix)]
    #[test]
    fn ensure_copula_dir_rejects_symlinked_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        let gido_dir = dir.path().join(".gido");
        std::fs::create_dir_all(&gido_dir).unwrap();
        let copula_dir = gido_dir.join("copula");
        std::os::unix::fs::symlink(outside.path(), &copula_dir).unwrap();

        assert!(ensure_copula_dir(&copula_dir).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn ensure_copula_dir_rejects_symlinked_parent_dir() {
        let dir = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        let gido_dir = dir.path().join(".gido");
        std::os::unix::fs::symlink(outside.path(), &gido_dir).unwrap();

        assert!(ensure_copula_dir(&gido_dir.join("copula")).is_err());
        assert!(!outside.path().join("copula").exists());
    }
}
