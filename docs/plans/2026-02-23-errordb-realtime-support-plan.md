# Error Knowledge Base + Real-time Support Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add an Error Knowledge Base to GIDO MUSE that collects errors from Claude Code sessions via hooks, stores them in JSONL, and provides real-time solution suggestions via BM25 search.

**Architecture:** Extend MUSE with a new `errordb` submodule containing types, JSONL store, BM25 search, error classifier, and auto-resolution detector. Add `ErrorDb` subcommand to `MuseCommand` enum. Claude Code hooks integrate via native `gido hooks trigger` handlers (post-tool, pre-tool, stop) using JSON stdin/stdout protocol — NOT shell env vars.

**Review Fixes Applied:** C1 (match &self ownership), C2 (hook JSON protocol), H1 (stats double-counting), M1 (duplicate pub mod)

**Tech Stack:** Rust (existing: serde, chrono, regex, uuid, clap), JSONL storage via existing `JsonlStorage`

---

## Review Fixes Applied (2026-02-23)

| ID | Severity | Issue | Fix Location |
|----|----------|-------|-------------|
| C1 | CRITICAL | `MuseCommand::run(self)` uses `match &self`, so `ErrorDbCommand::run()` must take `&self` not `self` | Task 6: ErrorDbCommand impl |
| C2 | CRITICAL | Hook scripts used non-existent env vars (`$EXIT_CODE`, `$STDERR`). Claude Code uses JSON stdin/stdout protocol | Task 7: Native trigger handlers |
| H1 | HIGH | `stats.total_solutions + new_solutions` double-counts after `save_all_solutions()` | Task 6: run_analyze() |
| M1 | MEDIUM | Duplicate `pub mod errordb;` in Task 1 and Task 7 | Task 7: removed, kept in Task 1 |

---

## Task 1: ErrorDb Types

**Files:**
- Create: `GIDO/src/muse/errordb/types.rs`
- Create: `GIDO/src/muse/errordb/mod.rs`
- Modify: `GIDO/src/muse/mod.rs`
- Test: `GIDO/src/muse/errordb/types.rs` (inline tests)

**Step 1: Write the failing test**

