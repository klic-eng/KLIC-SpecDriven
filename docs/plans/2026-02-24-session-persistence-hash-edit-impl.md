# Session Persistence & Hash-Anchored Edit Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement session persistence with frontmatter/index system and hash-anchored edit verification to reduce context consumption and prevent edit conflicts.

**Architecture:** Rust types for plan/session metadata, file-based index for fast lookups, SHA256 checksum verification before edits. Directory structure under `.gido/planning/`.

**Tech Stack:** Rust, serde, sha2, hex, chrono

---

## Phase 1: Infrastructure

### Task 1: Add Dependencies

**Files:**
- Modify: `GIDO/Cargo.toml`

> **Note:** `sha2 = "0.10"`은 이미 OAuth PKCE 섹션에, `tempfile = "3.10"`은 `[dev-dependencies]`에 존재합니다.
> 추가가 필요한 크레이트는 `hex`뿐입니다.

**Step 1: Add hex crate**

```toml
# In [dependencies] section, OAuth 2.0 PKCE 블록 근처에 추가
hex = "0.4"
```

**Step 2: Verify build**

Run: `cd GIDO && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add GIDO/Cargo.toml GIDO/Cargo.lock
git commit -m "chore: add hex dependency for checksum encoding"
```

---

### Task 2: Create Planning Types

**Files:**
- Create: `GIDO/src/planning/mod.rs`
- Create: `GIDO/src/planning/types.rs`
- Modify: `GIDO/src/main.rs`

> **Note:** `reverse/types.rs`에 `RequirementTier { Mvp, Core, Product, Rfp }`가 이미 존재하지만
> `Serialize/Deserialize` derive가 없고, planning 전용 상태 머신과 결합되므로 별도 `Tier` enum을 정의합니다.
> 향후 통합 리팩토링 시 공통 타입으로 추출할 수 있습니다.

**Step 1: Write failing tests**

`GIDO/src/planning/types.rs` (테스트만 먼저 작성 — 구현부는 빈 상태):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_meta_new() {
        let meta = PlanMeta::new("plan-auth-20260224", "user-auth");
        assert_eq!(meta.id, "plan-auth-20260224");
        assert_eq!(meta.spec_ref, "user-auth");
        assert_eq!(meta.status, PlanStatus::Draft);
        assert_eq!(meta.progress, 0.0);
    }

    #[test]
    fn test_plan_status_default() {
        let status = PlanStatus::default();
        assert_eq!(status, PlanStatus::Draft);
    }

    #[test]
    fn test_tier_default() {
        let tier = Tier::default();
        assert_eq!(tier, Tier::Mvp);
    }
}
```

**Step 2: Create minimal mod.rs (types 모듈만 선언)**

`GIDO/src/planning/mod.rs`:
```rust
pub mod types;

pub use types::{PlanMeta, PlanStatus, SessionLock, Tier};
```

> **중요:** 아직 존재하지 않는 모듈(hash_edit, index, session 등)은 선언하지 않습니다.
> 각 Task에서 파일을 생성할 때 mod.rs에 추가합니다.

**Step 3: Register module in main.rs**

Add to `GIDO/src/main.rs` (기존 `mod` 선언들과 동일하게 `pub` 없이, 알파벳 순서에 맞게):
```rust
mod planning;
```

**Step 4: Write minimal implementation to pass tests**

`GIDO/src/planning/types.rs` 전체:
```rust
use serde::{Deserialize, Serialize};

/// 플랜 상태
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlanStatus {
    Draft,
    Review,
    Approved,
    InProgress,
    Completed,
    Blocked,
}

impl Default for PlanStatus {
    fn default() -> Self {
        Self::Draft
    }
}

/// 티어 (reverse/types.rs의 RequirementTier와 동일 값이나 Serialize/Deserialize 포함)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tier {
    Mvp,
    Core,
    Product,
    Rfp,
}

impl Default for Tier {
    fn default() -> Self {
        Self::Mvp
    }
}

/// 세션 락
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLock {
    pub holder: String,
    pub acquired_at: String,
    pub expires_at: String,
}

/// 플랜 메타데이터
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanMeta {
    pub id: String,
    pub title: String,
    pub version: String,
    pub status: PlanStatus,
    pub created: String,
    pub updated: String,
    pub tags: Vec<String>,
    pub spec_ref: String,
    pub tier: Tier,
    pub progress: f32,
    pub active_task: Option<String>,
    pub checksum: String,
    pub session_id: Option<String>,
    pub session_count: u32,
    pub lock: Option<SessionLock>,
}

