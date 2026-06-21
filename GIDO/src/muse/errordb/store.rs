//! Error KB Store — memvid-backed
//!
//! Stores `ErrorEntry` and `ErrorSolution` entries in `gido://muse/error/`
//! and `gido://muse/error_solution/` scopes via shared MuseStore.

use super::types::{ErrorEntry, ErrorSolution};
use crate::muse::scopes::ScopeRegistry;
use crate::muse::shared_store::shared_muse_store;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;

const LOCK_RETRY_ATTEMPTS: u64 = 8;
const LOCK_RETRY_BASE_DELAY_MS: u64 = 25;
const LOCK_RETRY_MAX_DELAY_MS: u64 = 250;
static TANTIVY_WRITER_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

/// Statistics about errors in the knowledge base
#[derive(Debug, Clone)]
pub struct ErrorStats {
    pub total_errors: usize,
    pub total_solutions: usize,
    pub resolved_count: usize,
    pub unresolved_count: usize,
    pub by_type: HashMap<String, usize>,
    pub by_tool: HashMap<String, usize>,
}

/// Error database store using memvid-backed MuseStore
pub struct ErrorDbStore {
    store: std::sync::Arc<crate::muse::memvid_store::MuseStore>,
}

impl ErrorDbStore {
    /// Create using the project's shared MuseStore
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            store: shared_muse_store()?,
        })
    }

    /// Create with a custom MuseStore (for testing)
    pub fn with_store(store: std::sync::Arc<crate::muse::memvid_store::MuseStore>) -> Self {
        Self { store }
    }

    /// Load all errors, deduplicating by URI (latest version wins)
    async fn all_errors(&self) -> Result<Vec<ErrorEntry>, String> {
        let entries = self.store.get_by_scope(ScopeRegistry::MUSE_ERROR).await?;
        let mut by_uri: HashMap<String, (u64, ErrorEntry)> = HashMap::new();
        for entry in entries {
            if entry.text.contains("\"deleted\":true") {
                by_uri.remove(&entry.uri);
                continue;
            }
            if let Ok(item) = serde_json::from_str::<ErrorEntry>(&entry.text) {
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

    /// Load all solutions, deduplicating by URI (latest version wins)
    async fn all_solutions(&self) -> Result<Vec<ErrorSolution>, String> {
        let entries = self
            .store
            .get_by_scope(ScopeRegistry::MUSE_ERROR_SOLUTION)
            .await?;
        let mut by_uri: HashMap<String, (u64, ErrorSolution)> = HashMap::new();
        for entry in entries {
            if entry.text.contains("\"deleted\":true") {
                by_uri.remove(&entry.uri);
                continue;
            }
            if let Ok(item) = serde_json::from_str::<ErrorSolution>(&entry.text) {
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

    /// Track a new error
    pub async fn track(&self, entry: ErrorEntry) -> Result<(), String> {
        let uri = format!("{}{}", ScopeRegistry::MUSE_ERROR, entry.id);
        let json = serde_json::to_string(&entry)
            .map_err(|e| format!("Failed to serialize error entry: {}", e))?;
        retry_lock_busy_async(|| async {
            self.store
                .put_and_commit(&uri, &entry.id, json.as_bytes(), vec![])
                .await
        })
        .await?;
        Ok(())
    }

    /// Load all errors
    pub async fn load_errors(&self) -> Result<Vec<ErrorEntry>, String> {
        self.all_errors().await
    }

    /// Load all solutions
    pub async fn load_solutions(&self) -> Result<Vec<ErrorSolution>, String> {
        self.all_solutions().await
    }

    /// Save a new solution
    pub async fn save_solution(&self, solution: ErrorSolution) -> Result<(), String> {
        let uri = format!("{}{}", ScopeRegistry::MUSE_ERROR_SOLUTION, solution.id);
        let json = serde_json::to_string(&solution)
            .map_err(|e| format!("Failed to serialize error solution: {}", e))?;
        retry_lock_busy_async(|| async {
            self.store
                .put_and_commit(&uri, &solution.id, json.as_bytes(), vec![])
                .await
        })
        .await?;
        Ok(())
    }

    /// Save all solutions (append new versions — dedup on read)
    pub async fn save_all_solutions(&self, solutions: &[ErrorSolution]) -> Result<(), String> {
        for solution in solutions {
            self.save_solution(solution.clone()).await?;
        }
        Ok(())
    }

    /// Mark an error as resolved (writes updated entry)
    pub async fn resolve_error(&self, error_id: &str, resolution: String) -> Result<(), String> {
        let mut entries = self.all_errors().await?;
        if let Some(entry) = entries.iter_mut().find(|e| e.id == error_id) {
            entry.resolve(resolution);
            let uri = format!("{}{}", ScopeRegistry::MUSE_ERROR, entry.id);
            let json = serde_json::to_string(entry)
                .map_err(|e| format!("Failed to serialize resolved entry: {}", e))?;
            retry_lock_busy_async(|| async {
                self.store
                    .put_and_commit(&uri, &entry.id, json.as_bytes(), vec![])
                    .await
            })
            .await?;
            Ok(())
        } else {
            Err(format!("Error {} not found", error_id))
        }
    }

    /// Get recent errors for a specific file
    pub async fn recent_errors_by_file(
        &self,
        file_path: &str,
        limit: usize,
    ) -> Result<Vec<ErrorEntry>, String> {
        let entries = self.all_errors().await?;
        let mut filtered: Vec<ErrorEntry> = entries
            .into_iter()
            .filter(|e| {
                e.file_path
                    .as_ref()
                    .map(|p| p == file_path)
                    .unwrap_or(false)
            })
            .collect();
        filtered.sort_by_key(|entry| std::cmp::Reverse(entry.timestamp));
        filtered.truncate(limit);
        Ok(filtered)
    }

    /// Get all unresolved errors
    pub async fn unresolved_errors(&self) -> Result<Vec<ErrorEntry>, String> {
        let entries = self.all_errors().await?;
        Ok(entries.into_iter().filter(|e| !e.resolved).collect())
    }

    /// Get statistics about errors
    pub async fn stats(&self) -> Result<ErrorStats, String> {
        let entries = self.all_errors().await?;
        let solutions = self.all_solutions().await?;

        let mut by_type = HashMap::new();
        let mut by_tool = HashMap::new();
        let mut resolved_count = 0;

        for entry in &entries {
            *by_type.entry(entry.error_type.clone()).or_insert(0) += 1;
            *by_tool.entry(entry.tool_name.clone()).or_insert(0) += 1;
            if entry.resolved {
                resolved_count += 1;
            }
        }

        Ok(ErrorStats {
            total_errors: entries.len(),
            total_solutions: solutions.len(),
            resolved_count,
            unresolved_count: entries.len() - resolved_count,
            by_type,
            by_tool,
        })
    }
}

async fn retry_lock_busy_async<T, Fut, F>(mut op: F) -> Result<T, String>
where
    Fut: std::future::Future<Output = Result<T, String>>,
    F: FnMut() -> Fut,
{
    let lock = TANTIVY_WRITER_LOCK.get_or_init(|| tokio::sync::Mutex::new(()));
    let _guard = lock.lock().await;
    let mut last_error = None;
    for attempt in 0..LOCK_RETRY_ATTEMPTS {
        match op().await {
            Ok(value) => return Ok(value),
            Err(err) => {
                if !is_lock_busy_error(&err) {
                    return Err(err);
                }
                last_error = Some(err);
                if attempt + 1 < LOCK_RETRY_ATTEMPTS {
                    tokio::time::sleep(lock_retry_delay(attempt)).await;
                }
            }
        }
    }

    Err(last_error.unwrap_or_else(|| "Lock-busy operation failed".to_string()))
}

fn is_lock_busy_error(message: &str) -> bool {
    message.contains("LockBusy")
        || message.contains("Failed to acquire Lockfile")
        || message.contains("Failed to acquire index lock")
        || message.contains("index writer unavailable")
}

fn lock_retry_delay(attempt: u64) -> Duration {
    Duration::from_millis((LOCK_RETRY_BASE_DELAY_MS * (attempt + 1)).min(LOCK_RETRY_MAX_DELAY_MS))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn test_store() -> (TempDir, ErrorDbStore) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test_errordb.muse");
        let muse = crate::muse::memvid_store::MuseStore::create(path).unwrap();
        let store = ErrorDbStore::with_store(std::sync::Arc::new(muse));
        (dir, store)
    }

    #[tokio::test]
    async fn test_track_error() {
        let (_dir, store) = test_store();
        let entry = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "error[E0308]".into(),
            Some("src/main.rs".into()),
            None,
        );
        store.track(entry).await.unwrap();
        let entries = store.load_errors().await.unwrap();
        assert_eq!(entries.len(), 1);
    }

    #[tokio::test]
    async fn test_resolve_error() {
        let (_dir, store) = test_store();
        let entry = ErrorEntry::new("Bash".into(), "compile".into(), "error".into(), None, None);
        let id = entry.id.clone();
        store.track(entry).await.unwrap();
        store.resolve_error(&id, "fixed".to_string()).await.unwrap();
        let entries = store.load_errors().await.unwrap();
        assert!(entries[0].resolved);
    }

    #[tokio::test]
    async fn test_save_and_load_solutions() {
        let (_dir, store) = test_store();
        let solution = ErrorSolution::new("E0308".into(), "use as".into(), vec!["rust".into()]);
        store.save_solution(solution).await.unwrap();
        let solutions = store.load_solutions().await.unwrap();
        assert_eq!(solutions.len(), 1);
    }

    #[tokio::test]
    async fn test_recent_errors_by_file() {
        let (_dir, store) = test_store();
        for i in 0..5 {
            let entry = ErrorEntry::new(
                "Bash".into(),
                "compile".into(),
                format!("error {}", i),
                Some("src/main.rs".into()),
                None,
            );
            store.track(entry).await.unwrap();
        }
        let recent = store.recent_errors_by_file("src/main.rs", 3).await.unwrap();
        assert_eq!(recent.len(), 3);
    }

    #[tokio::test]
    async fn test_error_stats() {
        let (_dir, store) = test_store();
        store
            .track(ErrorEntry::new(
                "Bash".into(),
                "compile".into(),
                "e1".into(),
                None,
                None,
            ))
            .await
            .unwrap();
        store
            .track(ErrorEntry::new(
                "Bash".into(),
                "test".into(),
                "e2".into(),
                None,
                None,
            ))
            .await
            .unwrap();
        store
            .track(ErrorEntry::new(
                "Edit".into(),
                "compile".into(),
                "e3".into(),
                None,
                None,
            ))
            .await
            .unwrap();
        let stats = store.stats().await.unwrap();
        assert_eq!(stats.total_errors, 3);
        assert_eq!(stats.by_type.len(), 2);
    }
}
