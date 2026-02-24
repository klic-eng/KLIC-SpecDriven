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

**Step 1: Add sha2 and hex crates**

```toml
# In [dependencies] section
sha2 = "0.10"
hex = "0.4"
```

**Step 2: Verify build**

Run: `cd GIDO && cargo build`
Expected: Build succeeds

**Step 3: Commit**

```bash
git add GIDO/Cargo.toml
git commit -m "chore: add sha2 and hex dependencies for checksum"
```

---

### Task 2: Create Planning Types

**Files:**
- Create: `GIDO/src/planning/mod.rs`
- Create: `GIDO/src/planning/types.rs`

**Step 1: Create planning module**

`GIDO/src/planning/mod.rs`:
```rust
pub mod types;
pub mod hash_edit;
pub mod index;
pub mod session;

pub use types::*;
pub use hash_edit::*;
pub use index::*;
pub use session::*;
```

**Step 2: Write failing test for PlanMeta**

`GIDO/src/planning/types.rs`:
```rust
use serde::{Deserialize, Serialize};

/// 플랜 상태
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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

/// 티어
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
        let now = chrono::Local::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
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

**Step 3: Run test to verify it passes**

Run: `cd GIDO && cargo test planning::types --lib`
Expected: 3 tests pass

**Step 4: Register module in main.rs**

Add to `GIDO/src/main.rs`:
```rust
pub mod planning;
```

**Step 5: Verify build**

Run: `cd GIDO && cargo build`
Expected: Build succeeds

**Step 6: Commit**

```bash
git add GIDO/src/planning/mod.rs GIDO/src/planning/types.rs GIDO/src/main.rs
git commit -m "feat(planning): add PlanMeta and related types"
```

---

### Task 3: Create Hash-Anchored Edit Module

**Files:**
- Create: `GIDO/src/planning/hash_edit.rs`

**Step 1: Write failing test for checksum**

`GIDO/src/planning/hash_edit.rs`:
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
    Replace { old: String, new: String },
    InsertAfter { line: usize, content: String },
    DeleteLines { start: usize, end: usize },
}

/// 편집 요청
#[derive(Debug)]
pub struct EditRequest {
    pub path: std::path::PathBuf,
    pub old_checksum: String,
    pub edits: Vec<(EditKind, String)>,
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
    // 1. 현재 파일 읽기
    let current = read_file_with_checksum(&request.path)?;

    // 2. 체크섬 검증
    if current.checksum != request.old_checksum {
        return Err(EditError::StaleFile {
            expected: request.old_checksum,
            actual: current.checksum,
        });
    }

    // 3. 편집 적용
    let mut content = current.content;
    let mut lines_changed = 0;

    for (edit, _) in request.edits {
        match edit {
            EditKind::Replace { old, new } => {
                if !content.contains(&old) {
                    return Err(EditError::ContentNotFound(old));
                }
                content = content.replace(&old, &new);
                lines_changed += 1;
            }
            EditKind::InsertAfter { line, content: new_content } => {
                let mut lines: Vec<&str> = content.lines().collect();
                if line > lines.len() {
                    return Err(EditError::ContentNotFound(format!("Line {}", line)));
                }
                lines.insert(line, &new_content);
                content = lines.join("\n");
                lines_changed += 1;
            }
            EditKind::DeleteLines { start, end } => {
                let mut lines: Vec<&str> = content.lines().collect();
                if end >= lines.len() {
                    return Err(EditError::ContentNotFound(format!("Lines {}-{}", start, end)));
                }
                lines.drain(start..=end);
                content = lines.join("\n");
                lines_changed += end - start + 1;
            }
        }
    }

    // 4. 파일 저장
    fs::write(&request.path, &content)
        .map_err(|e| EditError::IoError(e.to_string()))?;

    // 5. 새 체크섬 계산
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
    use std::io::Write;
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

        // 파일 변경
        fs::write(&file_path, "modified").unwrap();

        let request = EditRequest {
            path: file_path.clone(),
            old_checksum,
            edits: vec![],
        };

        let result = apply_edits(request);
        assert!(matches!(result, Err(EditError::StaleFile { .. })));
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
            edits: vec![(EditKind::Replace {
                old: "hello".to_string(),
                new: "hi".to_string(),
            }, "".to_string())],
        };

        let result = apply_edits(request).unwrap();
        assert!(result.success);

        let new_content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(new_content, "hi world");
    }
}
```

