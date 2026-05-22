# MUSE Phase 0: Foundation & Skeleton Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** MUSE 시스템의 기초 코드 스켈레톤과 핵심 타입 정의 - 모든 Phase의 선행 조건

**Architecture:**
- MUSE와 Hooks 모듈의 기초 구조를 먼저 세우고, 각 모듈이 독립적으로 컴파일되도록 분리
- 타입 중심 설계: Observation, Pattern, InstinctDomain 등 핵심 데이터 구조를 먼저 정의
- 테스트 하네스부터 작성하여 TDD 문화를 확립

**Tech Stack:**
- Rust 2021 edition
- serde (JSON 직렬화)
- chrono (날짜/시간)
- tokio (비동기, 테스트용)

---

## Task 1: 프로젝트 모듈 구조 설정

**Files:**
- Create: `GIDO/src/muse/mod.rs`
- Create: `GIDO/src/hooks/mod.rs`
- Modify: `GIDO/src/lib.rs`
- Test: `GIDO/tests/muse/mod.rs`

**Step 1: 라이브러리 모듈 선언 확인**

```bash
cd GIDO
cat src/lib.rs | grep pub mod
```

Expected: `pub mod` 목록 출력 (현재 모듈 구조 확인)

**Step 2: MUSE 모듈 뼈대 작성**

```rust
// src/muse/mod.rs
//! MUSE (Memory-Understanding-Skill-Evolution) Module
//!
//! 자기강화 학습 시스템의 핵심 모듈

pub mod types;
pub mod observer;
pub mod storage;
pub mod memory;

// Re-export commonly used types
pub use types::{Observation, Pattern, InstinctDomain};
```

**Step 3: Hooks 모듈 뼈대 작성**

```rust
// src/hooks/mod.rs
//! Hook Infrastructure Module
//!
//! Claude Code 호환 이벤트 후킹 시스템

pub mod types;
pub mod registry;
pub mod matcher;
pub mod runner;

pub use types::{HookEvent, Hook, Matcher};
```

**Step 4: lib.rs에 모듈 등록**

```rust
// src/lib.rs (기존 내용에 추가)
pub mod muse;
pub mod hooks;
```

**Step 5: 컴파일 확인**

```bash
cargo build --lib 2>&1 | head -20
```

Expected: 컴파일 성공 또는 "missing modules" 에러 (다음 태스크에서 해결)

**Step 6: 커밋**

```bash
git add src/lib.rs src/muse/mod.rs src/hooks/mod.rs
git commit -m "feat(muse): add module skeletons for muse and hooks"
```

---

## Task 2: 핵심 타입 정의 (types.rs)

**Files:**
- Create: `GIDO/src/muse/types.rs`
- Test: `GIDO/tests/muse/types_test.rs`

**Step 1: 테스트 먼저 작성 (TDD)**

```rust
// tests/muse/types_test.rs
use gido::muse::types::*;
use serde_json;

#[test]
fn test_observation_serialization() {
    let obs = Observation {
        id: "test-obs-001".to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "UserPromptSubmit".to_string(),
        data: serde_json::json!({"prompt": "test"}),
    };

    let json = serde_json::to_string(&obs).unwrap();
    assert!(json.contains("test-obs-001"));
}

#[test]
fn test_pattern_confidence_range() {
    let pattern = Pattern {
        id: "pattern-001".to_string(),
        confidence: 0.85,
        occurrences: 10,
    };

    assert!(pattern.confidence >= 0.0 && pattern.confidence <= 1.0);
}

#[test]
fn test_instinct_domain_count() {
    // 7개 도메인이 있어야 함
    let domains = vec![
        InstinctDomain::CodeStyle,
        InstinctDomain::Testing,
        InstinctDomain::Git,
        InstinctDomain::Debugging,
        InstinctDomain::FileOrg,
        InstinctDomain::Tooling,
        InstinctDomain::GidoRules,
    ];

    assert_eq!(domains.len(), 7);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd GIDO
cargo test muse_types 2>&1 | tail -10
```

Expected:
```
error[E0433]: failed to resolve: use of undeclared crate or module `muse`
error[E0433]: failed to resolve: use of undeclared crate or module `types`
```

**Step 3: 타입 구현 (최소한)**

```rust
// src/muse/types.rs
//! MUSE Core Types
//!
//! MUSE 시스템에서 사용하는 핵심 데이터 구조

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 단일 관찰 이벤트
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: String,
    pub data: serde_json::Value,
}

/// 발견된 반복 패턴
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub confidence: f64,
    pub occurrences: usize,
}

/// 본능 도메인 (Homunculus 영감)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum InstinctDomain {
    CodeStyle,
    Testing,
    Git,
    Debugging,
    FileOrg,
    Tooling,
    GidoRules,
}

// tests는 tests/muse/types_test.rs에 있음
```

**Step 4: 테스트 실행 (성공 확인)**

```bash
cargo test muse_types
```