Add to `GIDO/src/muse/errordb/types.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_entry_new() {
        let entry = ErrorEntry::new(
            "Bash".to_string(),
            "compile".to_string(),
            "error[E0308]: mismatched types".to_string(),
            Some("src/main.rs".to_string()),
            None,
        );
        assert!(entry.id.starts_with("err_"));
        assert_eq!(entry.tool_name, "Bash");
        assert_eq!(entry.error_type, "compile");
        assert!(!entry.resolved);
        assert!(entry.tags.is_empty());
    }

    #[test]
    fn test_error_solution_new() {
        let solution = ErrorSolution::new(
            "E0308".to_string(),
            "Use type casting with `as` keyword".to_string(),
            vec!["rust".to_string(), "type".to_string()],
        );
        assert!(solution.id.starts_with("sol_"));
        assert_eq!(solution.confidence, 0.0);
        assert_eq!(solution.apply_count, 0);
        assert_eq!(solution.success_count, 0);
    }

    #[test]
    fn test_error_solution_record_success() {
        let mut solution = ErrorSolution::new(
            "E0308".to_string(),
            "cast with as".to_string(),
            vec![],
        );
        solution.record_apply(true);
        solution.record_apply(true);
        solution.record_apply(false);
        assert_eq!(solution.apply_count, 3);
        assert_eq!(solution.success_count, 2);
        // confidence = success/apply = 2/3 ≈ 0.667
        assert!((solution.confidence - 0.667).abs() < 0.01);
    }

    #[test]
    fn test_error_entry_serialization() {
        let entry = ErrorEntry::new(
            "Bash".to_string(),
            "compile".to_string(),
            "error".to_string(),
            None,
            None,
        );
        let json = serde_json::to_string(&entry).unwrap();
        let deserialized: ErrorEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, entry.id);
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::types -- --nocapture`
Expected: FAIL (module doesn't exist)

**Step 3: Write minimal implementation**

Create `GIDO/src/muse/errordb/mod.rs`:

```rust
//! Error Knowledge Base
//!
//! Claude Code 세션에서 발생하는 에러를 수집하고
//! BM25 검색으로 유사 에러 해결책을 실시간 제안

pub mod types;
pub mod store;
pub mod search;
pub mod classifier;
pub mod resolver;

pub use types::{ErrorEntry, ErrorSolution};
pub use store::ErrorDbStore;
pub use search::ErrorDbSearch;
pub use classifier::ErrorClassifier;
pub use resolver::ErrorResolver;
```

Create `GIDO/src/muse/errordb/types.rs`:

```rust
//! Error KB Types

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 에러 이력 엔트리
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub tool_name: String,
    pub error_type: String,
    pub error_message: String,
    pub file_path: Option<String>,
    pub context: Option<String>,
    pub resolved: bool,
    pub resolution: Option<String>,
    pub tags: Vec<String>,
}

impl ErrorEntry {
    pub fn new(
        tool_name: String,
        error_type: String,
        error_message: String,
        file_path: Option<String>,
        context: Option<String>,
    ) -> Self {
        Self {
            id: format!("err_{}", uuid::Uuid::new_v4()),
            timestamp: Utc::now(),
            tool_name,
            error_type,
            error_message,
            file_path,
            context,
            resolved: false,
            resolution: None,
            tags: Vec::new(),
        }
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn resolve(&mut self, resolution: String) {
        self.resolved = true;
        self.resolution = Some(resolution);
    }
}

/// 검증된 에러 해결책
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorSolution {
    pub id: String,
    pub error_pattern: String,
    pub solution: String,
    pub confidence: f64,
    pub apply_count: usize,
    pub success_count: usize,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ErrorSolution {
    pub fn new(error_pattern: String, solution: String, tags: Vec<String>) -> Self {
        let now = Utc::now();
        Self {
            id: format!("sol_{}", uuid::Uuid::new_v4()),
            error_pattern,
            solution,
            confidence: 0.0,
            apply_count: 0,
            success_count: 0,
            tags,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn record_apply(&mut self, success: bool) {
        self.apply_count += 1;
        if success {
            self.success_count += 1;
        }
        self.confidence = if self.apply_count > 0 {
            self.success_count as f64 / self.apply_count as f64
        } else {
            0.0
        };
        self.updated_at = Utc::now();
    }
}
```

Also add `pub mod errordb;` to `GIDO/src/muse/mod.rs` (line 10, after `pub mod errors;`).

Note: For now, create stub files for `store.rs`, `search.rs`, `classifier.rs`, `resolver.rs` so the module compiles:

```rust
// Each stub file:
// store.rs
pub struct ErrorDbStore;
// search.rs
pub struct ErrorDbSearch;
// classifier.rs
pub struct ErrorClassifier;
// resolver.rs
pub struct ErrorResolver;
```

**Step 4: Run test to verify it passes**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::types -- --nocapture`
Expected: PASS (4 tests)

**Step 5: Commit**

```bash
git add GIDO/src/muse/errordb/ GIDO/src/muse/mod.rs
git commit -m "feat(errordb): add ErrorEntry and ErrorSolution types with tests"
```

---

## Task 2: ErrorDb Store (JSONL Storage)

**Files:**
- Modify: `GIDO/src/muse/errordb/store.rs`
- Test: inline tests in `store.rs`

**Step 1: Write the failing test**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::errordb::types::{ErrorEntry, ErrorSolution};
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_track_error() {
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
        let entry = ErrorEntry::new(
            "Bash".to_string(),
            "compile".to_string(),
            "error[E0308]".to_string(),
            Some("src/main.rs".to_string()),
            None,
        );
        store.track(entry).await.unwrap();
        let entries = store.load_errors().await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].error_type, "compile");
    }

    #[tokio::test]
    async fn test_resolve_error() {
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
        let entry = ErrorEntry::new(
            "Bash".to_string(),
            "compile".to_string(),
            "error[E0308]".to_string(),
            None,
            None,
        );
        let id = entry.id.clone();
        store.track(entry).await.unwrap();
        store.resolve_error(&id, "used as keyword".to_string()).await.unwrap();
        let entries = store.load_errors().await.unwrap();
        assert!(entries[0].resolved);
    }

    #[tokio::test]
    async fn test_save_and_load_solutions() {
        let tmp = TempDir::new().unwrap();
        let store = ErrorDbStore::new(tmp.path().to_path_buf());
        let solution = ErrorSolution::new(
            "E0308".to_string(),
            "use as keyword".to_string(),
            vec!["rust".to_string()],
        );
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
                "Bash".to_string(),
                "compile".to_string(),
                format!("error {}", i),
                Some("src/main.rs".to_string()),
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
        store.track(ErrorEntry::new("Bash".into(), "compile".into(), "e1".into(), None, None)).await.unwrap();
        store.track(ErrorEntry::new("Bash".into(), "test".into(), "e2".into(), None, None)).await.unwrap();
        store.track(ErrorEntry::new("Edit".into(), "compile".into(), "e3".into(), None, None)).await.unwrap();
        let stats = store.stats().await.unwrap();
        assert_eq!(stats.total_errors, 3);
        assert_eq!(stats.by_type.len(), 2); // compile, test
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::store -- --nocapture`
Expected: FAIL

**Step 3: Write minimal implementation**

Replace `GIDO/src/muse/errordb/store.rs`:

```rust
//! Error KB JSONL Store

use crate::muse::errordb::types::{ErrorEntry, ErrorSolution};
use crate::muse::storage::JsonlStorage;
use std::collections::HashMap;
use std::path::PathBuf;

/// 에러 통계
#[derive(Debug, Clone)]
pub struct ErrorStats {
    pub total_errors: usize,
    pub total_solutions: usize,
    pub resolved_count: usize,
    pub unresolved_count: usize,
    pub by_type: HashMap<String, usize>,
    pub by_tool: HashMap<String, usize>,
}

/// Error DB Store
pub struct ErrorDbStore {
    errors: JsonlStorage,
    solutions: JsonlStorage,
}

impl ErrorDbStore {
    pub fn new(base_dir: PathBuf) -> Self {
        Self {
            errors: JsonlStorage::new(base_dir.join("errordb.jsonl")),
            solutions: JsonlStorage::new(base_dir.join("error_solutions.jsonl")),
        }
    }

    /// 에러 기록
    pub async fn track(&self, entry: ErrorEntry) -> Result<(), String> {
        self.errors.append(&entry).await
    }

    /// 에러 목록 로드
    pub async fn load_errors(&self) -> Result<Vec<ErrorEntry>, String> {
        self.errors.load_all().await
    }

    /// 솔루션 목록 로드
    pub async fn load_solutions(&self) -> Result<Vec<ErrorSolution>, String> {
        self.solutions.load_all().await
    }

    /// 솔루션 저장
    pub async fn save_solution(&self, solution: ErrorSolution) -> Result<(), String> {
        self.solutions.append(&solution).await
    }

    /// 전체 솔루션 덮어쓰기
    pub async fn save_all_solutions(&self, solutions: &[ErrorSolution]) -> Result<(), String> {
        self.solutions.save_all(solutions).await
    }

    /// 에러 해결 처리
    pub async fn resolve_error(&self, error_id: &str, resolution: String) -> Result<(), String> {
        let mut entries: Vec<ErrorEntry> = self.errors.load_all().await?;
        let found = entries.iter_mut().find(|e| e.id == error_id);
        match found {
            Some(entry) => {
                entry.resolve(resolution);
                self.errors.save_all(&entries).await
            }
            None => Err(format!("Error {} not found", error_id)),
        }
    }

    /// 파일별 최근 에러 조회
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

    /// 미해결 에러 조회
    pub async fn unresolved_errors(&self) -> Result<Vec<ErrorEntry>, String> {
        let entries: Vec<ErrorEntry> = self.errors.load_all().await?;
        Ok(entries.into_iter().filter(|e| !e.resolved).collect())
    }

    /// 에러 통계
    pub async fn stats(&self) -> Result<ErrorStats, String> {
        let entries: Vec<ErrorEntry> = self.errors.load_all().await?;
        let solutions: Vec<ErrorSolution> = self.solutions.load_all().await?;

        let mut by_type: HashMap<String, usize> = HashMap::new();
        let mut by_tool: HashMap<String, usize> = HashMap::new();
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
```

**Step 4: Run test to verify it passes**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::store -- --nocapture`
Expected: PASS (5 tests)

**Step 5: Commit**

```bash
git add GIDO/src/muse/errordb/store.rs
git commit -m "feat(errordb): add JSONL-based ErrorDbStore with track/resolve/stats"
```

---

## Task 3: Error Classifier

**Files:**
- Modify: `GIDO/src/muse/errordb/classifier.rs`
- Test: inline tests

**Step 1: Write the failing test**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_rust_compile_error() {
        let result = ErrorClassifier::classify("error[E0308]: mismatched types");
        assert_eq!(result.error_type, "compile");
        assert!(result.tags.contains(&"rust".to_string()));
        assert!(result.tags.contains(&"E0308".to_string()));
    }

    #[test]
    fn test_classify_rust_panic() {
        let result = ErrorClassifier::classify("thread 'main' panicked at 'index out of bounds'");
        assert_eq!(result.error_type, "runtime");
        assert!(result.tags.contains(&"rust".to_string()));
        assert!(result.tags.contains(&"panic".to_string()));
    }

    #[test]
    fn test_classify_test_failure() {
        let result = ErrorClassifier::classify("test result: FAILED. 1 passed; 2 failed;");
        assert_eq!(result.error_type, "test");
    }

    #[test]
    fn test_classify_npm_error() {
        let result = ErrorClassifier::classify("npm ERR! code ERESOLVE");
        assert_eq!(result.error_type, "dependency");
        assert!(result.tags.contains(&"npm".to_string()));
    }

    #[test]
    fn test_classify_typescript_error() {
        let result = ErrorClassifier::classify("TS2322: Type 'string' is not assignable to type 'number'");
        assert_eq!(result.error_type, "compile");
        assert!(result.tags.contains(&"typescript".to_string()));
        assert!(result.tags.contains(&"TS2322".to_string()));
    }

    #[test]
    fn test_classify_lint_warning() {
        let result = ErrorClassifier::classify("warning: unused variable: `x`");
        assert_eq!(result.error_type, "lint");
    }

    #[test]
    fn test_classify_unknown() {
        let result = ErrorClassifier::classify("some random message");
        assert_eq!(result.error_type, "unknown");
    }

    #[test]
    fn test_extract_error_codes() {
        let tags = ErrorClassifier::extract_error_codes("error[E0308]: mismatched types\nerror[E0277]: the trait bound");
        assert!(tags.contains(&"E0308".to_string()));
        assert!(tags.contains(&"E0277".to_string()));
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::classifier -- --nocapture`
Expected: FAIL

**Step 3: Write minimal implementation**

Replace `GIDO/src/muse/errordb/classifier.rs`:

```rust
//! Error Type Classifier
//!
//! 에러 메시지를 분석하여 타입과 태그를 자동 분류

use regex::Regex;

/// 분류 결과
#[derive(Debug, Clone)]
pub struct ClassifyResult {
    pub error_type: String,
    pub tags: Vec<String>,
}

/// 에러 분류기
pub struct ErrorClassifier;

impl ErrorClassifier {
    /// 에러 메시지를 분석하여 타입과 태그를 반환
    pub fn classify(message: &str) -> ClassifyResult {
        let error_type = Self::detect_type(message);
        let mut tags = Self::extract_error_codes(message);
        tags.extend(Self::detect_ecosystem(message));
        tags.dedup();

        ClassifyResult { error_type, tags }
    }

    /// 에러 타입 감지
    fn detect_type(message: &str) -> String {
        let m = message.to_lowercase();

        // Compile errors
        if m.contains("error[e") // Rust
            || m.contains("ts2") && m.contains("type") // TypeScript
            || m.contains("syntaxerror")
            || m.contains("compileerror")
            || (m.contains("error:") && (m.contains("expected") || m.contains("cannot find")))
        {
            return "compile".to_string();
        }

        // Runtime errors
        if m.contains("panicked at")
            || m.contains("runtime error")
            || m.contains("segfault")
            || m.contains("traceback")
            || m.contains("unhandled exception")
        {
            return "runtime".to_string();
        }

        // Test failures
        if m.contains("test result: failed")
            || m.contains("tests failed")
            || m.contains("assertion failed")
            || m.contains("expect(")
            || m.contains("assert_eq!")
        {
            return "test".to_string();
        }

        // Lint warnings
        if m.contains("warning:") && !m.contains("error")
            || m.contains("clippy::")
            || m.contains("eslint")
        {
            return "lint".to_string();
        }

        // Dependency errors
        if m.contains("npm err!")
            || m.contains("cargo fetch")
            || m.contains("eresolve")
            || m.contains("version solving failed")
        {
            return "dependency".to_string();
        }

        "unknown".to_string()
    }

    /// 에러 코드 추출 (E0308, TS2322 등)
    pub fn extract_error_codes(message: &str) -> Vec<String> {
        let re = Regex::new(r"\b(E\d{4}|TS\d{4,5}|C\d{4}|CS\d{4})\b").unwrap();
        re.find_iter(message)
            .map(|m| m.as_str().to_string())
            .collect()
    }

    /// 에코시스템/언어 감지
    fn detect_ecosystem(message: &str) -> Vec<String> {
        let m = message.to_lowercase();
        let mut tags = Vec::new();

        if m.contains("error[e") || m.contains("cargo") || m.contains("rustc") || m.contains("clippy") {
            tags.push("rust".to_string());
        }
        if m.contains("panicked at") || m.contains("thread '") {
            tags.push("rust".to_string());
            tags.push("panic".to_string());
        }
        if m.contains("ts2") || m.contains("typescript") || m.contains(".ts:") {
            tags.push("typescript".to_string());
        }
        if m.contains("npm err!") || m.contains("node_modules") {
            tags.push("npm".to_string());
        }
        if m.contains("python") || m.contains("traceback") || m.contains(".py:") {
            tags.push("python".to_string());
        }

        tags.dedup();
        tags
    }
}
```

**Step 4: Run test to verify it passes**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::classifier -- --nocapture`
Expected: PASS (8 tests)

**Step 5: Commit**

```bash
git add GIDO/src/muse/errordb/classifier.rs
git commit -m "feat(errordb): add ErrorClassifier with auto-detection for 6 error types"
```

---

## Task 4: BM25 Search Engine

**Files:**
- Modify: `GIDO/src/muse/errordb/search.rs`
- Test: inline tests

**Step 1: Write the failing test**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::errordb::types::ErrorSolution;

    fn make_solutions() -> Vec<ErrorSolution> {
        vec![
            {
                let mut s = ErrorSolution::new(
                    "E0308 mismatched types".to_string(),
                    "Use `as` keyword for type casting".to_string(),
                    vec!["rust".to_string(), "E0308".to_string()],
                );
                s.apply_count = 12;
                s.success_count = 11;
                s.confidence = 11.0 / 12.0;
                s
            },
            {
                let mut s = ErrorSolution::new(
                    "E0308 Option vs direct type".to_string(),
                    "Use unwrap_or() or pattern matching".to_string(),
                    vec!["rust".to_string(), "E0308".to_string()],
                );
                s.apply_count = 8;
                s.success_count = 7;
                s.confidence = 7.0 / 8.0;
                s
            },
            {
                let mut s = ErrorSolution::new(
                    "npm ERESOLVE dependency conflict".to_string(),
                    "Run npm install --legacy-peer-deps".to_string(),
                    vec!["npm".to_string()],
                );
                s.apply_count = 5;
                s.success_count = 4;
                s.confidence = 0.8;
                s
            },
        ]
    }

    #[test]
    fn test_search_by_keyword() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("E0308 mismatched types", &solutions, 5);
        assert!(!results.is_empty());
        assert!(results[0].score > results.last().unwrap().score);
    }

    #[test]
    fn test_search_no_results() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("totally unrelated query xyz123", &solutions, 5);
        assert!(results.is_empty() || results[0].score < 0.01);
    }

    #[test]
    fn test_search_respects_limit() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("E0308", &solutions, 1);
        assert!(results.len() <= 1);
    }

    #[test]
    fn test_format_suggestions_output() {
        let search = ErrorDbSearch::new();
        let solutions = make_solutions();
        let results = search.search("E0308", &solutions, 3);
        let output = ErrorDbSearch::format_suggestions(&results);
        assert!(output.contains("[GIDO ErrorDB]"));
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::search -- --nocapture`
Expected: FAIL

**Step 3: Write minimal implementation**

Replace `GIDO/src/muse/errordb/search.rs`:

```rust
//! Error KB BM25 Search Engine
//!
//! 에러 메시지로 유사 해결책을 BM25 키워드 검색

use crate::muse::errordb::types::ErrorSolution;
use std::collections::HashMap;

/// 검색 결과
#[derive(Debug, Clone)]
pub struct SuggestResult {
    pub solution: ErrorSolution,
    pub score: f64,
}

/// BM25 기반 에러 검색
pub struct ErrorDbSearch {
    k1: f64,
    b: f64,
}

impl ErrorDbSearch {
    pub fn new() -> Self {
        Self { k1: 1.2, b: 0.75 }
    }

    /// BM25 검색
    pub fn search(
        &self,
        query: &str,
        solutions: &[ErrorSolution],
        limit: usize,
    ) -> Vec<SuggestResult> {
        if solutions.is_empty() {
            return Vec::new();
        }

        let query_terms = Self::tokenize(query);
        if query_terms.is_empty() {
            return Vec::new();
        }

        // IDF 계산
        let n = solutions.len() as f64;
        let avg_dl = solutions
            .iter()
            .map(|s| Self::doc_len(s) as f64)
            .sum::<f64>()
            / n;

        let mut idf: HashMap<String, f64> = HashMap::new();
        for term in &query_terms {
            let df = solutions
                .iter()
                .filter(|s| Self::doc_contains(s, term))
                .count() as f64;
            let idf_val = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
            idf.insert(term.clone(), idf_val.max(0.0));
        }

        // 스코어링
        let mut results: Vec<SuggestResult> = solutions
            .iter()
            .map(|sol| {
                let dl = Self::doc_len(sol) as f64;
                let mut bm25_score = 0.0;

                for term in &query_terms {
                    let tf = Self::term_freq(sol, term) as f64;
                    let idf_val = idf.get(term).copied().unwrap_or(0.0);
                    let tf_norm =
                        (tf * (self.k1 + 1.0)) / (tf + self.k1 * (1.0 - self.b + self.b * dl / avg_dl));
                    bm25_score += idf_val * tf_norm;
                }

                // confidence 가중
                let final_score = bm25_score * (0.5 + 0.5 * sol.confidence);

                SuggestResult {
                    solution: sol.clone(),
                    score: final_score,
                }
            })
            .filter(|r| r.score > 0.01)
            .collect();

        results.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        results.truncate(limit);
        results
    }

    /// 제안 포맷 (Claude Code Hook stdout용)
    pub fn format_suggestions(results: &[SuggestResult]) -> String {
        if results.is_empty() {
            return String::new();
        }

        let max_score = results.first().map(|r| r.score).unwrap_or(1.0);
        let mut output = format!(
            "[GIDO ErrorDB] 유사 에러 {}건 발견:\n",
            results.len()
        );

        for (i, result) in results.iter().enumerate() {
            let match_pct = if max_score > 0.0 {
                (result.score / max_score * 100.0).min(99.0) as u32
            } else {
                0
            };
            let apply_info = if result.solution.apply_count > 0 {
                format!(" ({}회 해결)", result.solution.success_count)
            } else {
                String::new()
            };
            output.push_str(&format!(
                "{}. [{}%] {} → {}{}\n",
                i + 1,
                match_pct,
                result.solution.error_pattern,
                result.solution.solution,
                apply_info,
            ));
        }

        output
    }

    fn tokenize(text: &str) -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|s| !s.is_empty() && s.len() > 1)
            .map(|s| s.to_string())
            .collect()
    }

    fn doc_text(sol: &ErrorSolution) -> String {
        format!(
            "{} {} {}",
            sol.error_pattern,
            sol.solution,
            sol.tags.join(" ")
        )
        .to_lowercase()
    }

    fn doc_len(sol: &ErrorSolution) -> usize {
        Self::tokenize(&Self::doc_text(sol)).len()
    }

    fn doc_contains(sol: &ErrorSolution, term: &str) -> bool {
        Self::doc_text(sol).contains(term)
    }

    fn term_freq(sol: &ErrorSolution, term: &str) -> usize {
        Self::tokenize(&Self::doc_text(sol))
            .iter()
            .filter(|t| *t == term)
            .count()
    }
}

impl Default for ErrorDbSearch {
    fn default() -> Self {
        Self::new()
    }
}
```

**Step 4: Run test to verify it passes**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::search -- --nocapture`
Expected: PASS (4 tests)

**Step 5: Commit**

```bash
git add GIDO/src/muse/errordb/search.rs
git commit -m "feat(errordb): add BM25 search engine with confidence weighting"
```

---

## Task 5: Auto-Resolution Detector

**Files:**
- Modify: `GIDO/src/muse/errordb/resolver.rs`
- Test: inline tests

**Step 1: Write the failing test**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::muse::errordb::types::ErrorEntry;
    use chrono::{Duration, Utc};

    #[test]
    fn test_detect_resolved_within_window() {
        let mut entry = ErrorEntry::new(
            "Bash".into(), "compile".into(), "E0308".into(),
            Some("src/main.rs".into()), None,
        );
        // Simulate: error was 3 minutes ago
        entry.timestamp = Utc::now() - Duration::minutes(3);

        let resolver = ErrorResolver::new(Duration::minutes(5));
        let is_stale = resolver.is_within_resolution_window(&entry);
        assert!(is_stale);
    }

    #[test]
    fn test_detect_expired_window() {
        let mut entry = ErrorEntry::new(
            "Bash".into(), "compile".into(), "E0308".into(),
            Some("src/main.rs".into()), None,
        );
        entry.timestamp = Utc::now() - Duration::minutes(10);

        let resolver = ErrorResolver::new(Duration::minutes(5));
        assert!(!resolver.is_within_resolution_window(&entry));
    }

    #[test]
    fn test_find_resolvable_errors() {
        let resolver = ErrorResolver::new(Duration::minutes(5));

        let mut old_error = ErrorEntry::new("Bash".into(), "compile".into(), "old".into(), Some("a.rs".into()), None);
        old_error.timestamp = Utc::now() - Duration::minutes(10);

        let recent_error = ErrorEntry::new("Bash".into(), "compile".into(), "recent".into(), Some("b.rs".into()), None);

        let resolved_error = {
            let mut e = ErrorEntry::new("Bash".into(), "compile".into(), "done".into(), Some("c.rs".into()), None);
            e.resolved = true;
            e
        };

        let errors = vec![old_error, recent_error, resolved_error];
        let resolvable = resolver.find_resolvable(&errors, "b.rs");
        assert_eq!(resolvable.len(), 1);
        assert_eq!(resolvable[0].error_message, "recent");
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::resolver -- --nocapture`
Expected: FAIL

**Step 3: Write minimal implementation**

Replace `GIDO/src/muse/errordb/resolver.rs`:

```rust
//! Auto-Resolution Detector
//!
//! 에러 발생 후 동일 파일에서 에러가 사라지면 자동 해결로 기록

use crate::muse::errordb::types::ErrorEntry;
use chrono::{Duration, Utc};

/// 자동 해결 감지
pub struct ErrorResolver {
    resolution_window: Duration,
}

impl ErrorResolver {
    pub fn new(resolution_window: Duration) -> Self {
        Self { resolution_window }
    }

    /// 기본 5분 윈도우
    pub fn default_window() -> Self {
        Self::new(Duration::minutes(5))
    }

    /// 에러가 해결 윈도우 내인지 확인
    pub fn is_within_resolution_window(&self, entry: &ErrorEntry) -> bool {
        let elapsed = Utc::now() - entry.timestamp;
        elapsed < self.resolution_window
    }

    /// 특정 파일의 미해결 + 윈도우 내 에러 조회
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

    /// 에러 해결 여부 판정 (동일 파일에서 성공적 도구 실행 시)
    pub fn should_auto_resolve(
        &self,
        errors: &[ErrorEntry],
        file_path: &str,
    ) -> Vec<String> {
        self.find_resolvable(errors, file_path)
            .into_iter()
            .map(|e| e.id.clone())
            .collect()
    }
}

impl Default for ErrorResolver {
    fn default() -> Self {
        Self::default_window()
    }
}
```

**Step 4: Run test to verify it passes**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb::resolver -- --nocapture`
Expected: PASS (3 tests)

**Step 5: Commit**

```bash
git add GIDO/src/muse/errordb/resolver.rs
git commit -m "feat(errordb): add auto-resolution detector with 5-min window"
```

---

## Task 6: CLI Command Handler (ErrorDb Subcommand)

**Files:**
- Create: `GIDO/src/commands/muse/errordb.rs`
- Modify: `GIDO/src/commands/muse/mod.rs`
- Test: integration test via CLI

**Step 1: Write the failing test**

In `GIDO/src/commands/muse/errordb.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_run_track() {
        // Override GIDO_HOME for test isolation
        let tmp = TempDir::new().unwrap();
        std::env::set_var("GIDO_HOME", tmp.path());
        std::fs::create_dir_all(tmp.path().join("muse")).unwrap();

        let result = run_track(
            "Bash".to_string(),
            Some("auto".to_string()),
            "error[E0308]: mismatched types".to_string(),
            Some("src/main.rs".to_string()),
            None,
        ).await;

        assert!(result.is_ok());
        std::env::remove_var("GIDO_HOME");
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib commands::muse::errordb -- --nocapture`
Expected: FAIL

**Step 3: Write minimal implementation**

Create `GIDO/src/commands/muse/errordb.rs`:

```rust
//! ErrorDb CLI Command Handler

use crate::gido_paths;
use crate::muse::errordb::classifier::ErrorClassifier;
use crate::muse::errordb::resolver::ErrorResolver;
use crate::muse::errordb::search::ErrorDbSearch;
use crate::muse::errordb::store::ErrorDbStore;
use crate::muse::errordb::types::{ErrorEntry, ErrorSolution};

fn get_store() -> ErrorDbStore {
    ErrorDbStore::new(gido_paths::muse_dir())
}

/// 에러 기록 (PostToolUse Hook에서 호출)
pub async fn run_track(
    tool: String,
    error_type: Option<String>,
    message: String,
    file: Option<String>,
    context: Option<String>,
) -> Result<(), String> {
    let store = get_store();

    // 에러 타입 자동 분류
    let classified = ErrorClassifier::classify(&message);
    let actual_type = error_type
        .filter(|t| t != "auto")
        .unwrap_or(classified.error_type);

    let entry = ErrorEntry::new(tool, actual_type, message, file.clone(), context)
        .with_tags(classified.tags);

    store.track(entry).await?;

    // 자동 해결 감지: 이전 에러가 같은 파일에서 해결되었는지 확인
    if let Some(ref fp) = file {
        let resolver = ErrorResolver::default();
        let errors = store.load_errors().await?;
        let to_resolve = resolver.should_auto_resolve(&errors, fp);
        // 직전 에러가 같은 파일인데 새 에러가 없으면 해결 처리
        // (이 경우는 새 에러이므로 해결하지 않음 — 성공 시에만 해결)
        let _ = to_resolve; // 향후 PostToolUse 성공 시 활용
    }

    Ok(())
}

/// 유사 에러 해결책 제안 (PreToolUse Hook에서 호출 → stdout)
pub async fn run_suggest(
    query: Option<String>,
    file: Option<String>,
    limit: usize,
) -> Result<(), String> {
    let store = get_store();
    let solutions = store.load_solutions().await?;

    if solutions.is_empty() {
        return Ok(()); // 제안 없으면 빈 출력
    }

    let search_query = if let Some(q) = query {
        q
    } else if let Some(ref fp) = file {
        // 파일의 최근 에러 메시지를 쿼리로 사용
        let recent = store.recent_errors_by_file(fp, 1).await?;
        match recent.first() {
            Some(e) => e.error_message.clone(),
            None => return Ok(()),
        }
    } else {
        return Ok(());
    };

    let search = ErrorDbSearch::new();
    let results = search.search(&search_query, &solutions, limit);

    if !results.is_empty() {
        print!("{}", ErrorDbSearch::format_suggestions(&results));
    }

    Ok(())
}

/// 에러 해결 기록
pub async fn run_resolve(
    error_id: String,
    resolution: String,
) -> Result<(), String> {
    let store = get_store();
    store.resolve_error(&error_id, resolution).await?;
    println!("Resolved: {}", error_id);
    Ok(())
}

/// 에러 패턴 분석 → ErrorSolution 생성
pub async fn run_analyze(auto: bool) -> Result<(), String> {
    let store = get_store();
    let errors = store.load_errors().await?;
    let mut solutions = store.load_solutions().await?;

    if errors.is_empty() {
        if !auto {
            println!("No errors to analyze.");
        }
        return Ok(());
    }

    // 해결된 에러에서 패턴 추출
    let resolved: Vec<&ErrorEntry> = errors.iter().filter(|e| e.resolved).collect();

    // 에러 타입 + 태그로 그룹화
    let mut groups: std::collections::HashMap<String, Vec<&ErrorEntry>> =
        std::collections::HashMap::new();
    for entry in &resolved {
        let key = format!("{}:{}", entry.error_type, entry.tags.join(","));
        groups.entry(key).or_default().push(entry);
    }

    let mut new_solutions = 0;
    for (_key, group) in &groups {
        if group.len() < 3 {
            continue; // 3회 이상 해결된 패턴만 승격
        }

        // 대표 에러 메시지와 해결책 추출
        let pattern = &group[0].error_message;
        let resolution = group
            .iter()
            .filter_map(|e| e.resolution.as_ref())
            .next()
            .cloned()
            .unwrap_or_default();

        if resolution.is_empty() {
            continue;
        }

        // 기존 솔루션에 이미 있는지 확인
        let exists = solutions.iter().any(|s| {
            s.error_pattern == *pattern || s.solution == resolution
        });

        if !exists {
            let mut solution = ErrorSolution::new(
                pattern.clone(),
                resolution,
                group[0].tags.clone(),
            );
            for _ in 0..group.len() {
                solution.record_apply(true);
            }
            solutions.push(solution);
            new_solutions += 1;
        }
    }

    if new_solutions > 0 {
        store.save_all_solutions(&solutions).await?;
    }

    if !auto {
        let stats = store.stats().await?;
        println!("Error DB Analysis Complete:");
        println!("  Total errors: {}", stats.total_errors);
        println!("  Resolved: {}", stats.resolved_count);
        // [H1 FIX] stats() reads from disk AFTER save_all_solutions(), so total_solutions
        // already includes new_solutions. Do NOT add them again.
        println!("  Solutions: {} ({} new)", stats.total_solutions, new_solutions);
        println!("  By type:");
        for (t, c) in &stats.by_type {
            println!("    {}: {}", t, c);
        }
    }

    Ok(())
}

/// 에러 통계
pub async fn run_stats() -> Result<(), String> {
    let store = get_store();
    let stats = store.stats().await?;

    println!("Error Knowledge Base Stats:");
    println!("  Total errors tracked: {}", stats.total_errors);
    println!("  Resolved: {} | Unresolved: {}", stats.resolved_count, stats.unresolved_count);
    println!("  Solutions in KB: {}", stats.total_solutions);
    println!();
    println!("  By error type:");
    for (t, c) in &stats.by_type {
        println!("    {}: {}", t, c);
    }
    println!();
    println!("  By tool:");
    for (t, c) in &stats.by_tool {
        println!("    {}: {}", t, c);
    }

    Ok(())
}

/// KB 검색 (대화형)
pub async fn run_search(query: String) -> Result<(), String> {
    let store = get_store();
    let solutions = store.load_solutions().await?;

    if solutions.is_empty() {
        println!("Error KB is empty. Track some errors first.");
        return Ok(());
    }

    let search = ErrorDbSearch::new();
    let results = search.search(&query, &solutions, 10);

    if results.is_empty() {
        println!("No matching solutions found for: {}", query);
    } else {
        print!("{}", ErrorDbSearch::format_suggestions(&results));
    }

    Ok(())
}
```

Now modify `GIDO/src/commands/muse/mod.rs` to add the ErrorDb subcommand. Add `mod errordb;` at line 5, and add the `ErrorDb` variant to `MuseCommand`:

```rust
// Add to MuseCommand enum (after Analyze):
    /// Error Knowledge Base
    #[command(subcommand)]
    ErrorDb(ErrorDbCommand),
```

Add the ErrorDbCommand enum:

```rust
/// Error KB commands
#[derive(Debug, clap::Subcommand)]
pub enum ErrorDbCommand {
    /// Track an error (called by hooks)
    Track {
        /// Tool name
        #[arg(long)]
        tool: String,
        /// Error type (auto, compile, runtime, test, lint, dependency)
        #[arg(long, default_value = "auto")]
        r#type: Option<String>,
        /// Error message
        #[arg(long)]
        message: String,
        /// Related file path
        #[arg(long)]
        file: Option<String>,
        /// Context (surrounding code)
        #[arg(long)]
        context: Option<String>,
    },
    /// Suggest solutions (stdout for hooks)
    Suggest {
        /// Search query
        #[arg(long)]
        query: Option<String>,
        /// File path for context
        #[arg(long)]
        file: Option<String>,
        /// Max results
        #[arg(long, default_value = "3")]
        limit: usize,
    },
    /// Record error resolution
    Resolve {
        /// Error ID
        id: String,
        /// Resolution description
        #[arg(long)]
        resolution: String,
    },
    /// Analyze error patterns
    Analyze {
        /// Auto mode (no output)
        #[arg(long)]
        auto: bool,
    },
    /// Show error statistics
    Stats,
    /// Search error KB
    Search {
        /// Search query
        query: String,
    },
}
```

Add match arm to `MuseCommand::run()`:

> **[C1 FIX]** `MuseCommand::run(self)` uses `match &self`, so `cmd` is `&ErrorDbCommand`.
> `ErrorDbCommand::run()` MUST take `&self`, NOT `self`.

```rust
// In MuseCommand::run() match block:
MuseCommand::ErrorDb(cmd) => cmd.run().await,
```

Add `impl ErrorDbCommand` with `run(&self)` — note `&self` not `self`:

```rust
impl ErrorDbCommand {
    pub async fn run(&self) -> Result<(), String> {
        match self {
            ErrorDbCommand::Track { tool, r#type, message, file, context } => {
                errordb::run_track(
                    tool.clone(),
                    r#type.clone(),
                    message.clone(),
                    file.clone(),
                    context.clone(),
                ).await
            }
            ErrorDbCommand::Suggest { query, file, limit } => {
                errordb::run_suggest(query.clone(), file.clone(), *limit).await
            }
            ErrorDbCommand::Resolve { id, resolution } => {
                errordb::run_resolve(id.clone(), resolution.clone()).await
            }
            ErrorDbCommand::Analyze { auto } => {
                errordb::run_analyze(*auto).await
            }
            ErrorDbCommand::Stats => errordb::run_stats().await,
            ErrorDbCommand::Search { query } => {
                errordb::run_search(query.clone()).await
            }
        }
    }
}
```

This matches the existing `MuseCommand::run(self)` pattern where `match &self` borrows, and all fields are dereferenced with `*` (for Copy types) or `.clone()` (for owned types).

**Step 4: Run test to verify it passes**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib commands::muse::errordb -- --nocapture`
Expected: PASS

Also verify build: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo build`
Expected: SUCCESS

**Step 5: Commit**

```bash
git add GIDO/src/commands/muse/errordb.rs GIDO/src/commands/muse/mod.rs
git commit -m "feat(errordb): add CLI subcommands (track, suggest, resolve, analyze, stats, search)"
```

---

## Task 7: Update MUSE Module Re-exports + Hook Integration

> **[M1 FIX]** `pub mod errordb;` was already added in Task 1. Do NOT add it again here.
> This task only adds re-exports and the hook integration handlers.

**Files:**
- Modify: `GIDO/src/muse/mod.rs` (re-exports only, `pub mod errordb;` already added in Task 1)
- Modify: `GIDO/src/commands/hooks.rs` (add `post-tool` handler, enhance `pre-tool` and `stop`)

**Step 1: Add re-exports to `GIDO/src/muse/mod.rs`**

Add at bottom of file (after existing re-exports):

```rust
pub use errordb::{ErrorEntry, ErrorSolution, ErrorDbStore, ErrorDbSearch, ErrorClassifier, ErrorResolver};
```

**Step 2: Hook Integration — Add `post-tool` event handler**

> **[C2 FIX]** Claude Code hooks use JSON stdin/stdout protocol via `gido hooks trigger <event>`.
> The original plan used `$EXIT_CODE`, `$STDERR`, `$TOOL_NAME` env vars — these DO NOT EXIST.
> Instead, integrate directly into the existing trigger handler system.

**2a.** Add `tool_output` field to `TriggerInput` in `GIDO/src/commands/hooks.rs`:

```rust
#[derive(Deserialize, Debug, Default)]
struct TriggerInput {
    pub tool_name: Option<String>,
    pub tool_input: Option<TriggerToolInput>,
    pub tool_output: Option<String>,   // ← NEW: tool output (for post-tool)
    pub session_id: Option<String>,
}
```

**2b.** Add `"post-tool"` to the trigger match in `handle_hooks()`:

```rust
HooksAction::Trigger { event } => {
    let input = trigger_read_stdin();
    let output = match event.as_str() {
        "session-start" => handle_session_start(),
        "post-write" => handle_post_write(&input),
        "pre-tool" => handle_pre_tool(&input),
        "post-tool" => handle_post_tool(&input),  // ← NEW
        "stop" => handle_stop(),
        _ => { /* existing error */ }
    };
    // ... existing JSON output code
}
```

**2c.** Add `handle_post_tool()` — error collection:

```rust
/// post-tool 훅 처리 — 에러 수집 + 자동 해결
fn handle_post_tool(input: &TriggerInput) -> TriggerOutput {
    let tool_name = input.tool_name.as_deref().unwrap_or("").to_string();
    let tool_output = input.tool_output.as_deref().unwrap_or("");

    // Only process Bash tool output for errors
    if tool_name != "Bash" || tool_output.is_empty() {
        // Check for auto-resolution: successful tool use on a file
        if let Some(file_path) = input.tool_input.as_ref()
            .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
        {
            auto_resolve_if_success(&file_path);
        }
        return TriggerOutput::empty();
    }

    // Check if output contains error patterns
    let classified = crate::muse::errordb::ErrorClassifier::classify(tool_output);
    if classified.error_type == "unknown" {
        // No error detected — check for auto-resolution
        if let Some(file_path) = input.tool_input.as_ref()
            .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
        {
            auto_resolve_if_success(&file_path);
        }
        return TriggerOutput::empty();
    }

    // Error detected → track it
    let file_path = input.tool_input.as_ref()
        .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()));
    let context = input.tool_input.as_ref()
        .and_then(|ti| ti.command.clone());

    let entry = crate::muse::errordb::ErrorEntry::new(
        tool_name,
        classified.error_type,
        tool_output.chars().take(500).collect(),  // truncate long output
        file_path,
        context,
    ).with_tags(classified.tags);

    let store = crate::muse::errordb::ErrorDbStore::new(gido_paths::muse_dir());

    // Non-blocking: track in background, don't fail the hook
    let rt = tokio::runtime::Runtime::new().ok();
    if let Some(rt) = rt {
        let _ = rt.block_on(store.track(entry));
    }

    TriggerOutput::empty()  // Never block on error tracking
}

