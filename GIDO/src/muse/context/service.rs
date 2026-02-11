//! Context Collector Service
//!
//! Orchestrates all layer collectors and manages the collection process

use colored::Colorize;

use super::collectors::{
    collect_file_structure, collect_code_patterns, collect_project_rules,
    collect_test_patterns, collect_error_learnings, collect_runtime_context,
    ContextCollectionSummary,
};
use super::layers::ContextLayer;
use super::store::ContextStore;
use crate::gido_paths;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// Context Collector Service
pub struct ContextCollectorService {
    base_dir: PathBuf,
    store: Arc<ContextStore>,
    semaphore: Arc<Semaphore>,
}

impl ContextCollectorService {
    /// Create a new collector service
    pub fn new() -> Result<Self, String> {
        let base_dir = gido_paths::project_root();
        let store = Arc::new(ContextStore::new()?);

        Ok(Self {
            base_dir,
            store,
            semaphore: Arc::new(Semaphore::new(4)), // Max 4 parallel collections
        })
    }

    /// Collect all layers
    pub async fn collect_all(&self) -> Result<ContextCollectionSummary, String> {
        println!("{} Starting 6-layer context collection...", "[INFO]".cyan());

        let mut items_per_layer = HashMap::new();
        let mut all_items = Vec::new();

        // Collect each layer
        let layers = ContextLayer::all();

        for layer in layers {
            let count = self.collect_layer(layer).await?;
            items_per_layer.insert(layer.as_str().to_string(), count);

            // Also collect items for summary
            let items = self.store.get_by_layer(layer);
            all_items.extend(items);
        }

        let summary = ContextCollectionSummary::new(items_per_layer);

        println!("{} Collection complete: {} items across {} layers",
            "[OK]".green(),
            summary.total_items,
            summary.layers_collected.len()
        );

        Ok(summary)
    }

    /// Collect a specific layer
    pub async fn collect_layer(&self, layer: ContextLayer) -> Result<usize, String> {
        let _permit = self.semaphore.acquire().await
            .map_err(|e| format!("Semaphore error: {}", e))?;

        println!("{} Collecting {} layer...", "[INFO]".cyan(), layer.korean_name());

        let items = match layer {
            ContextLayer::FileStructure => {
                collect_file_structure(&self.base_dir).await
            }
            ContextLayer::CodePatterns => {
                collect_code_patterns(&self.base_dir).await
            }
            ContextLayer::ProjectRules => {
                collect_project_rules(&self.base_dir).await
            }
            ContextLayer::TestPatterns => {
                collect_test_patterns(&self.base_dir).await
            }
            ContextLayer::ErrorLearnings => {
                let muse_dir = gido_paths::muse_dir();
                collect_error_learnings(&muse_dir).await
            }
            ContextLayer::RuntimeContext => {
                collect_runtime_context().await
            }
        };

        if items.is_empty() {
            println!("{} No items collected for {} layer", "[WARN]".yellow(), layer.korean_name());
            return Ok(0);
        }

        // Add items to store
        let mut added_count = 0;
        for item in items {
            // Check if item already exists
            if self.store.get(&item.id).is_none() {
                self.store.add(item)?;
                added_count += 1;
            }
        }

        println!("{} Added {} items to {} layer", "[OK]".green(), added_count, layer.korean_name());

        Ok(added_count)
    }

    /// Collect multiple layers in parallel
    pub async fn collect_layers_parallel(&self, layers: Vec<ContextLayer>) -> Result<ContextCollectionSummary, String> {
        println!("{} Starting parallel collection of {} layers...", "[INFO]".cyan(), layers.len());

        let mut items_per_layer = HashMap::new();
        let mut tasks = Vec::new();

        for layer in layers {
            let service = self.clone_for_task();
            tasks.push(tokio::spawn(async move {
                service.collect_layer(layer).await
            }));
        }

        // Wait for all tasks
        for task in tasks {
            match task.await {
                Ok(Ok(_count)) => {
                    // Will be filled in by the actual layer result
                }
                Ok(Err(e)) => {
                    eprintln!("{} Collection failed: {}", "[ERROR]".red(), e);
                }
                Err(e) => {
                    eprintln!("{} Task failed: {}", "[ERROR]".red(), e);
                }
            }
        }

        // Build summary from store
        for layer in &ContextLayer::all() {
            let count = self.store.get_by_layer(*layer).len();
            if count > 0 {
                items_per_layer.insert(layer.as_str().to_string(), count);
            }
        }

        let summary = ContextCollectionSummary::new(items_per_layer);

        println!("{} Parallel collection complete: {} items", "[OK]".green(), summary.total_items);

        Ok(summary)
    }