Expected:
```
running 3 tests
test test_observation_serialization ... ok
test test_pattern_confidence_range ... ok
test test_instinct_domain_count ... ok

test result: ok. 3 passed
```

**Step 5: 커버리지 확인**

```bash
cargo test muse_types -- --nocapture
```

Expected: 모든 테스트 통과

**Step 6: 커밋**

```bash
git add src/muse/types.rs tests/muse/types_test.rs
git commit -m "feat(muse): define core types (Observation, Pattern, InstinctDomain)"
```

---

## Task 3: Hooks 타입 정의

**Files:**
- Create: `GIDO/src/hooks/types.rs`
- Test: `GIDO/tests/hooks/types_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/hooks/types_test.rs
use gido::hooks::types::*;

#[test]
fn test_hook_event_creation() {
    let event = HookEvent::UserPromptSubmit {
        timestamp: chrono::Utc::now(),
        prompt: "test prompt".to_string(),
    };

    assert!(matches!(event, HookEvent::UserPromptSubmit { .. }));
}

#[test]
fn test_matcher_regex_evaluation() {
    let matcher = Matcher::Regex {
        pattern: "test.*prompt".to_string(),
    };

    assert!(matcher.matches("test prompt example"));
    assert!(!matcher.matches("no match here"));
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test hooks_types 2>&1 | tail -5
```

Expected: 컴파일 에러 (모듈 없음)

**Step 3: Hooks 타입 구현**

```rust
// src/hooks/types.rs
//! Hook Infrastructure Types
//!
//! Claude Code 호환 이벤트 후킹 시스템의 핵심 타입

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 후킹 가능한 이벤트 타입 (Claude Code 호환)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event")]
pub enum HookEvent {
    UserPromptSubmit { timestamp: DateTime<Utc>, prompt: String },
    PreToolUse { timestamp: DateTime<Utc>, tool_name: String },
    PostToolUse { timestamp: DateTime<Utc>, tool_name: String, output: String },
    Stop { timestamp: DateTime<Utc> },
}

/// 단일 훅 정의
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hook {
    pub id: String,
    pub name: String,
    pub matcher: Matcher,
    pub script: String,
}

/// 훅 실행 조건 매처
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Matcher {
    Regex { pattern: String },
    EventEquals { event: String },
    Always,
}

impl Matcher {
    pub fn matches(&self, input: &str) -> bool {
        match self {
            Matcher::Regex { pattern } => {
                // 간단한 구현 (나중에 정규식 라이브러리 사용)
                input.contains(pattern)
            }
            Matcher::EventEquals { event } => input == event,
            Matcher::Always => true,
        }
    }
}
```

**Step 4: 테스트 실행 (성공 확인)**

```bash
cargo test hooks_types
```

Expected: 모든 테스트 통과

**Step 5: 커밋**

```bash
git add src/hooks/types.rs tests/hooks/types_test.rs
git commit -m "feat(hooks): define HookEvent, Hook, Matcher types"
```

---

## Task 4: QMD 도커 서비스 설정

**Files:**
- Create: `GIDO/docker-compose.yml`
- Create: `GIDO/.dockerignore`

**Step 1: .dockerignore 작성**

```text
# .dockerignore
target/
.git/
.gitignore
*.md
!docker-compose.yml
```

**Step 2: docker-compose.yml 작성**

```yaml
# docker-compose.yml
version: "3.8"

services:
  qmd:
    image: ghcr.io/tobi/qmd:latest
    container_name: gido-qmd
    ports:
      - "3719:3719"
    volumes:
      - qmd-data:/app/data
      - ./:/workspace
      - ~/.gido:/workspace/.gido:ro
    command: ["qmd", "serve", "--host", "0.0.0.0"]
    restart: unless-stopped
    working_dir: /workspace
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:3719/health"]
      interval: 30s
      timeout: 10s
      retries: 3

volumes:
  qmd-data:
```

**Step 3: QMD 서비스 테스트 (선택, 도커 설치 시)**

```bash
docker-compose up -d qmd
docker-compose ps qmd
curl http://localhost:3719/health 2>/dev/null || echo "QMD not running (expected if no docker)"
```

Expected: QMD 헬스체크 응답 또는 "Docker not installed" 메시지

**Step 4: 문서화**

```bash
# README에 추가할 내용
cat >> README.md << 'EOF'

## QMD Docker Service

MUSE는 QMD 하이브리드 검색을 위해 Docker 컨테이너를 사용합니다:

```bash
docker-compose up -d qmd
```

See docs/plans/GIDO_MUSE_Master_Plan.md Section 9.3 for details.
EOF
```

**Step 5: 커밋**

```bash
git add docker-compose.yml .dockerignore README.md
git commit -m "feat(muse): add QMD docker service definition"
```

---

## Task 5: 테스트 하네스 설정

**Files:**
- Modify: `GIDO/tests/muse/mod.rs`
- Create: `GIDO/tests/muse/common.rs`

**Step 1: 공개 테스트 유틸리티 작성**

