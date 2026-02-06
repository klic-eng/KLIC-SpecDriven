# GIDO 명령어 구조 점진적 마이그레이션 계획 (Option B)

## 개요

기존 20개 명령어를 9개 카테고리로 재구성하는 **점진적 마이그레이션** 계획입니다.

**핵심 원칙**: 기존 명령어는 계속 작동하며, 새 명령어와 병존 후 점진적으로 deprecated 합니다.

---

## 마이그레이션 전략

```
Phase 1 (2주)          Phase 2 (1주)         Phase 3 (1주)         Phase 4 (다음 릴리스)
┌──────────────┐      ┌──────────────┐      ┌──────────────┐      ┌──────────────┐
│ Service Layer │  →   │ Dual CLI     │  →   │ Migration    │  →   │ Cleanup      │
│ 생성 (CLI유지) │      │ 신구 병존     │      │ 테스트/웹     │      │ 구명령제거    │
└──────────────┘      └──────────────┘      └──────────────┘      └──────────────┘
```

---

## Phase 1: Service Layer 생성 (2주)

**목표**: CLI를 변경하지 않고 Service Layer만 도입

### 작업 내용

#### 1.1 서비스 인터페이스 정의

**파일**: `src/services/service_trait.rs` (NEW)

```rust
//! Service Layer 공통 인터페이스

use anyhow::Result;

/// Service 트레이트 - 모든 서비스의 기반 인터페이스
pub trait Service {
    type Input;
    type Output;

    fn execute(&self, input: Self::Input) -> Result<Self::Output>;
}

/// Service 에러 타입
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Spec not found: {0}")]
    SpecNotFound(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("LLM error: {0}")]
    Llm(String),
}
```

#### 1.2 Service 모듈 구조 생성

**파일**: `src/services/mod.rs` (NEW)

```rust
//! Service Layer - 비즈니스 로직 중앙화

mod service_trait;
mod spec_service;
mod code_service;
mod check_service;
mod analyze_service;
mod workflow_service;
mod project_service;
mod chobo_service;
mod tools_service;
mod util_service;
mod reverse_service;

pub use service_trait::{Service, ServiceError};

// Service exports
pub use spec_service::SpecService;
pub use code_service::CodeService;
pub use check_service::CheckService;
pub use analyze_service::AnalyzeService;
pub use workflow_service::WorkflowService;
pub use project_service::ProjectService;
pub use chobo_service::ChoboService;
pub use tools_service::ToolsService;
pub use util_service::UtilService;
pub use reverse_service::ReverseService;
```

#### 1.3 각 Service 구현 (기존 핸들러 로직 이동)

**순서** (기존 코드 의존성 고려):

1. **SpecService** (`src/services/spec_service.rs`)
   - `src/commands/spec/` 로직 이동
   - 메서드: `new()`, `validate()`, `status()`, `list()`, `export()`

2. **CodeService** (`src/services/code_service.rs`)
   - `src/commands/amen/` 로직 이동
   - 메서드: `create(spec)`, `review(path)`, `fix(path)`, `quality(path)`

3. **CheckService** (`src/services/check_service.rs`)
   - `src/commands/compliance/` + `src/commands/quality/` 로직 병합
   - 메서드: `compliance(file)`, `quality(path)`, `security(path)`, `spec(name)`, `all()`

4. **AnalyzeService** (`src/services/analyze_service.rs`)
   - `src/commands/gap.rs` + `src/commands/impact/` 로직 병합
   - 메서드: `gap(spec)`, `impact(spec)`, `sync(spec)`, `diff(spec)`, `mapping()`, `reverse()`

5. **WorkflowService** (`src/services/workflow_service.rs`)
   - `src/commands/plan.rs` + `src/commands/progress.rs` + `src/commands/phase.rs` 병합
   - 메서드: `start()`, `plan(spec)`, `execute(spec)`, `status()`, `phase(n)`

6. **ProjectService** (`src/services/project_service.rs`)
   - `src/commands/init.rs` + `src/commands/status.rs` 병합
   - 메서드: `init(name)`, `status()`, `domain()`, `change()`

7. **ReverseService** (`src/services/reverse_service.rs`)
   - `src/commands/reverse/` 로직 이동 (기존 완성된 도구 유지)
   - 메서드: `scan()`, `extract()`, `create()`

8. **ChoboService** (`src/services/chobo_service.rs`)
   - `src/commands/chobo/` 로직 이동
   - 메서드: `new()`, `next()`, `guide()`, `status()`, `convert()`, `archive()`

9. **ToolsService** (`src/services/tools_service.rs`)
   - `src/commands/tools.rs` + `src/commands/template.rs` 병합
   - 메서드: `web()`, `lsp()`, `ci()`, `hook()`, `skill()`, `template()`

