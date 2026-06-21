//! ScopeIndex — O(1) scope-based lookup for MuseStore
//!
//! In-memory index mapping scope prefixes to frame_ids.
//! Avoids O(n) timeline scans for `get_by_scope()` queries.
//!
//! # In-Flight Visibility Window
//!
//! The index is updated **only** by `put_and_commit()`. If a caller uses
//! the two-step `put()` → `commit()` path, the index is **not** updated.
//! This means `get_by_scope()` will not return the newly committed frame
//! until the index is rebuilt (e.g., on store reopen).
//!
//! This is intentional: `put()` + `commit()` is used internally for bulk
//! imports where rebuilding the index per-entry would be wasteful. Callers
//! who need immediate visibility must use `put_and_commit()`.

use std::collections::HashMap;
use std::num::NonZeroU64;

/// Scope-based index for fast frame lookups
///
/// Maps scope prefixes (e.g., "gido://muse/observation/") to frame IDs.
/// Built once at startup and updated incrementally on `put_and_commit`.
pub struct ScopeIndex {
    /// scope prefix → frame_id 목록
    by_scope: HashMap<String, Vec<u64>>,
}

impl ScopeIndex {
    /// Create empty index
    pub fn new() -> Self {
        Self {
            by_scope: HashMap::new(),
        }
    }

    /// Build index from existing memvid store
    ///
    /// **주의:** 순환 참조 방지를 위해 raw Memvid timeline API 직접 사용.
    /// MuseStore::get_by_scope는 이 인덱스에 의존하므로 사용 불가.
    pub fn build_from_memvid(mem: &mut memvid_core::Memvid) -> Result<Self, String> {
        let mut index = Self::new();

        // Timeline을 통해 전체 frame 스캔
        let query = memvid_core::TimelineQuery {
            limit: NonZeroU64::new(100_000),
            since: None,
            until: None,
            reverse: false,
            temporal: None,
        };

        let entries = mem.timeline(query).map_err(|e| e.to_string())?;

        // 각 entry의 URI를 분석하여 scope별 frame_id 수집
        for entry in entries {
            if let Some(uri) = entry.uri.as_deref() {
                // URI에서 scope 추출 (e.g., "gido://muse/observation/123" → "gido://muse/observation/")
                let scope = extract_scope(uri);
                if !scope.is_empty() {
                    index
                        .by_scope
                        .entry(scope)
                        .or_default()
                        .push(entry.frame_id);
                }
            }
        }

        Ok(index)
    }

    /// Add a frame to the index (called after put_and_commit)
    pub fn add_frame(&mut self, uri: &str, frame_id: u64) {
        let scope = extract_scope(uri);
        if !scope.is_empty() {
            self.by_scope.entry(scope).or_default().push(frame_id);
        }
    }

    /// Get frame IDs for a scope
    pub fn frame_ids_for_scope(&self, scope: &str) -> &[u64] {
        self.by_scope
            .get(scope)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Internal access for testing
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.by_scope.len()
    }
}