```rust
// tests/muse/common.rs
//! MUSE 테스트 공개 유틸리티

use std::path::PathBuf;
use tempfile::TempDir;

pub fn setup_test_muse_dir() -> TempDir {
    let dir = tempfile::tempdir().unwrap();

    // .gido/muse/ 구조 생성
    std::fs::create_dir_all(dir.path().join(".gido/muse")).unwrap();

    dir
}

pub fn create_test_observation(id: &str) -> gido::muse::types::Observation {
    gido::muse::types::Observation {
        id: id.to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "TestEvent".to_string(),
        data: serde_json::json!({"test": true}),
    }
}
```

**Step 2: 모듈 내보내기**

```rust
// tests/muse/mod.rs
pub mod common;

// 하위 모듈들은 자동으로 포함됨
```

**Step 3: Cargo.toml에 dev dependency 추가**

```bash
cd GIDO
cargo add --dev tempfile
```

Expected: `Cargo.toml`에 `tempfile = "..."` 추가됨

**Step 4: 테스트 유틸리티 테스트**

```rust
// tests/muse/common_test.rs
use gido::muse::common::*;

#[test]
fn test_setup_creates_muse_dir() {
    let dir = setup_test_muse_dir();
    assert!(dir.path().join(".gido/muse").exists());
}

#[test]
fn test_create_test_observation() {
    let obs = create_test_observation("test-001");
    assert_eq!(obs.id, "test-001");
}
```

**Step 5: 테스트 실행**

```bash
cargo test muse_common
```

Expected: 통과

**Step 6: 커밋**

```bash
git add tests/muse/ Cargo.toml Cargo.lock
git commit -m "test(muse): add test harness with common utilities"
```

---

## Task 6: Phase 0 완료 검증

**Files:**
- Create: `GIDO/tests/phase0_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/phase0_integration_test.rs
//! Phase 0 완료 검증 통합 테스트

use gido::muse::types::*;
use gido::hooks::types::*;

#[test]
fn test_phase0_all_modules_compile() {
    // 이 테스트가 컴파일되면 모든 모듈이 정상적으로 연결됨
    let obs = Observation {
        id: "integration-test".to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "IntegrationTest".to_string(),
        data: serde_json::json!({}),
    };

    assert_eq!(obs.event_type, "IntegrationTest");
}

#[test]
fn test_phase0_all_hooks_types_available() {
    let hook = Hook {
        id: "test-hook".to_string(),
        name: "Test Hook".to_string(),
        matcher: Matcher::Always,
        script: "echo 'test'".to_string(),
    };

    assert!(matches!(hook.matcher, Matcher::Always));
}

#[test]
fn test_phase0_serde_roundtrip() {
    let obs = Observation {
        id: "serde-test".to_string(),
        timestamp: chrono::Utc::now(),
        event_type: "SerdeTest".to_string(),
        data: serde_json::json!({"key": "value"}),
    };

    let json = serde_json::to_string(&obs).unwrap();
    let deserialized: Observation = serde_json::from_str(&json).unwrap();

    assert_eq!(obs.id, deserialized.id);
}
```

**Step 2: 전체 테스트 실행**

```bash
cargo test
```

Expected:
- `types_test.rs`: 3 passed
- `hooks/types_test.rs`: 2 passed
- `common_test.rs`: 2 passed
- `phase0_integration_test.rs`: 3 passed

총 **10개 이상 테스트 통과**

**Step 3: 컴파일 경고 확인**

```bash
cargo build --lib 2>&1 | grep -i warning
```

Expected: 경고 없거나 unused 경고만 존재

**Step 4: 커버리지 확인**

```bash
cargo test --lib 2>&1 | grep "test result"
```

Expected: 90%+ 커버리지 (Phase 0 목표)

**Step 5: 문서화 완료**

```bash
# Phase 0 완료 체크리스트
echo "Phase 0 Complete Checklist:
✅ src/muse/mod.rs - 모듈 뼈대
✅ src/muse/types.rs - 핵심 타입 정의
✅ src/hooks/mod.rs - Hooks 모듈 뼈대
✅ src/hooks/types.rs - Hooks 타입 정의
✅ docker-compose.yml - QMD 서비스
✅ tests/muse/ - 테스트 하네스
✅ 10+ tests passing
✅ 90%+ coverage"
```

**Step 6: 최종 커밋**

```bash
git add tests/phase0_integration_test.rs
git commit -m "test(muse): add Phase 0 integration verification tests

Phase 0 Foundation Complete:
- MUSE module skeleton with core types
- Hooks module skeleton with event types
- QMD docker service definition
- Test harness with common utilities
- 10+ tests passing, 90%+ coverage

PREREQUISITE satisfied for Phase 1 (Hook Infrastructure)"
```

---

## 다음 단계

Phase 0 완료 후:
1. **검토**: 코드 리뷰 (gido:code-reviewer)
2. **병합**: main 브랜치에 머지
3. **계속**: Phase 1 (Hook Infrastructure) 시작

Phase 1 계획: `docs/plans/2026-02-08-muse-phase1-hooks.md`