10. **UtilService** (`src/services/util_service.rs`)
    - `src/commands/list.rs` + `src/commands/export.rs` + `src/commands/search.rs` 병합
    - 메서드: `search(keyword)`, `list(target)`, `export(format)`, `watch(path)`

#### 1.4 기존 핸들러 수정 (Service 호출)

**파일**: `src/commands/spec/mod.rs`

```rust
// 기존 코드
use crate::services::SpecService;

pub fn handle_spec_new(name: String) -> Result<(), String> {
    // 기존 로직을 Service로 대체
    let service = SpecService::new();
    service.new(&name).map_err(|e| e.to_string())
}
```

### Phase 1 완료 조건

- [ ] 모든 Service 구현 완료
- [ ] 기존 핸들러가 Service를 호출하도록 수정
- [ ] 기존 CLI 명령어 동일하게 작동
- [ ] 테스트 통과 (`cargo test`)

---

## Phase 2: 듀얼 CLI 명령어 (1주)

**목표**: 새 명령어와 기존 명령어 병존

### 작업 내용

#### 2.1 CLI Enum 확장

**파일**: `src/main.rs`

```rust
use clap::{Parser, Subcommand};

#[derive(Subcommand)]
enum Commands {
    // ===== 새 명령어 (hierarchical) =====
    Spec { action: SpecAction },
    Code { action: CodeAction },
    Check { action: CheckAction },
    Analyze { action: AnalyzeAction },
    Workflow { action: WorkflowAction },
    Project { action: ProjectAction },
    Chobo { action: ChoboAction },
    Tools { action: ToolsAction },
    Util { action: UtilAction },
    Reverse { action: ReverseAction },

    // ===== 레거시 명령어 (deprecated, 기존 코드 유지) =====
    #[deprecated(since = "0.2.0", note = "Use 'gido code create' instead")]
    Amen(AmenArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido check compliance' instead")]
    Compliance { action: ComplianceAction },

    #[deprecated(since = "0.2.0", note = "Use 'gido check quality' instead")]
    Quality { action: QualityAction },

    #[deprecated(since = "0.2.0", note = "Use 'gido check spec' instead")]
    Validate(ValidateArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido analyze gap' instead")]
    Gap(GapArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido code fix' instead")]
    Autofix(AutofixArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido analyze impact' instead")]
    Impact(ImpactArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido util watch' instead")]
    Watch(WatchArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools ci' instead")]
    Ci(CiArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools lsp' instead")]
    Lsp(LspArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools skill' instead")]
    Skill(SkillArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido project domain' instead")]
    Domain(DomainArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido project change' instead")]
    Change(ChangeArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido workflow plan' instead")]
    Plan(PlanArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido workflow status' instead")]
    Progress(ProgressArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido code review' instead")]
    Dev(DevArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido code fix' instead")]
    Fix(FixArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido util idea' instead")]
    Idea(IdeaArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido workflow phase' instead")]
    Phase(PhaseArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido analyze sync' instead")]
    Sync(SyncArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido analyze diff' instead")]
    Diff(DiffArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido util search' instead")]
    Search(SearchArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido util list' instead")]
    List(ListArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido util export' instead")]
    Export(ExportArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools template' instead")]
    Template(TemplateArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido workflow execute' instead")]
    Flow(FlowArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido analyze mapping' instead")]
    Mapping(MappingArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools web' instead")]
    Web(WebArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools hook' instead")]
    Hook(HookArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido project status' instead")]
    Status(StatusArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido workflow start' instead")]
    Start(StartArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido project init' instead")]
    Init(InitArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools browser' instead")]
    Browser(BrowserArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools update' instead")]
    Update(UpdateArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido util changelog' instead")]
    Changelog(ChangelogArgs),

    #[deprecated(since = "0.2.0", note = "Use 'gido tools deps' instead")]
    Deps(DepsArgs),
}

#[derive(Subcommand)]
enum SpecAction {
    New { name: String },
    Validate { name: Option<String> },
    Status { name: Option<String> },
    List,
    Export { format: String },
}

#[derive(Subcommand)]
enum CodeAction {
    Create { spec: String },      // new (amen → code create)
    Analyze { path: String },     // new
    Review { target: Option<String> },
    Fix { path: Option<String> },
    Quality { path: String },
}

// ... 다른 Action enum들
```

#### 2.2 새 명령어 핸들러 구현

