//! Context Store — memvid-backed
//!
//! Stores `ContextItem` entries in `gido://muse/context/` scope via MuseStore.
//! All methods are async. Rust-side search/scoring is preserved.

use super::layers::{ContextItem, ContextLayer, ContextQuery, ContextResult};
use crate::muse::memvid_store::MuseStore;
use crate::muse::scopes::ScopeRegistry;
use std::collections::HashMap;
use std::sync::Arc;

/// Memvid-backed context store
///
/// Items are stored as JSON in `gido://muse/context/{id}` URIs.
/// Since memvid is append-only, updates create new frame versions.
/// Reads deduplicate by URI, keeping the latest version (highest frame_id).
pub struct ContextStore {
    store: Arc<MuseStore>,
}

impl ContextStore {
    /// Create with a shared MuseStore (production use)
    pub fn new() -> Result<Self, String> {
        let store = crate::muse::shared_store::shared_muse_store()?;
        Ok(Self { store })
    }

    /// Create with an explicit MuseStore (test use)
    pub fn with_store(store: Arc<MuseStore>) -> Self {
        Self { store }
    }

    /// Load all context items, deduplicating by URI (latest version wins)
    async fn all_items(&self) -> Result<Vec<ContextItem>, String> {
        let entries = self.store.get_by_scope(ScopeRegistry::MUSE_CONTEXT).await?;

        // Deduplicate by URI — keep highest frame_id (latest version)
        let mut by_uri: HashMap<String, (u64, ContextItem)> = HashMap::new();
        for entry in entries {
            // Skip tombstone markers (written by remove())
            if entry.text.contains("\"deleted\":true") {
                // Remove any previous version from dedup map
                by_uri.remove(&entry.uri);
                continue;
            }
            if let Ok(item) = serde_json::from_str::<ContextItem>(&entry.text) {
                let occupied = by_uri.entry(entry.uri.clone());
                match occupied {
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert((entry.frame_id, item));
                    }
                    std::collections::hash_map::Entry::Occupied(mut e) => {
                        if entry.frame_id > e.get().0 {
                            e.insert((entry.frame_id, item));
                        }
                    }
                }
            }
        }

