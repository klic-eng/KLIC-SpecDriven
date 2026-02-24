# Session Persistence & Hash-Anchored Edit Design

> oh-my-opencode 컨텍스트 관리 패턴을 GIDO에 적용하는 설계 문서

## Overview

### Problem Statement

1. **반복 읽기 비용**: 세션 재개 시 전체 플랜 파일을 다시 읽어야 함
2. **세션 상태 추적**: 여러 세션이 같은 파일에 동시 접근 시 충돌
3. **편집 검증 부재**: 파일 변경 감지 없이 덮어쓰기 발생

### Proposed Solution

1. **세션 지속성**: 프론트메터 + 인덱스 시스템으로 빠른 상태 조회
2. **Hash-Anchored Edit**: 파일 체크섬으로 편집 전 검증

---

## 1. Session Persistence

### 1.1 Directory Structure

```
.gido/
├── planning/
│   ├── index.json                    # 전체 플랜 인덱스
│   ├── plan-{spec}-{date}.md         # 플랜 파일
│   └── sessions/
│       ├── sess-{id}.json            # 세션 메타데이터
│       └── ...
└── specs/
    └── {spec}/
        └── requirements.md
```

### 1.2 Plan File Frontmatter

기존 Spec 프론트메터와 조화를 맞춘 구조:

```yaml
---
# 공통 필드 (ParsedSpecMeta와 일치)
id: "plan-auth-20260224"
title: "User Authentication Plan"
version: "1.0.0"
status: "in_progress"           # draft/review/approved/in_progress/completed
created: "2026-02-24T10:30:00Z"
updated: "2026-02-24T14:45:00Z"
tags: ["auth", "security"]

# Planning 전용 필드
spec_ref: "user-auth"           # 참조하는 스펙 ID
tier: "mvp"                     # 현재 작업 티어
progress: 0.35                  # 전체 진행률 (0.0-1.0)
active_task: "G-SFR-AUTH-003"   # 현재 작업 중인 요구사항
checksum: "a1b2c3d4"            # SHA256 앞 8자리

# 세션 관리
session_id: "sess-abc123"       # 현재 활성 세션
session_count: 3                # 총 세션 수
lock:
  holder: "sess-abc123"
  acquired_at: "2026-02-24T14:00:00Z"
  expires_at: "2026-02-24T18:00:00Z"
---
```

### 1.3 Index File Structure

`.gido/planning/index.json`:

```json
{
  "version": "1.0",
  "updated": "2026-02-24T14:45:00Z",
  "plans": [
    {
      "id": "plan-auth-20260224",
      "title": "User Authentication Plan",
      "spec_ref": "user-auth",
      "status": "in_progress",
      "tier": "mvp",
      "progress": 0.35,
      "checksum": "a1b2c3d4",
      "session_count": 3,
      "active_task": "G-SFR-AUTH-003"
    }
  ],
  "sessions": {
    "active": [
      {
        "id": "sess-abc123",
        "plan_id": "plan-auth-20260224",
        "started": "2026-02-24T14:00:00Z",
        "status": "active"
      }
    ],
    "recent": []
  },
  "stats": {
    "total_plans": 5,
    "active_plans": 2,
    "completed_plans": 3
  }
}
```

### 1.4 Session File Structure

`.gido/planning/sessions/sess-{id}.json`:

```json
{
  "id": "sess-abc123",
  "plan_id": "plan-auth-20260224",
  "started": "2026-02-24T14:00:00Z",
  "ended": null,
  "status": "active",
  "work_done": [
    {
      "task_id": "G-SFR-AUTH-001",
      "action": "completed",
      "timestamp": "2026-02-24T14:15:00Z"
    },
    {
      "task_id": "G-SFR-AUTH-002",
      "action": "completed",
      "timestamp": "2026-02-24T14:30:00Z"
    }
  ],
  "learnings": [
    "Rust async 패턴에서 tokio::join! 권장"
  ],
  "decisions": [
    "JWT 라이브러리: jsonwebtoken 선택"
  ],
  "issues": [
    "Redis 연결 풀 설정 재검토 필요"
  ]
}
```

### 1.5 Rust Types