impl PlanMeta {
    pub fn new(id: &str, spec_ref: &str) -> Self {
        let now = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        Self {
            id: id.to_string(),
            title: id.to_string(),
            version: "1.0.0".to_string(),
            status: PlanStatus::Draft,
            created: now.clone(),
            updated: now,
            tags: Vec::new(),
            spec_ref: spec_ref.to_string(),
            tier: Tier::Mvp,
            progress: 0.0,
            active_task: None,
            checksum: String::new(),
            session_id: None,
            session_count: 0,
            lock: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_meta_new() {
        let meta = PlanMeta::new("plan-auth-20260224", "user-auth");
        assert_eq!(meta.id, "plan-auth-20260224");
        assert_eq!(meta.spec_ref, "user-auth");
        assert_eq!(meta.status, PlanStatus::Draft);
        assert_eq!(meta.progress, 0.0);
    }

    #[test]
    fn test_plan_status_default() {
        let status = PlanStatus::default();
        assert_eq!(status, PlanStatus::Draft);
    }

    #[test]
    fn test_tier_default() {
        let tier = Tier::default();
        assert_eq!(tier, Tier::Mvp);
    }
}
```

**Step 5: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::types --lib`
Expected: 3 tests pass

**Step 6: Verify build**

Run: `cd GIDO && cargo build`
Expected: Build succeeds

**Step 7: Commit**

```bash
git add GIDO/src/planning/mod.rs GIDO/src/planning/types.rs GIDO/src/main.rs
git commit -m "feat(planning): add PlanMeta and related types"
```

---

### Task 3: Create Hash-Anchored Edit Module

**Files:**
- Create: `GIDO/src/planning/hash_edit.rs`
- Modify: `GIDO/src/planning/mod.rs`

**Step 1: Write failing tests**

`GIDO/src/planning/hash_edit.rs` (테스트만 먼저 — 함수 stub은 컴파일 위해 최소한만):
```rust
#![allow(unused_imports)]

use sha2::{Sha256, Digest};
use std::path::Path;
use std::fs;

// --- stub: 컴파일용 빈 구현 (RED 단계에서 panic) ---
pub fn compute_checksum(_content: &str) -> String { todo!() }

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_compute_checksum_returns_8_chars() {
        let checksum = compute_checksum("hello world");
        assert_eq!(checksum.len(), 8);
    }

    #[test]
    fn test_different_content_different_checksum() {
        let checksum1 = compute_checksum("hello");
        let checksum2 = compute_checksum("world");
        assert_ne!(checksum1, checksum2);
    }

    #[test]
    fn test_same_content_same_checksum() {
        let checksum1 = compute_checksum("test content");
        let checksum2 = compute_checksum("test content");
        assert_eq!(checksum1, checksum2);
    }
}
```

**Step 2: Add module to mod.rs**

`GIDO/src/planning/mod.rs`에 추가:
```rust
pub mod hash_edit;
```

> **주의:** glob re-export(`pub use hash_edit::*`)는 사용하지 않습니다.
> 코드베이스 패턴에 따라 필요한 심볼만 개별 export합니다.

**Step 3: Run tests to verify they FAIL**

Run: `cd GIDO && cargo test planning::hash_edit --lib`
Expected: FAIL — `todo!()` panic

**Step 4: Write minimal implementation**

`GIDO/src/planning/hash_edit.rs`의 stub을 실제 구현으로 교체:
```rust
use sha2::{Sha256, Digest};
use std::path::Path;
use std::fs;

/// SHA256 해시 계산 (앞 8자리만 사용)
pub fn compute_checksum(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let result = hasher.finalize();
    hex::encode(&result[..4])
}

/// 파일 읽기 + 체크섬 포함
#[derive(Debug)]
pub struct FileReadResult {
    pub content: String,
    pub checksum: String,
    pub lines: usize,
}

impl FileReadResult {
    pub fn new(content: String) -> Self {
        let checksum = compute_checksum(&content);
        let lines = content.lines().count();
        Self { content, checksum, lines }
    }
}

/// 파일 읽기 (체크섬 포함)
pub fn read_file_with_checksum(path: &Path) -> Result<FileReadResult, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;
    Ok(FileReadResult::new(content))
}

/// 편집 종류
#[derive(Debug, Clone)]
pub enum EditKind {
    /// 문자열 치환
    Replace { old: String, new: String },
    /// 지정 라인 뒤에 삽입
    InsertAfter { line: usize, content: String },
    /// 라인 범위 삭제
    DeleteLines { start: usize, end: usize },
}

/// 개별 편집 항목
#[derive(Debug, Clone)]
pub struct Edit {
    pub kind: EditKind,
    pub description: String,
}

/// 편집 요청
#[derive(Debug)]
pub struct EditRequest {
    pub path: std::path::PathBuf,
    pub old_checksum: String,
    pub edits: Vec<Edit>,
}

/// 편집 결과
#[derive(Debug)]
pub struct EditResult {
    pub success: bool,
    pub new_checksum: String,
    pub lines_changed: usize,
}

/// 편집 에러
#[derive(Debug)]
pub enum EditError {
    StaleFile { expected: String, actual: String },
    ContentNotFound(String),
    IoError(String),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::StaleFile { expected, actual } => {
                write!(f, "파일이 변경되었습니다. 예상: {}, 실제: {}", expected, actual)
            }
            Self::ContentNotFound(s) => write!(f, "내용을 찾을 수 없습니다: {}", s),
            Self::IoError(e) => write!(f, "IO 에러: {}", e),
        }
    }
}

impl std::error::Error for EditError {}

/// 검증된 편집 적용
pub fn apply_edits(request: EditRequest) -> Result<EditResult, EditError> {
    // 1. 현재 파일 읽기 (String 에러 → EditError 변환)
    let current = read_file_with_checksum(&request.path)
        .map_err(EditError::IoError)?;

    // 2. 체크섬 검증
    if current.checksum != request.old_checksum {
        return Err(EditError::StaleFile {
            expected: request.old_checksum,
            actual: current.checksum,
        });
    }

    // 3. 편집이 없으면 불필요한 쓰기 방지
    if request.edits.is_empty() {
        return Ok(EditResult {
            success: true,
            new_checksum: current.checksum,
            lines_changed: 0,
        });
    }

    // 4. 편집 적용
    let mut content = current.content;
    let trailing_newline = content.ends_with('\n');
    let mut lines_changed = 0;

    // NOTE: 순차 편집 시 라인 번호 드리프트 주의
    // InsertAfter/DeleteLines를 여러 번 사용하면, 앞선 편집으로 인해
    // 후속 편집의 라인 번호가 달라질 수 있습니다.
    // 호출자가 역순(큰 라인 번호부터)으로 편집하거나,
    // 각 편집마다 별도 apply_edits 호출을 사용하세요.
    for edit in &request.edits {
        match &edit.kind {
            // NOTE: Replace는 모든 occurrence를 치환합니다.
            // 첫 번째만 원하면 replacen(old, new, 1)로 변경하세요.
            EditKind::Replace { old, new } => {
                if !content.contains(old.as_str()) {
                    return Err(EditError::ContentNotFound(old.clone()));
                }
                let old_line_count = content.lines().count();
                content = content.replace(old.as_str(), new.as_str());
                let new_line_count = content.lines().count();
                lines_changed += 1 + old_line_count.abs_diff(new_line_count);
            }
            EditKind::InsertAfter { line, content: new_content } => {
                let mut lines: Vec<String> = content.lines().map(String::from).collect();
                if *line >= lines.len() {
                    return Err(EditError::ContentNotFound(format!("Line {}", line)));
                }
                // line 뒤에 삽입 = line + 1 위치에 insert
                lines.insert(line + 1, new_content.clone());
                content = lines.join("\n");
                lines_changed += new_content.lines().count().max(1);
            }
            EditKind::DeleteLines { start, end } => {
                if start > end {
                    return Err(EditError::ContentNotFound(format!("Invalid range: start({}) > end({})", start, end)));
                }
                let mut lines: Vec<String> = content.lines().map(String::from).collect();
                if *end >= lines.len() {
                    return Err(EditError::ContentNotFound(format!("Lines {}-{}", start, end)));
                }
                lines.drain(*start..=*end);
                content = lines.join("\n");
                lines_changed += end - start + 1;
            }
        }
    }

    // trailing newline 보존
    if trailing_newline && !content.ends_with('\n') {
        content.push('\n');
    }

    // 5. 파일 저장
    fs::write(&request.path, &content)
        .map_err(|e| EditError::IoError(e.to_string()))?;

    // 6. 새 체크섬 계산
    let new_checksum = compute_checksum(&content);

    Ok(EditResult {
        success: true,
        new_checksum,
        lines_changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_compute_checksum_returns_8_chars() {
        let checksum = compute_checksum("hello world");
        assert_eq!(checksum.len(), 8);
    }

    #[test]
    fn test_different_content_different_checksum() {
        let checksum1 = compute_checksum("hello");
        let checksum2 = compute_checksum("world");
        assert_ne!(checksum1, checksum2);
    }

    #[test]
    fn test_same_content_same_checksum() {
        let checksum1 = compute_checksum("test content");
        let checksum2 = compute_checksum("test content");
        assert_eq!(checksum1, checksum2);
    }

    #[test]
    fn test_file_read_with_checksum() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "test content").unwrap();

        let result = read_file_with_checksum(&file_path).unwrap();
        assert_eq!(result.content, "test content");
        assert_eq!(result.lines, 1);
        assert!(!result.checksum.is_empty());
    }

    #[test]
    fn test_stale_file_detection() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "original").unwrap();

        let old_checksum = compute_checksum("original");

        // 파일 변경 (외부에서 수정된 상황 시뮬레이션)
        fs::write(&file_path, "modified").unwrap();

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::Replace {
                    old: "modified".to_string(),
                    new: "changed".to_string(),
                },
                description: "should fail before reaching this edit".to_string(),
            }],
        };

        let result = apply_edits(request);
        assert!(matches!(result, Err(EditError::StaleFile { .. })));
    }

    #[test]
    fn test_empty_edits_no_write() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "original").unwrap();
        let old_checksum = compute_checksum("original");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum: old_checksum.clone(),
            edits: vec![],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);
        assert_eq!(result.new_checksum, old_checksum);
        assert_eq!(result.lines_changed, 0);
    }

    #[test]
    fn test_replace_edit() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "hello world").unwrap();

        let old_checksum = compute_checksum("hello world");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::Replace {
                    old: "hello".to_string(),
                    new: "hi".to_string(),
                },
                description: "replace hello with hi".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);

        let new_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(new_content, "hi world");
    }

    #[test]
    fn test_insert_after_line() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "line0\nline1\nline2").unwrap();

        let old_checksum = compute_checksum("line0\nline1\nline2");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::InsertAfter {
                    line: 1,
                    content: "inserted".to_string(),
                },
                description: "insert after line 1".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);

        let new_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(new_content, "line0\nline1\ninserted\nline2");
    }

    #[test]
    fn test_insert_after_last_line() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        fs::write(&file_path, "line0\nline1").unwrap();

        let old_checksum = compute_checksum("line0\nline1");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::InsertAfter {
                    line: 1, // last line index
                    content: "appended".to_string(),
                },
                description: "insert after last line".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);

        let new_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(new_content, "line0\nline1\nappended");
    }

    #[test]
    fn test_trailing_newline_preserved() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.md");
        // trailing newline이 있는 파일
        fs::write(&file_path, "hello\nworld\n").unwrap();

        let old_checksum = compute_checksum("hello\nworld\n");

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![Edit {
                kind: EditKind::Replace {
                    old: "hello".to_string(),
                    new: "hi".to_string(),
                },
                description: "replace preserving trailing newline".to_string(),
            }],
        };

        let result = apply_edits(request).unwrap();
        let new_content = fs::read_to_string(&file_path).unwrap();
        assert!(new_content.ends_with('\n'), "trailing newline should be preserved");
    }
}
```

**Step 5: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::hash_edit --lib`
Expected: 10 tests pass

**Step 6: Commit**

```bash
git add GIDO/src/planning/hash_edit.rs GIDO/src/planning/mod.rs
git commit -m "feat(planning): add hash-anchored edit module with checksum verification"
```

---

### Task 4: Create Index Types

**Files:**
- Create: `GIDO/src/planning/index.rs`
- Modify: `GIDO/src/planning/mod.rs`

**Step 1: Write failing tests**

`GIDO/src/planning/index.rs` (테스트만):
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::planning::types::{PlanStatus, Tier};

    #[test]
    fn test_plan_index_new() {
        let index = PlanIndex::new();
        assert_eq!(index.version, "1.0");
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_plan_index_add_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        assert_eq!(index.plans.len(), 1);
        assert_eq!(index.stats().total_plans, 1);
    }

    #[test]
    fn test_plan_index_find_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        let found = index.find_plan("plan-1");
        assert!(found.is_some());
        assert_eq!(found.unwrap().title, "Test Plan");
    }

    #[test]
    fn test_plan_index_remove_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        let removed = index.remove_plan("plan-1");
        assert!(removed.is_some());
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_session_index_default() {
        let session_index = SessionIndex::default();
        assert!(session_index.active.is_empty());
        assert!(session_index.recent.is_empty());
    }

    #[test]
    fn test_stats_auto_calculation() {
        let mut index = PlanIndex::new();
        let draft = PlanIndexEntry {
            id: "p1".to_string(), title: "".to_string(), spec_ref: "".to_string(),
            status: PlanStatus::Draft, tier: Tier::Mvp, progress: 0.0,
            checksum: "".to_string(), session_count: 0, active_task: None,
        };
        let active = PlanIndexEntry {
            id: "p2".to_string(), title: "".to_string(), spec_ref: "".to_string(),
            status: PlanStatus::InProgress, tier: Tier::Mvp, progress: 0.5,
            checksum: "".to_string(), session_count: 1, active_task: None,
        };
        index.add_plan(draft);
        index.add_plan(active);

        let stats = index.stats();
        assert_eq!(stats.total_plans, 2);
        assert_eq!(stats.active_plans, 1);
        assert_eq!(stats.completed_plans, 0);
    }
}
```

**Step 2: Add stubs (RED phase 컴파일용)**

`GIDO/src/planning/index.rs` 테스트 위에 스텁 추가:
```rust
use serde::{Deserialize, Serialize};
use super::types::{PlanMeta, PlanStatus, Tier};

// RED phase stubs — 테스트가 컴파일되지만 실패하도록
pub struct PlanIndexEntry {
    pub id: String, pub title: String, pub spec_ref: String,
    pub status: PlanStatus, pub tier: Tier, pub progress: f32,
    pub checksum: String, pub session_count: u32, pub active_task: Option<String>,
}
pub struct PlanIndex { pub version: String, pub plans: Vec<PlanIndexEntry> }
impl PlanIndex {
    pub fn new() -> Self { todo!() }
    pub fn add_plan(&mut self, _entry: PlanIndexEntry) { todo!() }
    pub fn find_plan(&self, _id: &str) -> Option<&PlanIndexEntry> { todo!() }
    pub fn remove_plan(&mut self, _id: &str) -> Option<PlanIndexEntry> { todo!() }
    pub fn stats(&self) -> PlanStats { todo!() }
}
pub struct PlanStats { pub total_plans: usize, pub active_plans: usize, pub completed_plans: usize }
#[derive(Debug, Clone, PartialEq)]
pub enum SessionStatus { Active, Idle, Ended }
pub struct SessionEntry { pub id: String }
pub struct SessionIndex { pub active: Vec<SessionEntry>, pub recent: Vec<SessionEntry> }
impl Default for SessionIndex { fn default() -> Self { todo!() } }
```

**Step 3: Add module to mod.rs**

`GIDO/src/planning/mod.rs`에 추가:
```rust
pub mod index;
```

**Step 4: Run tests to verify they FAIL**

Run: `cd GIDO && cargo test planning::index --lib`
Expected: FAIL — `todo!()` panic

**Step 5: Write minimal implementation**

`GIDO/src/planning/index.rs` 전체 (스텁을 완전한 구현으로 교체, Step 2의 스텁 코드를 아래로 교체):
```rust
use serde::{Deserialize, Serialize};
use super::types::{PlanMeta, PlanStatus, Tier};

/// 최근 세션 최대 보관 수
const MAX_RECENT_SESSIONS: usize = 10;

/// 플랜 인덱스 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanIndexEntry {
    pub id: String,
    pub title: String,
    pub spec_ref: String,
    pub status: PlanStatus,
    pub tier: Tier,
    pub progress: f32,
    pub checksum: String,
    pub session_count: u32,
    pub active_task: Option<String>,
}

impl PlanIndexEntry {
    pub fn from_meta(meta: &PlanMeta) -> Self {
        Self {
            id: meta.id.clone(),
            title: meta.title.clone(),
            spec_ref: meta.spec_ref.clone(),
            status: meta.status,  // Copy type
            tier: meta.tier,      // Copy type
            progress: meta.progress,
            checksum: meta.checksum.clone(),
            session_count: meta.session_count,
            active_task: meta.active_task.clone(),
        }
    }
}

/// 세션 상태
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionStatus {
    Active,
    Idle,
    Ended,
}

impl Default for SessionStatus {
    fn default() -> Self {
        Self::Active
    }
}

/// 세션 인덱스 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEntry {
    pub id: String,
    pub plan_id: String,
    pub started: String,
    pub status: SessionStatus,
}

/// 세션 인덱스
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionIndex {
    pub active: Vec<SessionEntry>,
    pub recent: Vec<SessionEntry>,
}

/// 플랜 통계 (plans 배열에서 자동 계산 — 직렬화 대상 아님)
#[derive(Debug, Clone, Default)]
pub struct PlanStats {
    pub total_plans: u32,
    pub active_plans: u32,
    pub completed_plans: u32,
}

/// 플랜 인덱스
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanIndex {
    pub version: String,
    pub updated: String,
    pub plans: Vec<PlanIndexEntry>,
    pub sessions: SessionIndex,
}

impl Default for PlanIndex {
    fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            updated: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            plans: Vec::new(),
            sessions: SessionIndex::default(),
        }
    }
}

impl PlanIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// stats를 plans 배열에서 자동 계산 (drift 방지)
    pub fn stats(&self) -> PlanStats {
        PlanStats {
            total_plans: self.plans.len() as u32,
            active_plans: self.plans.iter()
                .filter(|p| matches!(p.status, PlanStatus::InProgress))
                .count() as u32,
            completed_plans: self.plans.iter()
                .filter(|p| matches!(p.status, PlanStatus::Completed))
                .count() as u32,
        }
    }

    pub fn add_plan(&mut self, entry: PlanIndexEntry) {
        self.plans.push(entry);
        self.touch();
    }

    pub fn remove_plan(&mut self, id: &str) -> Option<PlanIndexEntry> {
        if let Some(pos) = self.plans.iter().position(|p| p.id == id) {
            let entry = self.plans.remove(pos);
            self.touch();
            return Some(entry);
        }
        None
    }

    pub fn find_plan(&self, id: &str) -> Option<&PlanIndexEntry> {
        self.plans.iter().find(|p| p.id == id)
    }

    pub fn add_session(&mut self, entry: SessionEntry) {
        self.sessions.active.push(entry);
        self.touch();
    }

    pub fn end_session(&mut self, session_id: &str) {
        if let Some(pos) = self.sessions.active.iter().position(|s| s.id == session_id) {
            let mut session = self.sessions.active.remove(pos);
            session.status = SessionStatus::Ended;
            self.sessions.recent.push(session);
            if self.sessions.recent.len() > MAX_RECENT_SESSIONS {
                self.sessions.recent.remove(0);
            }
            self.touch();
        }
    }

    pub(crate) fn touch(&mut self) {
        self.updated = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_index_new() {
        let index = PlanIndex::new();
        assert_eq!(index.version, "1.0");
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_plan_index_add_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        assert_eq!(index.plans.len(), 1);
        assert_eq!(index.stats().total_plans, 1);
    }

    #[test]
    fn test_plan_index_find_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        let found = index.find_plan("plan-1");
        assert!(found.is_some());
        assert_eq!(found.unwrap().title, "Test Plan");
    }

    #[test]
    fn test_plan_index_remove_plan() {
        let mut index = PlanIndex::new();
        let entry = PlanIndexEntry {
            id: "plan-1".to_string(),
            title: "Test Plan".to_string(),
            spec_ref: "test-spec".to_string(),
            status: PlanStatus::Draft,
            tier: Tier::Mvp,
            progress: 0.0,
            checksum: "abcd1234".to_string(),
            session_count: 0,
            active_task: None,
        };

        index.add_plan(entry);
        let removed = index.remove_plan("plan-1");
        assert!(removed.is_some());
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_session_index_default() {
        let session_index = SessionIndex::default();
        assert!(session_index.active.is_empty());
        assert!(session_index.recent.is_empty());
    }

    #[test]
    fn test_stats_auto_calculation() {
        let mut index = PlanIndex::new();
        let draft = PlanIndexEntry {
            id: "p1".to_string(), title: "".to_string(), spec_ref: "".to_string(),
            status: PlanStatus::Draft, tier: Tier::Mvp, progress: 0.0,
            checksum: "".to_string(), session_count: 0, active_task: None,
        };
        let active = PlanIndexEntry {
            id: "p2".to_string(), title: "".to_string(), spec_ref: "".to_string(),
            status: PlanStatus::InProgress, tier: Tier::Mvp, progress: 0.5,
            checksum: "".to_string(), session_count: 1, active_task: None,
        };
        index.add_plan(draft);
        index.add_plan(active);

        let stats = index.stats();
        assert_eq!(stats.total_plans, 2);
        assert_eq!(stats.active_plans, 1);
        assert_eq!(stats.completed_plans, 0);
    }
}
```

**Step 6: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::index --lib`
Expected: 6 tests pass

**Step 7: Commit**

```bash
git add GIDO/src/planning/index.rs GIDO/src/planning/mod.rs
git commit -m "feat(planning): add PlanIndex and SessionIndex types"
```

---

### Task 5: Create Session Types

**Files:**
- Create: `GIDO/src/planning/session.rs`
- Modify: `GIDO/src/planning/mod.rs`

**Step 1: Write failing tests**

`GIDO/src/planning/session.rs` (테스트만):
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::planning::index::SessionStatus;

    #[test]
    fn test_session_file_new() {
        let session = SessionFile::new("sess-1", "plan-1");
        assert_eq!(session.id, "sess-1");
        assert_eq!(session.plan_id, "plan-1");
        assert_eq!(session.status, SessionStatus::Active);
        assert!(session.work_done.is_empty());
    }

    #[test]
    fn test_session_add_work() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.add_work("G-SFR-001", WorkAction::Completed);
        assert_eq!(session.work_done.len(), 1);
        assert_eq!(session.work_done[0].task_id, "G-SFR-001");
    }

    #[test]
    fn test_session_add_learning() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.add_learning("Rust async 패턴에서 tokio::join! 권장");
        assert_eq!(session.learnings.len(), 1);
    }

    #[test]
    fn test_session_end() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.end();
        assert_eq!(session.status, SessionStatus::Ended);
        assert!(session.ended.is_some());
    }
}
```

**Step 2: Add stubs (RED phase 컴파일용)**

`GIDO/src/planning/session.rs` 테스트 위에 스텁 추가:
```rust
use serde::{Deserialize, Serialize};
use super::index::SessionStatus;

// RED phase stubs — 테스트가 컴파일되지만 실패하도록
pub enum WorkAction { Started, Completed, Blocked, Skipped }
pub struct WorkEntry { pub task_id: String, pub action: WorkAction, pub timestamp: String }
pub struct SessionFile {
    pub id: String, pub plan_id: String, pub started: String,
    pub ended: Option<String>, pub status: SessionStatus,
    pub work_done: Vec<WorkEntry>, pub learnings: Vec<String>,
    pub decisions: Vec<String>, pub issues: Vec<String>,
}
impl SessionFile {
    pub fn new(_id: &str, _plan_id: &str) -> Self { todo!() }
    pub fn add_work(&mut self, _task_id: &str, _action: WorkAction) { todo!() }
    pub fn add_learning(&mut self, _learning: &str) { todo!() }
    pub fn end(&mut self) { todo!() }
}
```

**Step 3: Add module to mod.rs**

`GIDO/src/planning/mod.rs`에 추가:
```rust
pub mod session;
```

**Step 4: Run tests to verify they FAIL**

Run: `cd GIDO && cargo test planning::session --lib`
Expected: FAIL — `todo!()` panic

**Step 5: Write minimal implementation**

`GIDO/src/planning/session.rs` 전체 (스텁을 완전한 구현으로 교체):
```rust
use serde::{Deserialize, Serialize};
use super::index::SessionStatus;

/// 작업 액션
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WorkAction {
    Started,
    Completed,
    Blocked,
    Skipped,
}

/// 작업 기록
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkEntry {
    pub task_id: String,
    pub action: WorkAction,
    pub timestamp: String,
}

/// 세션 파일
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionFile {
    pub id: String,
    pub plan_id: String,
    pub started: String,
    pub ended: Option<String>,
    pub status: SessionStatus,
    pub work_done: Vec<WorkEntry>,
    pub learnings: Vec<String>,
    pub decisions: Vec<String>,
    pub issues: Vec<String>,
}

impl SessionFile {
    pub fn new(id: &str, plan_id: &str) -> Self {
        Self {
            id: id.to_string(),
            plan_id: plan_id.to_string(),
            started: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            ended: None,
            status: SessionStatus::Active,
            work_done: Vec::new(),
            learnings: Vec::new(),
            decisions: Vec::new(),
            issues: Vec::new(),
        }
    }

    pub fn add_work(&mut self, task_id: &str, action: WorkAction) {
        self.work_done.push(WorkEntry {
            task_id: task_id.to_string(),
            action,
            timestamp: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        });
    }

    pub fn add_learning(&mut self, learning: &str) {
        self.learnings.push(learning.to_string());
    }

    pub fn add_decision(&mut self, decision: &str) {
        self.decisions.push(decision.to_string());
    }

    pub fn add_issue(&mut self, issue: &str) {
        self.issues.push(issue.to_string());
    }

    pub fn end(&mut self) {
        self.ended = Some(chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string());
        self.status = SessionStatus::Ended;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_file_new() {
        let session = SessionFile::new("sess-1", "plan-1");
        assert_eq!(session.id, "sess-1");
        assert_eq!(session.plan_id, "plan-1");
        assert_eq!(session.status, SessionStatus::Active);
        assert!(session.work_done.is_empty());
    }

    #[test]
    fn test_session_add_work() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.add_work("G-SFR-001", WorkAction::Completed);
        assert_eq!(session.work_done.len(), 1);
        assert_eq!(session.work_done[0].task_id, "G-SFR-001");
    }

    #[test]
    fn test_session_add_learning() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.add_learning("Rust async 패턴에서 tokio::join! 권장");
        assert_eq!(session.learnings.len(), 1);
    }

    #[test]
    fn test_session_end() {
        let mut session = SessionFile::new("sess-1", "plan-1");
        session.end();
        assert_eq!(session.status, SessionStatus::Ended);
        assert!(session.ended.is_some());
    }
}
```

**Step 6: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::session --lib`
Expected: 4 tests pass

**Step 7: Commit**

```bash
git add GIDO/src/planning/session.rs GIDO/src/planning/mod.rs
git commit -m "feat(planning): add SessionFile and WorkEntry types"
```

---

### Task 6: Extend gido_paths

**Files:**
- Modify: `GIDO/src/gido_paths.rs`

> **주의:** `gido_paths.rs`에 이미 `pub fn sessions_dir()` (line 172)가 존재합니다.
> 이름 충돌을 피하기 위해 planning 전용 세션 디렉토리는 `planning_sessions_dir()`로 명명합니다.
> 또한 `gido_paths.rs`에는 기존 `#[cfg(test)] mod tests` 블록이 없으므로 테스트 추가를 생략합니다.
> (함수가 `gido_dir().join("planning")` 패턴이므로 트리비얼하게 정확합니다.)

**Step 1: Add planning path functions**

Add to `GIDO/src/gido_paths.rs` (기존 패턴 `pub fn name() -> PathBuf` 준수):
```rust
/// 플래닝 디렉토리
pub fn planning_dir() -> PathBuf {
    gido_dir().join("planning")
}

/// 플랜 인덱스 파일
pub fn plan_index_file() -> PathBuf {
    planning_dir().join("index.json")
}

/// 플래닝 세션 디렉토리 (기존 sessions_dir()과 충돌 방지)
pub fn planning_sessions_dir() -> PathBuf {
    planning_dir().join("sessions")
}

/// 플래닝 세션 파일
pub fn planning_session_file(session_id: &str) -> PathBuf {
    planning_sessions_dir().join(format!("{}.json", session_id))
}

/// 플랜 파일
pub fn plan_file(plan_id: &str) -> PathBuf {
    planning_dir().join(format!("{}.md", plan_id))
}

/// 플래닝 디렉토리 초기화
pub fn init_planning_dir() -> Result<(), std::io::Error> {
    std::fs::create_dir_all(planning_dir())?;
    std::fs::create_dir_all(planning_sessions_dir())?;
    Ok(())
}
```

**Step 2: Verify build**

Run: `cd GIDO && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add GIDO/src/gido_paths.rs
git commit -m "feat(paths): add planning directory path functions"
```

---

## Phase 2: Index Management

### Task 7: Create Index Manager

**Files:**
- Create: `GIDO/src/planning/index_manager.rs`
- Modify: `GIDO/src/planning/mod.rs`

**Step 1: Write failing tests**

`GIDO/src/planning/index_manager.rs` (테스트만):
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// 테스트용 IndexManager 생성 (환경변수 오염 없이 격리된 경로 사용)
    fn test_manager() -> (tempfile::TempDir, IndexManager) {
        let dir = tempdir().unwrap();
        let index_path = dir.path().join("planning").join("index.json");
        let manager = IndexManager::with_path(index_path);
        (dir, manager)
    }

    #[test]
    fn test_index_manager_load_empty() {
        let (_dir, manager) = test_manager();
        let index = manager.load().unwrap();
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_index_manager_add_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");

        manager.add_plan(&meta).unwrap();

        let index = manager.load().unwrap();
        assert_eq!(index.plans.len(), 1);
        assert_eq!(index.plans[0].id, "plan-test");
    }

    #[test]
    fn test_index_manager_find_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");
        manager.add_plan(&meta).unwrap();

        let found = manager.find_plan("plan-test").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().spec_ref, "test-spec");
    }

    #[test]
    fn test_index_manager_remove_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");
        manager.add_plan(&meta).unwrap();

        let removed = manager.remove_plan("plan-test").unwrap();
        assert!(removed.is_some());

        let index = manager.load().unwrap();
        assert!(index.plans.is_empty());
    }
}
```

**Step 2: Add module to mod.rs**

`GIDO/src/planning/mod.rs`에 추가:
```rust
pub mod index_manager;
```

**Step 3: Run tests to verify they FAIL**

Run: `cd GIDO && cargo test planning::index_manager --lib`
Expected: FAIL — `IndexManager` not defined

**Step 4: Write minimal implementation**

`GIDO/src/planning/index_manager.rs` 전체:
```rust
use std::fs;
use std::path::PathBuf;
use crate::gido_paths;
use super::index::{PlanIndex, PlanIndexEntry, SessionEntry};
use super::types::PlanMeta;