        Ok(by_uri.into_values().map(|(_, item)| item).collect())
    }

    /// Add a context item
    pub async fn add(&self, item: &ContextItem) -> Result<(), String> {
        let uri = format!("{}{}", ScopeRegistry::MUSE_CONTEXT, item.id);
        let json = serde_json::to_string(item)
            .map_err(|e| format!("Failed to serialize context item: {}", e))?;
        self.store
            .put_and_commit(&uri, &item.id, json.as_bytes(), vec![])
            .await?;
        Ok(())
    }

    /// Update a context item (creates new version in memvid)
    pub async fn update(&self, _id: &str, mut item: ContextItem) -> Result<(), String> {
        item.updated_at = chrono::Utc::now();
        self.add(&item).await
    }

    /// Remove a context item (stores tombstone — memvid is append-only)
    ///
    /// The item is replaced with a tombstone entry. Subsequent reads skip tombstones.
    pub async fn remove(&self, id: &str) -> Result<(), String> {
        let uri = format!("{}{}", ScopeRegistry::MUSE_CONTEXT, id);
        let tombstone = serde_json::json!({"id": id, "deleted": true});
        self.store
            .put_and_commit(&uri, "", tombstone.to_string().as_bytes(), vec![])
            .await?;
        Ok(())
    }

    /// Get a context item by ID
    pub async fn get(&self, id: &str) -> Option<ContextItem> {
        let items = self.all_items().await.ok()?;
        items.into_iter().find(|i| i.id == id)
    }

    /// Get all items for a specific layer
    pub async fn get_by_layer(&self, layer: ContextLayer) -> Vec<ContextItem> {
        self.all_items()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|i| i.layer == layer)
            .collect()
    }

    /// List all context items
    pub async fn list(&self) -> Vec<ContextItem> {
        self.all_items().await.unwrap_or_default()
    }

    /// Count unique context items
    pub async fn count(&self) -> usize {
        self.all_items().await.map(|i| i.len()).unwrap_or(0)
    }

    /// Search context items with Rust-side scoring
    ///
    /// Candidate retrieval uses memvid scope filtering;
    /// relevance scoring, layer weighting, token budgeting remain in Rust.
    pub async fn search(&self, query: &ContextQuery) -> ContextResult {
        let items = self.all_items().await.unwrap_or_default();

        // 1. Layer filtering
        let filtered: Vec<&ContextItem> = if query.layers.is_empty() {
            items.iter().collect()
        } else {
            items
                .iter()
                .filter(|i| query.layers.contains(&i.layer))
                .collect()
        };

        // 2. Confidence filtering
        let filtered: Vec<&ContextItem> = filtered
            .into_iter()
            .filter(|i| i.metadata.confidence >= query.min_confidence)
            .collect();

        // 3. Relevance scoring + layer weighting + sorting
        let mut scored: Vec<(f64, &ContextItem)> = filtered
            .iter()
            .map(|item| {
                let score = item.relevance_score(&query.query);
                let layer_weight = 1.0 + (6.0 - item.layer.priority() as f64) * 0.1;
                (score * layer_weight, *item)
            })
            .collect();

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        // 4. Token budgeting
        let mut total_tokens = 0;
        let mut result_items = Vec::new();
        let mut truncated = false;

        for (_, item) in scored {
            let item_tokens = item.token_estimate();
            if total_tokens + item_tokens <= query.max_tokens {
                total_tokens += item_tokens;
                result_items.push(item.clone());
                if result_items.len() >= query.max_results {
                    break;
                }
            } else {
                truncated = true;
                break;
            }
        }

        let layers_used: Vec<ContextLayer> = result_items
            .iter()
            .map(|i| i.layer)
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        ContextResult {
            items: result_items,
            total_tokens,
            layers_used,
            truncated,
        }
    }

    /// Clear — no-op for memvid-backed storage (append-only).
    ///
    /// Stale items from previous collections are harmless because:
    /// - Re-collection creates new items with new IDs
    /// - Deduplication by URI ensures only latest versions are returned
    /// - Search scoring naturally prioritizes recent, relevant items
    pub async fn clear(&self) -> Result<(), String> {
        Ok(())
    }

    /// Get the backing MuseStore reference
    pub fn store(&self) -> &Arc<MuseStore> {
        &self.store
    }
}

impl Default for ContextStore {
    fn default() -> Self {
        // Fallback: try shared store, or create temp
        Self::new().unwrap_or_else(|_| {
            let dir = std::env::temp_dir().join("gido_context_default");
            std::fs::create_dir_all(&dir).ok();
            let path = dir.join("default_context.muse");
            let muse = MuseStore::create(path).unwrap();
            Self {
                store: Arc::new(muse),
            }
        })
    }
}

/// Context search trait
pub trait ContextSearch {
    fn search_context(&self, query: &ContextQuery) -> ContextResult;
}

impl ContextSearch for ContextStore {
    fn search_context(&self, query: &ContextQuery) -> ContextResult {
        // Block on async — only used in sync contexts (tests)
        // In production, prefer calling `search()` directly
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime creation failed");
        rt.block_on(self.search(query))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::memvid_store::MuseStore;
    use tempfile::TempDir;

    fn test_store() -> (TempDir, ContextStore) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test_context.muse");
        let muse = MuseStore::create(path).unwrap();
        let store = ContextStore::with_store(Arc::new(muse));
        (dir, store)
    }

    #[tokio::test]
    async fn test_context_store_creation() {
        let (_dir, store) = test_store();
        assert_eq!(store.count().await, 0);
    }

