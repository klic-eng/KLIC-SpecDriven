//! Error KB JSONL Store
//!
//! JSONL-based storage for errors and solutions

use crate::muse::errordb::types::{ErrorEntry, ErrorSolution};
use crate::muse::storage::JsonlStorage;
use std::collections::HashMap;
use std::path::PathBuf;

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

/// Error database store using JSONL files
pub struct ErrorDbStore {
    errors: JsonlStorage,
    solutions: JsonlStorage,
}

impl ErrorDbStore {
    /// Create a new ErrorDbStore
    pub fn new(base_dir: PathBuf) -> Self {
        Self {
            errors: JsonlStorage::new(base_dir.join("errordb.jsonl")),
            solutions: JsonlStorage::new(base_dir.join("error_solutions.jsonl")),
        }
    }

    /// Track a new error
    pub async fn track(&self, entry: ErrorEntry) -> Result<(), String> {
        self.errors.append(&entry).await
    }

    /// Load all errors
    pub async fn load_errors(&self) -> Result<Vec<ErrorEntry>, String> {
        self.errors.load_all().await
    }

    /// Load all solutions
    pub async fn load_solutions(&self) -> Result<Vec<ErrorSolution>, String> {
        self.solutions.load_all().await
    }

    /// Save a new solution
    pub async fn save_solution(&self, solution: ErrorSolution) -> Result<(), String> {
        self.solutions.append(&solution).await
    }

    /// Save all solutions (overwrite)
    pub async fn save_all_solutions(&self, solutions: &[ErrorSolution]) -> Result<(), String> {
        self.solutions.save_all(solutions).await
    }

    /// Mark an error as resolved
    pub async fn resolve_error(&self, error_id: &str, resolution: String) -> Result<(), String> {
        let mut entries: Vec<ErrorEntry> = self.errors.load_all().await?;
        if let Some(entry) = entries.iter_mut().find(|e| e.id == error_id) {
            entry.resolve(resolution);
            self.errors.save_all(&entries).await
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
        let entries: Vec<ErrorEntry> = self.errors.load_all().await?;
        let mut filtered: Vec<ErrorEntry> = entries
            .into_iter()
            .filter(|e| {
                e.file_path
                    .as_ref()
                    .map(|p| p == file_path)
                    .unwrap_or(false)
            })
            .collect();
        filtered.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        filtered.truncate(limit);
        Ok(filtered)
    }

    /// Get all unresolved errors
    pub async fn unresolved_errors(&self) -> Result<Vec<ErrorEntry>, String> {
        let entries: Vec<ErrorEntry> = self.errors.load_all().await?;
        Ok(entries.into_iter().filter(|e| !e.resolved).collect())
    }

    /// Get statistics about errors
    pub async fn stats(&self) -> Result<ErrorStats, String> {
        let entries: Vec<ErrorEntry> = self.errors.load_all().await?;
        let solutions: Vec<ErrorSolution> = self.solutions.load_all().await?;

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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_track_error() {
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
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
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
        let entry = ErrorEntry::new("Bash".into(), "compile".into(), "error".into(), None, None);
        let id = entry.id.clone();
        store.track(entry).await.unwrap();
        store.resolve_error(&id, "fixed".to_string()).await.unwrap();
        let entries = store.load_errors().await.unwrap();
        assert!(entries[0].resolved);
    }

    #[tokio::test]
    async fn test_save_and_load_solutions() {
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
        let solution = ErrorSolution::new("E0308".into(), "use as".into(), vec!["rust".into()]);
        store.save_solution(solution).await.unwrap();
        let solutions = store.load_solutions().await.unwrap();
        assert_eq!(solutions.len(), 1);
    }

    #[tokio::test]
    async fn test_recent_errors_by_file() {
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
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
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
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