/// 성공적 도구 실행 시 동일 파일의 미해결 에러 자동 해결
fn auto_resolve_if_success(file_path: &str) {
    let store = crate::muse::errordb::ErrorDbStore::new(gido_paths::muse_dir());
    let resolver = crate::muse::errordb::ErrorResolver::default();

    let rt = tokio::runtime::Runtime::new().ok();
    if let Some(rt) = rt {
        let _ = rt.block_on(async {
            let errors = store.load_errors().await?;
            let to_resolve = resolver.should_auto_resolve(&errors, file_path);
            for id in to_resolve {
                let _ = store.resolve_error(&id, "auto-resolved: successful tool use".to_string()).await;
            }
            Ok::<(), String>(())
        });
    }
}
```

**2d.** Enhance existing `handle_pre_tool()` — add ErrorDB suggestions:

```rust
// At the end of handle_pre_tool(), before the final TriggerOutput::empty():
// Add ErrorDB suggestions for file-related tools
if let Some(file_path) = input.tool_input.as_ref()
    .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
{
    let store = crate::muse::errordb::ErrorDbStore::new(gido_paths::muse_dir());
    let rt = tokio::runtime::Runtime::new().ok();
    if let Some(rt) = rt {
        if let Ok(suggestions) = rt.block_on(async {
            let recent = store.recent_errors_by_file(&file_path, 1).await?;
            if recent.is_empty() { return Ok::<String, String>(String::new()); }
            let solutions = store.load_solutions().await?;
            if solutions.is_empty() { return Ok(String::new()); }
            let search = crate::muse::errordb::ErrorDbSearch::new();
            let results = search.search(&recent[0].error_message, &solutions, 2);
            Ok(crate::muse::errordb::ErrorDbSearch::format_suggestions(&results))
        }) {
            if !suggestions.is_empty() {
                return TriggerOutput::allow(Some(suggestions));
            }
        }
    }
}
```

**2e.** Enhance existing `handle_stop()` — add batch analysis:

```rust
// At the beginning of handle_stop(), before the existing spec summary:
// Run ErrorDB analysis (non-blocking)
let store = crate::muse::errordb::ErrorDbStore::new(gido_paths::muse_dir());
let rt = tokio::runtime::Runtime::new().ok();
if let Some(rt) = rt {
    let _ = rt.block_on(crate::commands::muse::errordb::run_analyze(true));
}
```

**Step 3: Configure Claude Code hooks**

Add to `.claude/settings.json` (or project's Claude Code hook config):

```json
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": { "tool_name": "Bash" },
        "hooks": ["gido hooks trigger post-tool"]
      }
    ],
    "PreToolUse": [
      {
        "matcher": { "tool_name": "Bash|Write|Edit" },
        "hooks": ["gido hooks trigger pre-tool"]
      }
    ],
    "Stop": [
      {
        "matcher": {},
        "hooks": ["gido hooks trigger stop"]
      }
    ]
  }
}
```

> **Note:** Claude Code sends JSON via stdin to hook scripts and reads JSON from stdout.
> No environment variables are used. The `TriggerInput`/`TriggerOutput` protocol handles all data exchange.

**Step 4: Run full build**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo build`
Expected: SUCCESS