/// 인덱스 관리자
pub struct IndexManager {
    index_path: PathBuf,
}

impl IndexManager {
    pub fn new() -> Self {
        Self {
            index_path: gido_paths::plan_index_file(),
        }
    }

    /// 테스트용: 커스텀 경로로 생성 (환경변수 오염 방지)
    #[cfg(test)]
    pub fn with_path(index_path: PathBuf) -> Self {
        Self { index_path }
    }

    /// 인덱스 로드 (없으면 생성)
    pub fn load(&self) -> Result<PlanIndex, String> {
        if !self.index_path.exists() {
            return Ok(PlanIndex::new());
        }

        let content = fs::read_to_string(&self.index_path)
            .map_err(|e| format!("인덱스 읽기 실패: {}", e))?;

        serde_json::from_str(&content)
            .map_err(|e| format!("인덱스 파싱 실패: {}", e))
    }

    /// 인덱스 저장
    pub fn save(&self, index: &PlanIndex) -> Result<(), String> {
        // 부모 디렉토리 생성
        if let Some(parent) = self.index_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
        }

        let content = serde_json::to_string_pretty(index)
            .map_err(|e| format!("인덱스 직렬화 실패: {}", e))?;

        fs::write(&self.index_path, content)
            .map_err(|e| format!("인덱스 저장 실패: {}", e))
    }

    /// 플랜 추가 (중복 ID 방지)
    pub fn add_plan(&self, meta: &PlanMeta) -> Result<(), String> {
        let mut index = self.load()?;
        if index.find_plan(&meta.id).is_some() {
            return Err(format!("플랜 ID '{}' 이미 존재합니다", meta.id));
        }
        let entry = PlanIndexEntry::from_meta(meta);
        index.add_plan(entry);
        self.save(&index)
    }

    /// 플랜 업데이트 (미존재 시 에러)
    pub fn update_plan(&self, meta: &PlanMeta) -> Result<(), String> {
        let mut index = self.load()?;

        let entry = index.plans.iter_mut().find(|p| p.id == meta.id)
            .ok_or_else(|| format!("플랜 '{}' 을 찾을 수 없습니다", meta.id))?;

        entry.title = meta.title.clone();
        entry.status = meta.status;  // Copy type
        entry.tier = meta.tier;      // Copy type
        entry.progress = meta.progress;
        entry.checksum = meta.checksum.clone();
        entry.session_count = meta.session_count;
        entry.active_task = meta.active_task.clone();
        index.touch();
        self.save(&index)
    }

    /// 플랜 제거
    pub fn remove_plan(&self, id: &str) -> Result<Option<PlanIndexEntry>, String> {
        let mut index = self.load()?;
        let entry = index.remove_plan(id);
        self.save(&index)?;
        Ok(entry)
    }

    /// 플랜 조회
    pub fn find_plan(&self, id: &str) -> Result<Option<PlanIndexEntry>, String> {
        let index = self.load()?;
        Ok(index.find_plan(id).cloned())
    }

    /// 세션 추가
    pub fn add_session(&self, entry: SessionEntry) -> Result<(), String> {
        let mut index = self.load()?;
        index.add_session(entry);
        self.save(&index)
    }

    /// 세션 종료
    pub fn end_session(&self, session_id: &str) -> Result<(), String> {
        let mut index = self.load()?;
        index.end_session(session_id);
        self.save(&index)
    }

    /// 전체 인덱스 조회
    pub fn get_all(&self) -> Result<PlanIndex, String> {
        self.load()
    }
}