**Step 2: Add tempfile dev dependency**

`GIDO/Cargo.toml`:
```toml
[dev-dependencies]
tempfile = "3"
```

**Step 3: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::hash_edit --lib`
Expected: 6 tests pass

**Step 4: Commit**

```bash
git add GIDO/src/planning/hash_edit.rs GIDO/Cargo.toml
git commit -m "feat(planning): add hash-anchored edit module with checksum verification"
```

---

### Task 4: Create Index Types

**Files:**
- Create: `GIDO/src/planning/index.rs`

**Step 1: Write index types**

`GIDO/src/planning/index.rs`:
```rust
use serde::{Deserialize, Serialize};
use super::types::{PlanStatus, Tier};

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
    pub fn from_meta(meta: &super::PlanMeta) -> Self {
        Self {
            id: meta.id.clone(),
            title: meta.title.clone(),
            spec_ref: meta.spec_ref.clone(),
            status: meta.status.clone(),
            tier: meta.tier.clone(),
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionIndex {
    pub active: Vec<SessionEntry>,
    pub recent: Vec<SessionEntry>,
}

impl Default for SessionIndex {
    fn default() -> Self {
        Self {
            active: Vec::new(),
            recent: Vec::new(),
        }
    }
}

/// 플랜 통계
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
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
    pub stats: PlanStats,
}

impl Default for PlanIndex {
    fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            updated: chrono::Local::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            plans: Vec::new(),
            sessions: SessionIndex::default(),
            stats: PlanStats::default(),
        }
    }
}

impl PlanIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_plan(&mut self, entry: PlanIndexEntry) {
        self.plans.push(entry);
        self.stats.total_plans += 1;
        self.touch();
    }

    pub fn remove_plan(&mut self, id: &str) -> Option<PlanIndexEntry> {
        if let Some(pos) = self.plans.iter().position(|p| p.id == id) {
            let entry = self.plans.remove(pos);
            self.stats.total_plans = self.stats.total_plans.saturating_sub(1);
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
            if self.sessions.recent.len() > 10 {
                self.sessions.recent.remove(0);
            }
            self.touch();
        }
    }

    fn touch(&mut self) {
        self.updated = chrono::Local::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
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
        assert_eq!(index.stats.total_plans, 1);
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
}
```

**Step 2: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::index --lib`
Expected: 5 tests pass

**Step 3: Commit**

```bash
git add GIDO/src/planning/index.rs
git commit -m "feat(planning): add PlanIndex and SessionIndex types"
```

---

### Task 5: Create Session Types

**Files:**
- Create: `GIDO/src/planning/session.rs`

**Step 1: Write session types**

`GIDO/src/planning/session.rs`:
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
            started: chrono::Local::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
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
            timestamp: chrono::Local::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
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
        self.ended = Some(chrono::Local::now().format("%Y-%m-%dT%H:%M:%SZ").to_string());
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

**Step 2: Run tests to verify they pass**

Run: `cd GIDO && cargo test planning::session --lib`
Expected: 4 tests pass

**Step 3: Commit**

```bash
git add GIDO/src/planning/session.rs
git commit -m "feat(planning): add SessionFile and WorkEntry types"
```

---

### Task 6: Extend gido_paths

**Files:**
- Modify: `GIDO/src/gido_paths.rs`

**Step 1: Add planning path functions**