**Step 5: Run all tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --lib muse::errordb -- --nocapture`
Expected: ALL PASS (20+ tests across all errordb modules)

**Step 6: Commit**

```bash
git add GIDO/src/muse/mod.rs GIDO/src/commands/hooks.rs
git commit -m "feat(errordb): integrate ErrorDB into hook trigger system (post-tool, pre-tool, stop)"
```

---

## Task 8: Integration Test (End-to-End)

**Files:**
- Create: `GIDO/tests/errordb_integration.rs`

**Step 1: Write integration test**

```rust
//! ErrorDb Integration Tests

use std::process::Command;

#[test]
fn test_errordb_track_and_stats() {
    let tmp = tempfile::TempDir::new().unwrap();
    std::fs::create_dir_all(tmp.path().join("muse")).unwrap();
    // Create minimal .gido structure
    std::fs::create_dir_all(tmp.path().join("specs")).unwrap();
    std::fs::create_dir_all(tmp.path().join("config")).unwrap();

    let output = Command::new("cargo")
        .args(["run", "--", "muse", "errordb", "track",
            "--tool", "Bash",
            "--type", "compile",
            "--message", "error[E0308]: mismatched types",
            "--file", "src/main.rs"])
        .env("GIDO_HOME", tmp.path())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run gido");

    assert!(output.status.success(), "track failed: {}", String::from_utf8_lossy(&output.stderr));

    // Verify stats
    let stats_output = Command::new("cargo")
        .args(["run", "--", "muse", "errordb", "stats"])
        .env("GIDO_HOME", tmp.path())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run gido");

    let stdout = String::from_utf8_lossy(&stats_output.stdout);
    assert!(stdout.contains("Total errors tracked: 1"), "stats output: {}", stdout);
}