impl Default for IndexManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    /// 테스트용 IndexManager 생성 (환경변수 오염 없이 격리된 경로 사용)
    fn test_manager() -> (tempfile::TempDir, IndexManager) {
        let dir = tempdir().unwrap();
        let index_path = dir.path().join("planning").join("index.json");
        let manager = IndexManager::with_path(index_path);
        (dir, manager)
    }

    #[test]
    fn test_index_manager_load_empty() {
        let (_dir, manager) = test_manager();
        let index = manager.load().unwrap();
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_index_manager_add_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");

        manager.add_plan(&meta).unwrap();

        let index = manager.load().unwrap();
        assert_eq!(index.plans.len(), 1);
        assert_eq!(index.plans[0].id, "plan-test");
    }

    #[test]
    fn test_index_manager_find_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");
        manager.add_plan(&meta).unwrap();

        let found = manager.find_plan("plan-test").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().spec_ref, "test-spec");
    }

    #[test]
    fn test_index_manager_remove_plan() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-test", "test-spec");
        manager.add_plan(&meta).unwrap();

        let removed = manager.remove_plan("plan-test").unwrap();
        assert!(removed.is_some());

        let index = manager.load().unwrap();
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_index_manager_duplicate_id_rejected() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("plan-dup", "test-spec");
        manager.add_plan(&meta).unwrap();

        let result = manager.add_plan(&meta);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("이미 존재"));
    }

    #[test]
    fn test_index_manager_update_not_found() {
        let (_dir, manager) = test_manager();
        let meta = PlanMeta::new("nonexistent", "test-spec");

        let result = manager.update_plan(&meta);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("찾을 수 없습니다"));
    }
}
```

**Step 5: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::index_manager --lib`
Expected: 6 tests pass