**파일**: `src/commands/code/mod.rs` (NEW)

```rust
use crate::services::CodeService;
use clap::Subcommand;

#[derive(Subcommand)]
pub enum CodeAction {
    Create { spec: String },
    Analyze { path: String },
    Review { target: Option<String> },
    Fix { path: Option<String> },
    Quality { path: String },
}

pub fn handle_code(action: CodeAction) -> Result<(), String> {
    let service = CodeService::new();

    match action {
        CodeAction::Create { spec } => {
            println!("🚀 Creating code from spec: {}", spec);
            // deprecated warning
            eprintln!("NOTE: 'gido amen' is deprecated, use 'gido code create'");
            service.create(&spec).map_err(|e| e.to_string())
        }
        CodeAction::Analyze { path } => {
            service.analyze(&path).map_err(|e| e.to_string())
        }
        // ... other actions
    }
}
```

#### 2.3 레거시 명령어에 Deprecation Warning

```rust
Commands::Amen(args) => {
    eprintln!("⚠️  WARNING: 'gido amen' is deprecated. Use 'gido code create' instead.");
    eprintln!("   This will be removed in GIDO 0.3.0\n");
    // 기존 로직 그대로 실행 (CodeService 호출)
    handle_amen(args)
}
```

### Phase 2 완료 조건

- [ ] 새 hierarchical 명령어 작동
- [ ] 기존 명령어 여전히 작동
- [ ] deprecated warning 표시
- [ ] 모든 테스트 통과

---

## Phase 3: 마이그레이션 (1주)

**목표**: 테스트, 웹 API, 플러그인, 문서 업데이트

### 작업 내용

#### 3.1 테스트 파일 업데이트

**파일**: `tests/amen_mapping.rs`

```rust
// 기존
#[test]
fn test_amen_mapping() {
    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.arg("amen").arg("test-spec");

    // ...
}

// 변경
#[test]
fn test_code_create_mapping() {
    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.arg("code").arg("create").arg("test-spec");

    // ...
}

// 호환성 테스트 (레거시 명령어)
#[test]
fn test_legacy_amen_still_works() {
    let mut cmd = Command::cargo_bin("gido").unwrap();
    cmd.arg("amen").arg("test-spec");

    // deprecated warning이 나오지만 작동해야 함
}
```

#### 3.2 Web API 업데이트

**파일**: `src/commands/web/handlers/code.rs`

```rust
// 기존: amen 핸들러가 직접 로직 실행
// 변경: Service Layer 호출

use crate::services::CodeService;

pub async fn create_code_handler(
    State(state): State<AppState>,
    Json(request): Json<CreateCodeRequest>,
) -> Result<Json<CreateCodeResponse>, AppError> {
    let service = CodeService::new();
    let result = service.create(&request.spec)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(CreateCodeResponse { code: result }))
}
```

#### 3.3 플러그인 명령어 파일 업데이트

**기존 파일** → **신규 파일**

| 기존 | 신규 |
|------|------|
| `.gido/plugins/gido/commands/amen.md` | `code-create.md` |
| `.gido/plugins/gido/commands/compliance.md` | `check-compliance.md` |
| `.gido/plugins/gido/commands/quality.md` | `check-quality.md` |
| `.gido/plugins/gido/commands/validate.md` | `check-spec.md` |
| `.gido/plugins/gido/commands/reverse.md` | 유지 + `analyze-reverse.md` |

**새 파일 예시**: `.gido/plugins/gido/commands/code-create.md`

```markdown
---
description: 스펙에서 코드 생성
---

## /gido:code-create

스펙을 기반으로 코드를 생성합니다.

### 사용법
/gido:code-create <spec-name>

### 예시
/gido:code-create user-auth

### 참고
- 이전 명령어: `/gido:amen` (deprecated)
```

#### 3.4 문서 업데이트

**파일**: `CLAUDE.md`

```markdown
## 주요 CLI 명령어

```bash
# 스펙 관리
gido spec new <name>
gido spec validate [name]

# 코드 관리
gido code create <spec>      # (new: amen → code create)
gido code review [target]
gido code fix [path]

# 검사/검증
gido check compliance [file]
gido check quality [path]
gido check security [path]

# 분석
gido analyze gap [spec]
gido analyze reverse         # (new: analyze 카테고리에 추가)
```

### Deprecated 명령어 (0.3.0에서 제거 예정)

| 구 명령어 | 신 명령어 |
|----------|----------|
| `gido amen` | `gido code create` |
| `gido compliance` | `gido check compliance` |
| `gido quality` | `gido check quality` |
```

**파일**: `CHANGELOG.md`