```rust
// GIDO/src/planning/types.rs

use serde::{Deserialize, Serialize};

/// 플랜 메타데이터 (기존 ParsedSpecMeta와 조화)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanMeta {
    // 공통 필드
    pub id: String,
    pub title: String,
    pub version: String,
    pub status: PlanStatus,
    pub created: String,
    pub updated: String,
    pub tags: Vec<String>,

    // Planning 전용 필드
    pub spec_ref: String,
    pub tier: Tier,
    pub progress: f32,
    pub active_task: Option<String>,
    pub checksum: String,

    // 세션 관리
    pub session_id: Option<String>,
    pub session_count: u32,
    pub lock: Option<SessionLock>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlanStatus {
    Draft,
    Review,
    Approved,
    InProgress,
    Completed,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Tier {
    Mvp,
    Core,
    Product,
    Rfp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLock {
    pub holder: String,
    pub acquired_at: String,
    pub expires_at: String,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionIndex {
    pub active: Vec<SessionEntry>,
    pub recent: Vec<SessionEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEntry {
    pub id: String,
    pub plan_id: String,
    pub started: String,
    pub status: SessionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SessionStatus {
    Active,
    Idle,
    Ended,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStats {
    pub total_plans: u32,
    pub active_plans: u32,
    pub completed_plans: u32,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkEntry {
    pub task_id: String,
    pub action: WorkAction,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WorkAction {
    Started,
    Completed,
    Blocked,
    Skipped,
}
```

---

## 2. Hash-Anchored Edit

### 2.1 Concept

oh-my-opencode의 Hash-Anchored Edit에서 영감을 받아, 파일 수정 전 체크섬을 검증하여 충돌을 방지합니다.

**oh-my-opencode 방식** (라인 단위 해시):
```
11#VK| function hello() {
22#XJ|   return "world";
33#MB| }
```

**GIDO 방식** (파일 전체 해시 - 토큰 효율성):
```yaml
checksum: "a1b2c3d4"  # SHA256 앞 8자리
```

### 2.2 Workflow

```
1. 파일 읽기
   ↓
2. 체크섬 계산 + 응답에 포함
   ↓
3. 사용자 편집 요청 (이전 체크섬 포함)
   ↓
4. 현재 파일 체크섬 검증
   ├─ 일치 → 편집 적용
   └─ 불일치 → StaleFile 에러
```

### 2.3 Rust Implementation

```rust
// GIDO/src/planning/hash_edit.rs

use sha2::{Sha256, Digest};
use std::path::Path;
use std::fs;

/// SHA256 해시 계산 (앞 8자리만 사용)
pub fn compute_checksum(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let result = hasher.finalize();
    hex::encode(&result[..4]) // 앞 8자리
}

/// 파일 읽기 + 체크섬 포함
#[derive(Debug)]
pub struct FileReadResult {
    pub content: String,
    pub checksum: String,
    pub lines: usize,
}

pub fn read_file_with_checksum(path: &Path) -> Result<FileReadResult, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let checksum = compute_checksum(&content);
    let lines = content.lines().count();

    Ok(FileReadResult {
        content,
        checksum,
        lines,
    })
}

/// 편집 요청
#[derive(Debug)]
pub struct EditRequest {
    pub path: std::path::PathBuf,
    pub old_checksum: String,
    pub edits: Vec<Edit>,
}

#[derive(Debug)]
pub struct Edit {
    pub kind: EditKind,
    pub content: String,
}

#[derive(Debug)]
pub enum EditKind {
    Replace { old: String, new: String },
    Insert { after_line: usize },
    Delete { start_line: usize, end_line: usize },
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
    StaleFile {
        expected: String,
        actual: String,
    },
    ContentNotFound(String),
    IoError(String),
}

/// 검증된 편집 적용
pub fn apply_edits(request: EditRequest) -> Result<EditResult, EditError> {
    // 1. 현재 파일 읽기
    let current = read_file_with_checksum(&request.path)
        .map_err(|e| EditError::IoError(e.to_string()))?;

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

    for edit in request.edits {
        match edit.kind {
            EditKind::Replace { old, new } => {
                if !content.contains(&old) {
                    return Err(EditError::ContentNotFound(old));
                }
                content = content.replace(&old, &new);
                lines_changed += 1;
            }
            EditKind::Insert { after_line } => {
                let lines: Vec<&str> = content.lines().collect();
                if after_line > lines.len() {
                    return Err(EditError::ContentNotFound(format!(
                        "Line {} not found",
                        after_line
                    )));
                }
                let mut new_lines = lines.clone();
                new_lines.insert(after_line, &edit.content);
                content = new_lines.join("\n");
                lines_changed += 1;
            }
            EditKind::Delete { start_line, end_line } => {
                let lines: Vec<&str> = content.lines().collect();
                let mut new_lines = lines.clone();
                new_lines.drain(start_line..=end_line);
                content = new_lines.join("\n");
                lines_changed += end_line - start_line + 1;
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
```

### 2.4 CLI Integration

```bash
# 플랜 시작 (세션 생성 + 락 획득)
gido plan start <spec> --tier mvp

# 플랜 상태 확인 (인덱스에서 빠르게 조회)
gido plan status <plan-id>

# 플랜 업데이트 (체크섬 검증)
gido plan update <plan-id> --task G-SFR-AUTH-003 --progress 0.5

# 세션 종료 (락 해제)
gido plan end <plan-id>

# 강제 락 해제 (다른 세션이 블록된 경우)
gido plan unlock <plan-id> --force
```