**Step 6: Commit**

```bash
git add GIDO/src/planning/index_manager.rs GIDO/src/planning/mod.rs
git commit -m "feat(planning): add IndexManager for index file operations"
```

---

## Phase 3: Verification

### Task 8: Run Full Test Suite

**Step 1: Run all planning tests**

Run: `cd GIDO && cargo test planning --lib`
Expected: All 29 tests pass (types:3, hash_edit:10, index:6, session:4, index_manager:6)

**Step 2: Run clippy**

Run: `cd GIDO && cargo clippy -- -D warnings`
Expected: No warnings

**Step 3: Format code**

Run: `cd GIDO && cargo fmt`

**Step 4: Final build check**

Run: `cd GIDO && cargo build`
Expected: Build succeeds

**Step 5: Commit any formatting changes**

```bash
git add -A && git commit -m "style: format planning module" || echo "No changes"
```

---

## Final mod.rs State

Task 2~7 완료 후 `GIDO/src/planning/mod.rs`의 최종 상태:

```rust
pub mod types;
pub mod hash_edit;
pub mod index;
pub mod session;
pub mod index_manager;

// 선택적 re-export (코드베이스 패턴 준수 — glob 아닌 개별)
pub use types::{PlanMeta, PlanStatus, SessionLock, Tier};
```