Add to `GIDO/src/gido_paths.rs`:
```rust
/// 플래닝 디렉토리
pub fn planning_dir() -> PathBuf {
    gido_dir().join("planning")
}

/// 플랜 인덱스 파일
pub fn plan_index_file() -> PathBuf {
    planning_dir().join("index.json")
}

/// 세션 디렉토리
pub fn sessions_dir() -> PathBuf {
    planning_dir().join("sessions")
}

/// 세션 파일
pub fn session_file(session_id: &str) -> PathBuf {
    sessions_dir().join(format!("{}.json", session_id))
}

/// 플랜 파일
pub fn plan_file(plan_id: &str) -> PathBuf {
    planning_dir().join(format!("{}.md", plan_id))
}

/// 플래닝 디렉토리 초기화
pub fn init_planning_dir() -> Result<(), std::io::Error> {
    std::fs::create_dir_all(planning_dir())?;
    std::fs::create_dir_all(sessions_dir())?;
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

**Step 1: Write index manager**

`GIDO/src/planning/index_manager.rs`:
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
        // 디렉토리 생성
        gido_paths::init_planning_dir()
            .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

        let content = serde_json::to_string_pretty(index)
            .map_err(|e| format!("인덱스 직렬화 실패: {}", e))?;

        fs::write(&self.index_path, content)
            .map_err(|e| format!("인덱스 저장 실패: {}", e))
    }

    /// 플랜 추가
    pub fn add_plan(&self, meta: &PlanMeta) -> Result<(), String> {
        let mut index = self.load()?;
        let entry = PlanIndexEntry::from_meta(meta);
        index.add_plan(entry);
        self.save(&index)
    }

    /// 플랜 업데이트
    pub fn update_plan(&self, meta: &PlanMeta) -> Result<(), String> {
        let mut index = self.load()?;

        if let Some(entry) = index.plans.iter_mut().find(|p| p.id == meta.id) {
            entry.title = meta.title.clone();
            entry.status = meta.status.clone();
            entry.tier = meta.tier.clone();
            entry.progress = meta.progress;
            entry.checksum = meta.checksum.clone();
            entry.session_count = meta.session_count;
            entry.active_task = meta.active_task.clone();
            self.save(&index)?;
        }

        Ok(())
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

    fn setup_test_env() -> tempfile::TempDir {
        tempdir().unwrap()
    }

    #[test]
    fn test_index_manager_load_empty() {
        let dir = setup_test_env();
        std::env::set_var("GIDO_HOME", dir.path());
        let manager = IndexManager::new();
        let index = manager.load().unwrap();
        assert!(index.plans.is_empty());
    }

    #[test]
    fn test_index_manager_add_plan() {
        let dir = setup_test_env();
        std::env::set_var("GIDO_HOME", dir.path());

        let manager = IndexManager::new();
        let meta = PlanMeta::new("plan-test", "test-spec");

        manager.add_plan(&meta).unwrap();

        let index = manager.load().unwrap();
        assert_eq!(index.plans.len(), 1);
        assert_eq!(index.plans[0].id, "plan-test");
    }

    #[test]
    fn test_index_manager_find_plan() {
        let dir = setup_test_env();
        std::env::set_var("GIDO_HOME", dir.path());

        let manager = IndexManager::new();
        let meta = PlanMeta::new("plan-test", "test-spec");
        manager.add_plan(&meta).unwrap();

        let found = manager.find_plan("plan-test").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().spec_ref, "test-spec");
    }
}
```

**Step 2: Update mod.rs to export index_manager**

`GIDO/src/planning/mod.rs`:
```rust
pub mod types;
pub mod hash_edit;
pub mod index;
pub mod session;
pub mod index_manager;

pub use types::*;
pub use hash_edit::*;
pub use index::*;
pub use session::*;
pub use index_manager::*;
```

**Step 3: Run tests**

Run: `cd GIDO && cargo test planning::index_manager --lib`
Expected: 3 tests pass

**Step 4: Commit**

```bash
git add GIDO/src/planning/index_manager.rs GIDO/src/planning/mod.rs
git commit -m "feat(planning): add IndexManager for index file operations"
```

---

## Phase 3: Verification

### Task 8: Run Full Test Suite

**Step 1: Run all planning tests**

Run: `cd GIDO && cargo test planning --lib`
Expected: All tests pass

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

## Summary

**Created Files:**
- `GIDO/src/planning/mod.rs` - Module entry point
- `GIDO/src/planning/types.rs` - PlanMeta, Tier, PlanStatus, SessionLock
- `GIDO/src/planning/hash_edit.rs` - Checksum computation and edit verification
- `GIDO/src/planning/index.rs` - PlanIndex, SessionEntry, PlanIndexEntry
- `GIDO/src/planning/session.rs` - SessionFile, WorkEntry
- `GIDO/src/planning/index_manager.rs` - Index file operations

**Modified Files:**
- `GIDO/Cargo.toml` - Added sha2, hex, tempfile
- `GIDO/src/main.rs` - Added planning module
- `GIDO/src/gido_paths.rs` - Added planning path functions

**Next Steps (Future PRs):**
1. CLI commands (`gido plan start/status/update/end`)
2. Web API endpoints
3. Integration with existing spec parsing
4. MUSE system integration