    /// Get collection status
    pub fn status(&self) -> Result<CollectionStatus, String> {
        let total_items = self.store.count();
        let mut items_per_layer = HashMap::new();

        for layer in ContextLayer::all() {
            let count = self.store.get_by_layer(layer).len();
            items_per_layer.insert(layer.as_str().to_string(), count);
        }

        Ok(CollectionStatus {
            total_items,
            items_per_layer,
            storage_path: self.store.storage_path().clone(),
            last_updated: self.get_last_updated(),
        })
    }

    /// Clear all collected context
    pub fn clear(&self) -> Result<(), String> {
        self.store.clear()?;
        println!("{} All context cleared", "[INFO]".cyan());
        Ok(())
    }

    /// Clone for use in async tasks
    fn clone_for_task(&self) -> Self {
        Self {
            base_dir: self.base_dir.clone(),
            store: Arc::clone(&self.store),
            semaphore: Arc::clone(&self.semaphore),
        }
    }

    /// Get last update time from storage file
    fn get_last_updated(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        use std::time::SystemTime;

        self.store.storage_path()
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| {
                let duration = t.duration_since(SystemTime::UNIX_EPOCH).ok()?;
                chrono::DateTime::<chrono::Utc>::from_timestamp(duration.as_secs() as i64, 0)
            })
    }
}

impl Default for ContextCollectorService {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            Self {
                base_dir: PathBuf::from("."),
                store: Arc::new(ContextStore::default()),
                semaphore: Arc::new(Semaphore::new(4)),
            }
        })
    }
}

/// Collection status information
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CollectionStatus {
    pub total_items: usize,
    pub items_per_layer: HashMap<String, usize>,
    pub storage_path: PathBuf,
    pub last_updated: Option<chrono::DateTime<chrono::Utc>>,
}

impl CollectionStatus {
    /// Format status for display
    pub fn format(&self) -> String {
        let mut output = String::from("Context Collection Status\n");
        output.push_str(&"=".repeat(40));
        output.push('\n');
        output.push_str(&format!("\nTotal Items: {}\n", self.total_items));
        output.push_str(&format!("Storage: {}\n", self.storage_path.display()));

        if let Some(updated) = &self.last_updated {
            output.push_str(&format!("Last Updated: {}\n", updated.format("%Y-%m-%d %H:%M:%S UTC")));
        }

        output.push_str("\nPer Layer:\n");
        for (layer, count) in &self.items_per_layer {
            output.push_str(&format!("  - {}: {} items\n", layer, count));
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_service_creation() {
        let service = ContextCollectorService::new();
        assert!(service.is_ok());
    }

    #[tokio::test]
    async fn test_service_status() {
        let service = ContextCollectorService::new().unwrap();
        let status = service.status();
        assert!(status.is_ok());
    }

    #[tokio::test]
    async fn test_collect_runtime_context_layer() {
        let service = ContextCollectorService::new().unwrap();
        let count = service.collect_layer(ContextLayer::RuntimeContext).await;
        assert!(count.is_ok());
        // Runtime context should always return at least 1 item
        assert!(count.unwrap() >= 1);
    }

    #[tokio::test]
    async fn test_collect_file_structure_layer() {
        let service = ContextCollectorService::new().unwrap();
        let count = service.collect_layer(ContextLayer::FileStructure).await;
        assert!(count.is_ok());
    }
}