> **패턴 근거:** `amen/mod.rs`는 `pub use types::AmenArgs;` (개별), `spec/mod.rs`는 re-export 없음.
> glob `pub use *`는 `init`, `hada` 등 "flat namespace merge" 모듈에서만 사용됨.

---

## Summary

**Created Files:**
- `GIDO/src/planning/mod.rs` - Module entry point (점진적 확장)
- `GIDO/src/planning/types.rs` - PlanMeta, Tier, PlanStatus, SessionLock
- `GIDO/src/planning/hash_edit.rs` - Checksum computation and edit verification
- `GIDO/src/planning/index.rs` - PlanIndex, SessionEntry, PlanIndexEntry
- `GIDO/src/planning/session.rs` - SessionFile, WorkEntry
- `GIDO/src/planning/index_manager.rs` - Index file operations (DI 지원)

**Modified Files:**
- `GIDO/Cargo.toml` - Added hex (sha2, tempfile은 기존 존재)
- `GIDO/src/main.rs` - Added planning module
- `GIDO/src/gido_paths.rs` - Added planning path functions

**Test Count:** 29 unit tests across 5 modules

**Key Design Decisions:**
1. `Tier` enum은 `reverse/types.rs::RequirementTier`와 중복이나 Serialize 필요로 별도 정의 (`Copy`, `Eq` 포함)
2. `PlanStats`는 계산 프로퍼티 (직렬화 대상 아님) — drift 방지
3. `IndexManager`는 DI 패턴 (`with_path`) — 테스트 격리 (integration test에서는 사용 불가, `#[cfg(test)]` 한정)
4. `InsertAfter`는 `line + 1` 위치에 삽입 — 의미적으로 "after" (마지막줄 이후 삽입 가능)
5. 순차 편집 시 라인 번호 드리프트는 호출자 책임 — 역순 편집 또는 개별 `apply_edits` 호출 권장
6. `DeleteLines`에 `start > end` 방어 검증 추가
7. `mod.rs`는 점진적 확장 — 존재하지 않는 모듈 미선언
8. `planning_sessions_dir()`로 명명 — 기존 `sessions_dir()`과 이름 충돌 방지
9. `Replace`는 모든 occurrence 치환 — 의도적 결정, 문서화 완료
10. trailing newline 보존 — 라인 편집 후 원본 파일의 `\n` 유지
11. `add_plan` 중복 ID 거부, `update_plan` 미존재 ID 에러 반환
12. `PlanIndex::touch()`는 `pub(crate)` — sibling 모듈(`index_manager`)에서 접근 필요

**Next Steps (Future PRs):**
1. CLI commands (`gido plan start/status/update/end`)
2. Web API endpoints
3. Integration with existing spec parsing
4. MUSE system integration