---

## 3. Integration Points

### 3.1 gido_paths.rs 확장

```rust
// GIDO/src/gido_paths.rs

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
```

### 3.2 기존 Spec 파서와 조화

```rust
// GIDO/src/commands/spec/parse.rs 확장

/// 플랜 프론트메터 파싱 (기존 parse_frontmatter와 호환)
pub fn parse_plan_frontmatter(content: &str, default_id: &str) -> Result<PlanMeta, String> {
    let mut meta = PlanMeta::default_with_id(default_id);

    if let Some(rest) = content.strip_prefix("---") {
        if let Some(end_idx) = rest.find("---") {
            let frontmatter = &rest[..end_idx];

            for line in frontmatter.lines() {
                let line = line.trim();
                if let Some((key, value)) = line.split_once(':') {
                    let key = key.trim();
                    let value = value.trim().trim_matches('"').trim_matches('\'');

                    match key {
                        // 공통 필드
                        "id" => meta.id = value.to_string(),
                        "title" => meta.title = value.to_string(),
                        "version" => meta.version = value.to_string(),
                        "status" => meta.status = parse_plan_status(value),
                        "created" => meta.created = value.to_string(),
                        "updated" => meta.updated = value.to_string(),

                        // Planning 전용 필드
                        "spec_ref" => meta.spec_ref = value.to_string(),
                        "tier" => meta.tier = parse_tier(value),
                        "progress" => meta.progress = value.parse().unwrap_or(0.0),
                        "active_task" => meta.active_task = Some(value.to_string()),
                        "checksum" => meta.checksum = value.to_string(),
                        "session_id" => meta.session_id = Some(value.to_string()),
                        "session_count" => meta.session_count = value.parse().unwrap_or(0),

                        _ => {}
                    }
                }
            }
        }
    }

    Ok(meta)
}
```

---

## 4. Error Handling

### 4.1 Stale File Error

```rust
// 체크섬 불일치 시 사용자에게 안내
EditError::StaleFile { expected, actual } => {
    eprintln!("⚠️  파일이 다른 세션에서 수정되었습니다.");
    eprintln!("   예상 체크섬: {}", expected);
    eprintln!("   실제 체크섬: {}", actual);
    eprintln!("   최신 버전을 읽은 후 다시 시도하세요.");
}
```

### 4.2 Session Lock Error

```rust
// 락 획득 실패 시 사용자에게 안내
SessionLockError::AlreadyLocked { holder, expires_at } => {
    eprintln!("🔒 이 플랜은 다른 세션에서 사용 중입니다.");
    eprintln!("   세션: {}", holder);
    eprintln!("   만료: {}", expires_at);
    eprintln!("   강제 해제: gido plan unlock <plan-id> --force");
}
```

---

## 5. Testing Strategy

### 5.1 Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_checksum() {
        let content = "hello world";
        let checksum = compute_checksum(content);
        assert_eq!(checksum.len(), 8);
    }

    #[test]
    fn test_checksum_changes_on_edit() {
        let original = "hello";
        let modified = "hello world";

        assert_ne!(compute_checksum(original), compute_checksum(modified));
    }

    #[test]
    fn test_stale_file_detection() {
        // 파일 생성
        // 체크섬 읽기
        // 외부에서 파일 수정
        // 편집 시도 → StaleFile 에러 확인
    }

    #[test]
    fn test_session_lock_acquire_release() {
        // 락 획득
        // 중복 락 시도 → 실패
        // 락 해제
        // 다시 락 획득 → 성공
    }
}
```

### 5.2 Integration Tests

```rust
#[test]
fn test_full_planning_workflow() {
    // 1. 플랜 생성
    // 2. 세션 시작
    // 3. 작업 진행 (체크섬 검증)
    // 4. 세션 종료
    // 5. 인덱스 업데이트 확인
}
```

---

## 6. Migration Plan

### Phase 1: Infrastructure
- [ ] `planning/types.rs` 타입 정의
- [ ] `gido_paths.rs` 경로 함수 추가
- [ ] `hash_edit.rs` 체크섬 계산/검증

### Phase 2: CLI Commands
- [ ] `gido plan start` 세션 생성 + 락
- [ ] `gido plan status` 인덱스 조회
- [ ] `gido plan update` 체크섬 검증 편집
- [ ] `gido plan end` 세션 종료 + 락 해제

### Phase 3: Integration
- [ ] 기존 `spec/parse.rs`와 조화
- [ ] 웹 API 엔드포인트 추가
- [ ] MUSE 시스템과 연동

---

## 7. References

- [oh-my-opencode Hash-Anchored Edit](https://github.com/code-yeongyu/oh-my-opencode)
- [The Harness Problem - Can Bölük](https://canb.nl/)
- GIDO 기존 `ParsedSpecMeta` 구조체