#[test]
fn test_errordb_suggest_empty() {
    let tmp = tempfile::TempDir::new().unwrap();
    std::fs::create_dir_all(tmp.path().join("muse")).unwrap();
    std::fs::create_dir_all(tmp.path().join("specs")).unwrap();
    std::fs::create_dir_all(tmp.path().join("config")).unwrap();

    let output = Command::new("cargo")
        .args(["run", "--", "muse", "errordb", "suggest",
            "--query", "E0308"])
        .env("GIDO_HOME", tmp.path())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run gido");

    // Empty KB → no output, success
    assert!(output.status.success());
}

#[test]
fn test_hook_trigger_post_tool_with_error() {
    let tmp = tempfile::TempDir::new().unwrap();
    std::fs::create_dir_all(tmp.path().join("muse")).unwrap();
    std::fs::create_dir_all(tmp.path().join("specs")).unwrap();
    std::fs::create_dir_all(tmp.path().join("config")).unwrap();

    // Simulate Claude Code post-tool hook with JSON stdin
    let trigger_input = r#"{
        "tool_name": "Bash",
        "tool_input": { "command": "cargo build", "file_path": "src/main.rs" },
        "tool_output": "error[E0308]: mismatched types\n  --> src/main.rs:10:5"
    }"#;

    let mut child = Command::new("cargo")
        .args(["run", "--", "hooks", "trigger", "post-tool"])
        .env("GIDO_HOME", tmp.path())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to spawn");

    use std::io::Write;
    child.stdin.take().unwrap().write_all(trigger_input.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success(), "trigger failed: {}", String::from_utf8_lossy(&output.stderr));

    // Verify error was tracked
    let stats_output = Command::new("cargo")
        .args(["run", "--", "muse", "errordb", "stats"])
        .env("GIDO_HOME", tmp.path())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to run stats");

    let stdout = String::from_utf8_lossy(&stats_output.stdout);
    assert!(stdout.contains("Total errors tracked: 1"), "Error should be tracked via hook. Output: {}", stdout);
}
```

**Step 2: Run integration test**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test --test errordb_integration -- --nocapture`
Expected: PASS (3 tests)

