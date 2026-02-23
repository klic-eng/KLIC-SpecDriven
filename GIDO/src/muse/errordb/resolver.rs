//! Auto-Resolution Detector
//!
//! Detects when errors are auto-resolved based on time window and file activity.

use crate::muse::errordb::types::ErrorEntry;
use chrono::{DateTime, Duration, Utc};

/// Error resolver with configurable resolution window
pub struct ErrorResolver {
    resolution_window: Duration,
}

impl ErrorResolver {
    /// Create a new resolver with a custom resolution window
    pub fn new(resolution_window: Duration) -> Self {
        Self { resolution_window }
    }

    /// Create a resolver with the default 5-minute window
    pub fn default_window() -> Self {
        Self::new(Duration::minutes(5))
    }

    /// Check if an error entry is within the resolution window
    pub fn is_within_resolution_window(&self, entry: &ErrorEntry) -> bool {
        let elapsed = Utc::now() - entry.timestamp;
        elapsed < self.resolution_window
    }

    /// Find errors that can potentially be auto-resolved
    /// - Not already resolved
    /// - Matches the given file path
    /// - Within the resolution window
    pub fn find_resolvable<'a>(
        &self,
        errors: &'a [ErrorEntry],
        file_path: &str,
    ) -> Vec<&'a ErrorEntry> {
        errors
            .iter()
            .filter(|e| {
                !e.resolved
                    && e.file_path
                        .as_ref()
                        .map(|p| p == file_path)
                        .unwrap_or(false)
                    && self.is_within_resolution_window(e)
            })
            .collect()
    }

    /// Get IDs of errors that should be auto-resolved for a file
    pub fn should_auto_resolve(&self, errors: &[ErrorEntry], file_path: &str) -> Vec<String> {
        self.find_resolvable(errors, file_path)
            .into_iter()
            .map(|e| e.id.clone())
            .collect()
    }

    /// Mark errors as resolved for a specific file within the window
    pub fn mark_resolved(&self, errors: &mut [ErrorEntry], file_path: &str, resolution: &str) {
        for entry in errors.iter_mut() {
            if !entry.resolved
                && entry
                    .file_path
                    .as_ref()
                    .map(|p| p == file_path)
                    .unwrap_or(false)
                && self.is_within_resolution_window(entry)
            {
                entry.resolve(resolution.to_string());
            }
        }
    }

    /// Get the resolution window duration
    pub fn window(&self) -> Duration {
        self.resolution_window
    }

    /// Check if a specific timestamp is within the window
    pub fn is_timestamp_in_window(&self, timestamp: DateTime<Utc>) -> bool {
        let elapsed = Utc::now() - timestamp;
        elapsed < self.resolution_window
    }
}

impl Default for ErrorResolver {
    fn default() -> Self {
        Self::default_window()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_resolved_within_window() {
        let mut entry = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "E0308".into(),
            Some("src/main.rs".into()),
            None,
        );
        entry.timestamp = Utc::now() - Duration::minutes(3);
        let resolver = ErrorResolver::new(Duration::minutes(5));
        assert!(resolver.is_within_resolution_window(&entry));
    }

    #[test]
    fn test_detect_expired_window() {
        let mut entry = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "E0308".into(),
            Some("src/main.rs".into()),
            None,
        );
        entry.timestamp = Utc::now() - Duration::minutes(10);
        let resolver = ErrorResolver::new(Duration::minutes(5));
        assert!(!resolver.is_within_resolution_window(&entry));
    }

    #[test]
    fn test_find_resolvable_errors() {
        let resolver = ErrorResolver::new(Duration::minutes(5));

        // Old error (outside window)
        let mut old_error = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "old".into(),
            Some("a.rs".into()),
            None,
        );
        old_error.timestamp = Utc::now() - Duration::minutes(10);

        // Recent error (within window)
        let recent_error = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "recent".into(),
            Some("b.rs".into()),
            None,
        );

        // Already resolved error
        let mut resolved_error = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "done".into(),
            Some("c.rs".into()),
            None,
        );
        resolved_error.resolved = true;

        let errors = vec![old_error, recent_error, resolved_error];
        let resolvable = resolver.find_resolvable(&errors, "b.rs");
        assert_eq!(resolvable.len(), 1);
        assert_eq!(resolvable[0].error_message, "recent");
    }

    #[test]
    fn test_default_window() {
        let resolver = ErrorResolver::default();
        assert_eq!(resolver.window(), Duration::minutes(5));
    }

    #[test]
    fn test_should_auto_resolve_returns_ids() {
        let resolver = ErrorResolver::new(Duration::minutes(5));

        let entry = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "test".into(),
            Some("src/lib.rs".into()),
            None,
        );
        let id = entry.id.clone();

        let errors = vec![entry];
        let ids = resolver.should_auto_resolve(&errors, "src/lib.rs");
        assert_eq!(ids.len(), 1);
        assert_eq!(ids[0], id);
    }

    #[test]
    fn test_mark_resolved() {
        let resolver = ErrorResolver::new(Duration::minutes(5));

        let entry = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "test".into(),
            Some("src/lib.rs".into()),
            None,
        );

        let mut errors = vec![entry];
        resolver.mark_resolved(&mut errors, "src/lib.rs", "Auto-fixed");

        assert!(errors[0].resolved);
        assert_eq!(errors[0].resolution, Some("Auto-fixed".to_string()));
    }

    #[test]
    fn test_no_match_different_file() {
        let resolver = ErrorResolver::new(Duration::minutes(5));

        let entry = ErrorEntry::new(
            "Bash".into(),
            "compile".into(),
            "test".into(),
            Some("src/a.rs".into()),
            None,
        );

        let errors = vec![entry];
        let resolvable = resolver.find_resolvable(&errors, "src/b.rs");
        assert!(resolvable.is_empty());
    }

    #[test]
    fn test_no_file_path() {
        let resolver = ErrorResolver::new(Duration::minutes(5));

        let entry = ErrorEntry::new("Bash".into(), "compile".into(), "test".into(), None, None);

        let errors = vec![entry];
        let resolvable = resolver.find_resolvable(&errors, "src/lib.rs");
        assert!(resolvable.is_empty());
    }
}