impl Default for ScopeIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// Extract scope prefix from URI
///
/// "gido://muse/observation/123" → "gido://muse/observation/"
/// "gido://sponte/confirmed/latest" → "gido://sponte/"
/// "invalid" → ""
fn extract_scope(uri: &str) -> String {
    if !uri.starts_with("gido://") {
        return String::new();
    }

    let rest = &uri[7..];
    if rest.is_empty() {
        return String::new();
    }

    let segments: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
    if segments.is_empty() {
        return String::new();
    }

    if segments[0] == "muse" {
        if segments.len() >= 2 {
            return format!("gido://muse/{}/", segments[1]);
        }
        return "gido://muse/".to_string();
    }

    if segments.len() == 1 {
        return format!("gido://{}/", segments[0]);
    }

    format!("gido://{}/", segments[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use memvid_core::Memvid;
    use tempfile::TempDir;

    fn retry_lock_busy_operation<T, F, E>(mut op: F) -> Result<T, E>
    where
        F: FnMut() -> Result<T, E>,
        E: std::fmt::Display,
    {
        let mut last_error = None;
        for attempt in 0..48 {
            match op() {
                Ok(value) => return Ok(value),
                Err(err) => {
                    let message = err.to_string();
                    if !message.contains("LockBusy")
                        && !message.contains("index lock")
                        && !message.contains("index writer unavailable")
                    {
                        return Err(err);
                    }
                    last_error = Some(err);
                    if attempt < 47 {
                        std::thread::sleep(std::time::Duration::from_millis(
                            (25 * (attempt + 1)).min(250),
                        ));
                    }
                }
            }
        }

        Err(last_error.expect("retry loop should have captured an error"))
    }

    fn create_memvid(path: &std::path::Path) -> Memvid {
        retry_lock_busy_operation(|| Memvid::create(path)).unwrap()
    }

    fn open_memvid(path: &std::path::Path) -> Memvid {
        retry_lock_busy_operation(|| Memvid::open(path)).unwrap()
    }

    fn commit_memvid(mem: &mut Memvid) {
        retry_lock_busy_operation(|| mem.commit()).unwrap()
    }

    #[test]
    fn test_extract_scope() {
        assert_eq!(
            extract_scope("gido://muse/observation/123"),
            "gido://muse/observation/"
        );
        assert_eq!(
            extract_scope("gido://muse/pattern/abc"),
            "gido://muse/pattern/"
        );
        assert_eq!(
            extract_scope("gido://sponte/confirmed/latest"),
            "gido://sponte/"
        );
        assert_eq!(extract_scope("gido://kg/uuid-123"), "gido://kg/");
        assert_eq!(extract_scope("invalid"), "");
        assert_eq!(extract_scope("gido://single"), "gido://single/");
    }

    #[test]
    fn test_scope_index_empty() {
        let index = ScopeIndex::new();
        assert_eq!(
            index.frame_ids_for_scope("gido://muse/observation/").len(),
            0
        );
    }

    #[test]
    fn test_scope_index_add_frame() {
        let mut index = ScopeIndex::new();
        index.add_frame("gido://muse/observation/123", 100);
        index.add_frame("gido://muse/observation/456", 101);
        index.add_frame("gido://muse/pattern/789", 102);

        let ids = index.frame_ids_for_scope("gido://muse/observation/");
        assert_eq!(ids, &[100, 101]);

        let pattern_ids = index.frame_ids_for_scope("gido://muse/pattern/");
        assert_eq!(pattern_ids, &[102]);
    }

    #[test]
    fn test_scope_index_add_frame_for_muse_scope_prefix() {
        let mut index = ScopeIndex::new();
        index.add_frame("gido://muse/observation/0", 42);

        let ids = index.frame_ids_for_scope("gido://muse/observation/");
        assert_eq!(ids, &[42]);
    }

    #[test]
    fn test_scope_index_build_from_memvid() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("test.muse");
        let mut mem = create_memvid(&path);

        // Add some frames
        let opts1 = memvid_core::PutOptions::builder()
            .uri("gido://muse/observation/1")
            .title("Obs1")
            .search_text("test obs 1")
            .build();
        mem.put_bytes_with_options(b"obs1", opts1).unwrap();

        let opts2 = memvid_core::PutOptions::builder()
            .uri("gido://muse/observation/2")
            .title("Obs2")
            .search_text("test obs 2")
            .build();
        mem.put_bytes_with_options(b"obs2", opts2).unwrap();

        let opts3 = memvid_core::PutOptions::builder()
            .uri("gido://muse/pattern/1")
            .title("Pattern1")
            .search_text("test pattern")
            .build();
        mem.put_bytes_with_options(b"pattern1", opts3).unwrap();

        commit_memvid(&mut mem);

        // Build index
        let index = ScopeIndex::build_from_memvid(&mut mem).unwrap();

        // Verify
        let obs_ids = index.frame_ids_for_scope("gido://muse/observation/");
        assert_eq!(obs_ids.len(), 2);

        let pattern_ids = index.frame_ids_for_scope("gido://muse/pattern/");
        assert_eq!(pattern_ids.len(), 1);
    }

    #[test]
    fn test_scope_index_default() {
        let index = ScopeIndex::default();
        assert_eq!(index.len(), 0);
    }

    // === Task 4: ScopeIndex behavior validation ===

    #[test]
    fn test_startup_build_matches_actual_frames() {
        // Validates that ScopeIndex built at open time contains all committed frames
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("build_test.muse");
        let mut mem = create_memvid(&path);

        // Add frames across multiple scopes
        for i in 0..5 {
            let opts = memvid_core::PutOptions::builder()
                .uri(&format!("gido://muse/observation/{}", i))
                .title(&format!("Obs{}", i))
                .search_text(&format!("observation number {}", i))
                .build();
            mem.put_bytes_with_options(b"obs", opts).unwrap();
        }
        for i in 0..3 {
            let opts = memvid_core::PutOptions::builder()
                .uri(&format!("gido://muse/pattern/{}", i))
                .title(&format!("Pat{}", i))
                .search_text(&format!("pattern number {}", i))
                .build();
            mem.put_bytes_with_options(b"pat", opts).unwrap();
        }
        // Non-gido URI should be ignored
        let opts = memvid_core::PutOptions::builder()
            .uri("other://ignored/1")
            .title("Ignored")
            .search_text("should not appear in scope index")
            .build();
        mem.put_bytes_with_options(b"ignored", opts).unwrap();
        commit_memvid(&mut mem);

        // Build index from memvid (simulates MuseStore::open)
        let index = ScopeIndex::build_from_memvid(&mut mem).unwrap();

        // Verify total indexed scopes
        assert_eq!(
            index.len(),
            2,
            "should index exactly 2 scopes (observation + pattern)"
        );
        assert_eq!(
            index.frame_ids_for_scope("gido://muse/observation/").len(),
            5
        );
        assert_eq!(index.frame_ids_for_scope("gido://muse/pattern/").len(), 3);
        assert_eq!(index.frame_ids_for_scope("other://ignored/").len(), 0);
    }

    #[test]
    fn test_put_then_add_frame_updates_index() {
        // Validates that add_frame correctly updates the index post-commit
        let mut index = ScopeIndex::new();
        assert_eq!(index.frame_ids_for_scope("gido://muse/instinct/").len(), 0);

        index.add_frame("gido://muse/instinct/0", 10);
        index.add_frame("gido://muse/instinct/1", 20);
        index.add_frame("gido://muse/instinct/2", 30);

        let ids = index.frame_ids_for_scope("gido://muse/instinct/");
        assert_eq!(ids, &[10, 20, 30]);

        // Adding to a different scope doesn't affect the first
        index.add_frame("gido://muse/observation/0", 40);
        assert_eq!(index.frame_ids_for_scope("gido://muse/instinct/").len(), 3);
        assert_eq!(
            index.frame_ids_for_scope("gido://muse/observation/").len(),
            1
        );
    }

    #[test]
    fn test_index_matches_manual_timeline_scan() {
        // CRITICAL VALIDATION: ScopeIndex frame IDs must match what timeline scan produces
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("match_test.muse");
        let mut mem = create_memvid(&path);

        // Add frames across 3 scopes
        let uris = vec![
            "gido://muse/observation/a",
            "gido://muse/observation/b",
            "gido://muse/pattern/x",
            "gido://muse/observation/c",
            "gido://muse/suggestion/1",
            "gido://muse/pattern/y",
        ];
        for uri in &uris {
            let opts = memvid_core::PutOptions::builder()
                .uri(*uri)
                .title(*uri)
                .search_text(*uri)
                .build();
            mem.put_bytes_with_options(uri.as_bytes(), opts).unwrap();
        }
        commit_memvid(&mut mem);

        // 1. Build ScopeIndex
        let index = ScopeIndex::build_from_memvid(&mut mem).unwrap();

        // 2. Manual timeline scan — collect frame IDs per scope
        let query = memvid_core::TimelineQuery {
            limit: NonZeroU64::new(100_000),
            since: None,
            until: None,
            reverse: false,
            temporal: None,
        };
        let entries = mem.timeline(query).unwrap();

        let mut manual_by_scope: std::collections::HashMap<String, Vec<u64>> =
            std::collections::HashMap::new();
        for entry in &entries {
            if let Some(uri) = entry.uri.as_deref() {
                let scope = extract_scope(uri);
                if !scope.is_empty() {
                    manual_by_scope
                        .entry(scope)
                        .or_default()
                        .push(entry.frame_id);
                }
            }
        }

        // 3. Assert: ScopeIndex matches manual scan for every scope
        for (scope, manual_ids) in &manual_by_scope {
            let index_ids = index.frame_ids_for_scope(scope);
            assert_eq!(
                index_ids,
                manual_ids.as_slice(),
                "ScopeIndex mismatch for scope '{}': index={:?}, manual={:?}",
                scope,
                index_ids,
                manual_ids
            );
        }

        // Also verify reverse: every scope in index exists in manual scan
        for scope in &[
            "gido://muse/observation/",
            "gido://muse/pattern/",
            "gido://muse/suggestion/",
        ] {
            assert!(
                manual_by_scope.contains_key(*scope),
                "manual scan missing scope '{}'",
                scope
            );
        }
    }

    #[test]
    fn test_incremental_add_matches_timeline_after_reopen() {
        // Validates: put_and_commit → index update → reopen → rebuild matches
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("reopen_test.muse");

        // Phase 1: create with some data
        {
            let mut mem = create_memvid(&path);
            for i in 0..3 {
                let opts = memvid_core::PutOptions::builder()
                    .uri(&format!("gido://muse/observation/phase1-{}", i))
                    .title(&format!("P1-{}", i))
                    .search_text(&format!("phase1 obs {}", i))
                    .build();
                mem.put_bytes_with_options(b"p1", opts).unwrap();
            }
            commit_memvid(&mut mem);
        }

        // Phase 2: open, add more, track index
        let mut index = {
            let mut mem = open_memvid(&path);
            let idx = ScopeIndex::build_from_memvid(&mut mem).unwrap();
            assert_eq!(idx.frame_ids_for_scope("gido://muse/observation/").len(), 3);

            // Add more frames
            for i in 0..2 {
                let opts = memvid_core::PutOptions::builder()
                    .uri(&format!("gido://muse/observation/phase2-{}", i))
                    .title(&format!("P2-{}", i))
                    .search_text(&format!("phase2 obs {}", i))
                    .build();
                mem.put_bytes_with_options(b"p2", opts).unwrap();
            }
            commit_memvid(&mut mem);

            // Simulate put_and_commit's index update
            let mut idx = idx;
            let query = memvid_core::TimelineQuery {
                limit: NonZeroU64::new(100_000),
                since: None,
                until: None,
                reverse: false,
                temporal: None,
            };
            let entries = mem.timeline(query).unwrap();
            for entry in &entries {
                if let Some(uri) = entry.uri.as_deref() {
                    if uri.starts_with("gido://muse/observation/phase2-") {
                        idx.add_frame(uri, entry.frame_id);
                    }
                }
            }
            idx
        };

        assert_eq!(
            index.frame_ids_for_scope("gido://muse/observation/").len(),
            5
        );

        // Phase 3: reopen and rebuild — must match
        let mut mem = open_memvid(&path);
        let rebuilt = ScopeIndex::build_from_memvid(&mut mem).unwrap();
        let original_ids = index.frame_ids_for_scope("gido://muse/observation/");
        let rebuilt_ids = rebuilt.frame_ids_for_scope("gido://muse/observation/");
        assert_eq!(
            original_ids.len(),
            rebuilt_ids.len(),
            "index count mismatch after reopen: {} vs {}",
            original_ids.len(),
            rebuilt_ids.len()
        );
        // Frame IDs should be the same set (order preserved by timeline)
        assert_eq!(original_ids, rebuilt_ids, "frame ID mismatch after reopen");
    }
}