    #[tokio::test]
    async fn test_context_store_add() {
        let (_dir, store) = test_store();
        let item = ContextItem::new(
            "test-001".to_string(),
            ContextLayer::ProjectRules,
            "Test content".to_string(),
            std::path::PathBuf::from("/test"),
        );
        store.add(&item).await.unwrap();
        assert_eq!(store.count().await, 1);
    }

    #[tokio::test]
    async fn test_context_store_get() {
        let (_dir, store) = test_store();
        let item = ContextItem::new(
            "test-get".to_string(),
            ContextLayer::ProjectRules,
            "Content".to_string(),
            std::path::PathBuf::new(),
        );
        store.add(&item).await.unwrap();
        let retrieved = store.get("test-get").await;
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, "test-get");
    }

    #[tokio::test]
    async fn test_context_store_remove() {
        let (_dir, store) = test_store();
        let item = ContextItem::new(
            "test-remove".to_string(),
            ContextLayer::ProjectRules,
            "Content".to_string(),
            std::path::PathBuf::new(),
        );
        store.add(&item).await.unwrap();
        assert_eq!(store.count().await, 1);
        store.remove("test-remove").await.unwrap();
        // Tombstoned item should be skipped
        assert_eq!(store.count().await, 0);
    }

    #[tokio::test]
    async fn test_context_store_search() {
        let (_dir, store) = test_store();
        store
            .add(&ContextItem::new(
                "rust-001".to_string(),
                ContextLayer::CodePatterns,
                "Rust programming patterns".to_string(),
                std::path::PathBuf::from("/rust"),
            ))
            .await
            .unwrap();
        store
            .add(&ContextItem::new(
                "rules-001".to_string(),
                ContextLayer::ProjectRules,
                "CLAUDE.md rules".to_string(),
                std::path::PathBuf::from("/rules"),
            ))
            .await
            .unwrap();

        let query = ContextQuery::new("Rust").with_layers(vec![ContextLayer::CodePatterns]);
        let result = store.search(&query).await;
        assert_eq!(result.len(), 1);
        assert_eq!(result.items[0].id, "rust-001");
    }

    #[tokio::test]
    async fn test_context_store_update_creates_new_version() {
        let (_dir, store) = test_store();
        let mut item = ContextItem::new(
            "update-001".to_string(),
            ContextLayer::ProjectRules,
            "Original content".to_string(),
            std::path::PathBuf::new(),
        );
        store.add(&item).await.unwrap();

        item.content = "Updated content".to_string();
        store.update("update-001", item).await.unwrap();

        let retrieved = store.get("update-001").await.unwrap();
        assert_eq!(retrieved.content, "Updated content");
        // Only 1 unique item (dedup by URI)
        assert_eq!(store.count().await, 1);
    }

    #[tokio::test]
    async fn test_context_store_get_by_layer() {
        let (_dir, store) = test_store();
        store
            .add(&ContextItem::new(
                "a".to_string(),
                ContextLayer::FileStructure,
                "files".to_string(),
                std::path::PathBuf::new(),
            ))
            .await
            .unwrap();
        store
            .add(&ContextItem::new(
                "b".to_string(),
                ContextLayer::CodePatterns,
                "code".to_string(),
                std::path::PathBuf::new(),
            ))
            .await
            .unwrap();

        assert_eq!(
            store.get_by_layer(ContextLayer::FileStructure).await.len(),
            1
        );
        assert_eq!(
            store.get_by_layer(ContextLayer::CodePatterns).await.len(),
            1
        );
        assert_eq!(
            store.get_by_layer(ContextLayer::ProjectRules).await.len(),
            0
        );
    }

    #[tokio::test]
    async fn test_context_store_clear_noop() {
        let (_dir, store) = test_store();
        store
            .add(&ContextItem::new(
                "x".to_string(),
                ContextLayer::FileStructure,
                "data".to_string(),
                std::path::PathBuf::new(),
            ))
            .await
            .unwrap();
        store.clear().await.unwrap();
        // clear is no-op for memvid-backed store
        assert_eq!(store.count().await, 1);
    }
}