**Step 3: Commit**

```bash
git add GIDO/tests/errordb_integration.rs
git commit -m "test(errordb): add end-to-end integration tests for track/stats/suggest/hook-trigger"
```

---

## Task 9: Final Verification

**Step 1: Run all tests**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo test`
Expected: ALL PASS

**Step 2: Run clippy**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo clippy -- -D warnings`
Expected: No warnings

**Step 3: Run fmt check**

Run: `cd /mnt/d/DEV/KLIC-SpecDriven/GIDO && cargo fmt --check`
Expected: No formatting issues (run `cargo fmt` if needed)

**Step 4: Test CLI manually**

```bash
cd /mnt/d/DEV/KLIC-SpecDriven/GIDO
cargo run -- muse errordb track --tool Bash --message "error[E0308]: mismatched types" --file src/main.rs
cargo run -- muse errordb stats
cargo run -- muse errordb search "E0308"
cargo run -- muse errordb suggest --query "mismatched types"
```

**Step 5: Test hook trigger manually**

```bash
# Simulate post-tool hook with error
echo '{"tool_name":"Bash","tool_input":{"command":"cargo build"},"tool_output":"error[E0308]: mismatched types"}' | \
  cargo run -- hooks trigger post-tool

# Simulate pre-tool hook (should return suggestions if KB has entries)
echo '{"tool_name":"Bash","tool_input":{"file_path":"src/main.rs"}}' | \
  cargo run -- hooks trigger pre-tool
```

**Step 6: Final commit**

```bash
cargo fmt
git add -A
git commit -m "chore(errordb): fmt + clippy fixes"
```