```markdown
## [0.2.0] - 2026-02-XX

### Added
- New hierarchical command structure
- Service Layer for better code organization
- New commands: `gido code`, `gido check`, `gido analyze`, etc.

### Changed
- `amen` → `code create` (backward compatible)
- `compliance` → `check compliance` (backward compatible)
- `quality` → `check quality` (backward compatible)

### Deprecated
- `gido amen` (use `gido code create`)
- `gido compliance` (use `gido check compliance`)
- `gido quality` (use `gido check quality`)
- ... (20개 명령어)
```

### Phase 3 완료 조건

- [ ] 모든 테스트가 새 명령어 사용
- [ ] Web API가 Service Layer 직접 호출
- [ ] 플러그인 명령어 파일 업데이트
- [ ] 문서 업데이트 완료

---

## Phase 4: 정리 (다음 릴리스)

**목표**: deprecated 명령어 제거

### 작업 내용

#### 4.1 릴리스 노트 공지

**제목**: [GIDO 0.2.0] Breaking Changes Ahead - Deprecated Commands

```
GIDO 0.2.0에서 새 명령어 구조가 도입되었습니다.

기존 명령어는 0.3.0까지 계속 작동하지만, 0.3.0에서 제거될 예정입니다.

영향을 받는 명령어:
- gido amen → gido code create
- gido compliance → gido check compliance
- gido quality → gido check quality
...

마이그레이션 가이드: [링크]
```

#### 4.2 0.3.0에서 deprecated 명령어 제거

**파일**: `src/main.rs`

```rust
#[derive(Subcommand)]
enum Commands {
    // ===== 새 명령어만 유지 =====
    Spec { action: SpecAction },
    Code { action: CodeAction },
    Check { action: CheckAction },
    Analyze { action: AnalyzeAction },
    Workflow { action: WorkflowAction },
    Project { action: ProjectAction },
    Chobo { action: ChoboAction },
    Tools { action: ToolsAction },
    Util { action: UtilAction },
    Reverse { action: ReverseAction },

    // ===== 레거시 명령어 제거 =====
    // Amen, Compliance, Quality, etc. 모두 제거
}
```

### Phase 4 완료 조건

- [ ] 0.3.0 릴리스
- [ ] 모든 deprecated 명령어 제거
- [ ] 레거시 테스트 제거

---

## 신규 명령어 구조 최종

```bash
gido
├── spec           # 스펙 관리
├── code           # 코드 관리 (amen → code create)
├── check          # 검사/검증
├── analyze        # 분석 (reverse 포함)
├── workflow       # 워크플로우
├── project        # 프로젝트
├── chobo          # 초보자용 PDCA
├── tools          # 도구
├── util           # 유틸리티
└── reverse        # 코드→스펙 (독립 유지)
```

---

## 변경 영향 요약

| 카테고리 | Phase 1 | Phase 2 | Phase 3 | Phase 4 |
|----------|---------|---------|---------|---------|
| Service Layer | ✅ 생성 | 유지 | 유지 | 유지 |
| CLI (신규) | - | ✅ 추가 | 유지 | 유지 |
| CLI (레거시) | 유지 | ⚠️ deprecated | 유지 | ❌ 제거 |
| 테스트 | 유지 | 유지 | ✅ 업데이트 | 유지 |
| Web API | 유지 | 유지 | ✅ 업데이트 | 유지 |
| 플러그인 | 유지 | 유지 | ✅ 업데이트 | 유지 |
| 문서 | 유지 | ✅ 업데이트 | 유지 | 유지 |

---

## 일정

| Phase | 기간 | 완료일 |
|-------|------|--------|
| Phase 1 | 2주 | D+14 |
| Phase 2 | 1주 | D+21 |
| Phase 3 | 1주 | D+28 |
| Phase 4 | 다음 릴리스 | 0.3.0 |

---

## 검증 체크리스트

### Phase 1
- [ ] `src/services/` 디렉토리 생성
- [ ] 모든 Service 구현
- [ ] 기존 핸들러가 Service 호출
- [ ] `cargo test` 통과
- [ ] 기존 CLI 명령어 작동 확인

### Phase 2
- [ ] 새 hierarchical 명령어 작동
- [ ] deprecated warning 표시
- [ ] `cargo test` 통과
- [ ] 새 명령어 + 기존 명령어 모두 작동

### Phase 3
- [ ] 테스트 파일 업데이트
- [ ] Web API 업데이트
- [ ] 플러그인 파일 업데이트
- [ ] 문서 업데이트
- [ ] CHANGELOG 작성

### Phase 4
- [ ] 0.3.0 릴리스 노트
- [ ] deprecated 명령어 제거
- [ ] 레거시 테스트 제거
