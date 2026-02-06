# GIDO CLI ↔ Commands 연계 구조

## 문제 정의

현재 GIDO에는 **3계층**의 명령 체계가 있지만 서로 연계가 명확하지 않습니다:

1. **Rust CLI** (`gido spec new`) - 사용자 직접 실행
2. **Claude Code Commands** (`/gido:spec-new`) - Claude Code에서 호출
3. **Skills** (`gido skills/*.md`) - 재사용 가능한 프롬프트

이 세 계층 간의 연계가 부족합니다.

## 현재 상태

### 1. Rust CLI (main.rs)

```rust
// 30개가 넘는 하드코딩된 명령어
enum Commands {
    Spec { action: SpecAction },
    Amen(AmenArgs),
    Compliance { action: ComplianceAction },
    Quality { action: QualityAction },
    // ... 30개+
}
```

### 2. Claude Code Commands (plugins/gido/commands/)

```markdown
<!-- .gido/plugins/gido/commands/spec.md -->
/gido:spec-new 새 스펙 생성
/gido:spec-validate 스펙 검증
```

### 3. Skills (plugins/gido/skills/)

```markdown
<!-- .gido/plugins/gido/skills/spec.md -->
스펙 관련 스킬 프롬프트
```

## 문제점

| 문제 | 설명 |
|------|------|
| **중복** | CLI와 Commands에 동일한 로직이 중복 |
| **불일치** | CLI `gido amen` vs Command `/gido:spec-new` |
| **연동 없음** | CLI 실행이 Command를 호출하지 않음 |
| **스킬 분리** | Command가 Skill을 활용하지 않음 |

## 제안: 3계층 통합 구조

```
┌─────────────────────────────────────────────────────────────┐
│                      사용자 인터페이스                       │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐ │
│  │  Rust CLI    │    │   Claude    │    │    Web       │ │
│  │  gido spec   │    │   Code       │    │   Dashboard  │ │
│  │      new     │    │ /gido:spec-  │    │   UI Button   │ │
│  └──────┬───────┘    └──────┬───────┘    └──────┬───────┘ │
│         │                    │                    │         │
│         └────────────────────┼────────────────────┘         │
│                              │                              │
│                    ┌─────────▼──────────┐                   │
│                    │   Command Layer   │                   │
│                    │  (공통 인터페이스) │                   │
│                    └─────────┬──────────┘                   │
│                              │                              │
│                    ┌─────────▼──────────┐                   │
│                    │   Service Layer   │                   │
│                    │  (비즈니스 로직)   │                   │
│                    └─────────┬──────────┘                   │
│                              │                              │
│                    ┌─────────▼──────────┐                   │
│                    │   Skill Layer     │                   │
│                    │  (재사용 프롬프트)  │                   │
│                    └───────────────────┘                   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## 통합 방안

### 1. 명령어 명명 규칙 통일

| 유형 | CLI | Command | 스킬 |
|------|-----|---------|------|
| 스펙 생성 | `gido spec new` | `/gido:spec-new` | `gido:spec:new` |
| 스펙 검증 | `gido spec validate` | `/gido:spec-validate` | `gido:spec:validate` |
| 코드 생성 | `gido code generate` | `/gido:code-generate` | `gido:code:generate` |
| 품질 검사 | `gido check quality` | `/gido:check-quality` | `gido:check:quality` |

**규칙**: `{카테고리}:{action}` 형식으로 통일

### 2. Command → Service → Skill 구조

```rust
// src/services/spec_service.rs
pub struct SpecService;

impl SpecService {
    pub fn new_spec(name: &str) -> Result<Spec> {
        // 1. 스킬 로드
        let skill = SkillLoader::load("gido:spec:new")?;

        // 2. 스킬 프롬프트 실행
        let prompt = skill.render_prompt(&[("name", name)])?;

        // 3. LLM 호출
        let result = LlmClient::execute(&prompt)?;

        // 4. 결과 파싱
        Ok(result)
    }
}
```

### 3. CLI가 Command 호출

```rust
// main.rs - CLI는 Service만 호출
Commands::Spec { action: SpecAction::New { name } } => {
    // Service Layer 호출
    let service = SpecService::new();
    service.new_spec(&name)?;
}

// Command와 CLI가 같은 Service 사용
// /gido:spec-new도 동일한 SpecService::new_spec() 호출
```

### 4. Command가 Skill 활용

```markdown
<!-- .gido/commands/spec-new.md -->
---
skill: gido:spec:new
service: SpecService.new_spec
---

## /gido:spec-new

스펙을 생성합니다.

### 사용법
/gido:spec-new <name>

### 스킬 매개변수
- name: 스펙 이름
```

```markdown
<!-- .gido/skills/spec/new.md -->
---
id: gido:spec:new
name: 스펙 생성
version: 1.0.0
---

## 스펙 생성 스킬

EARS + RFC 2119 형식으로 스펙을 생성합니다.

### 변수
- {{name}}: 스펙 이름

### 템플릿
```markdown
---
spec_id: "{{name}}"
version: "1.0.0"
tier: "mvp"
status: "draft"
---

✅ **[G-SFR-{{name}}-001]** MVP
WHEN 사용자가 로그인을 시도하면, 시스템은 **MUST** ...
```
```

## 디렉토리 구조

```
GIDO/
├── src/
│   ├── services/                 # NEW: Service Layer
│   │   ├── mod.rs
│   │   ├── spec_service.rs       # 스펙 관련 로직
│   │   ├── code_service.rs       # 코드 생성 로직
│   │   ├── check_service.rs      # 검사 로직
│   │   ├── analyze_service.rs    # 분석 로직
│   │   └── workflow_service.rs   # 워크플로우 로직
│   ├── commands/                 # CLI (입력만 담당)
│   │   ├── mod.rs
│   │   ├── spec.rs
│   │   ├── code.rs
│   │   ├── check.rs
│   │   └── ...
│   └── main.rs
├── .gido/
│   ├── commands/                 # Command 정의 (CLI ↔ Web 공용)
│   │   ├── spec/
│   │   │   ├── new.md
│   │   │   ├── validate.md
│   │   │   └── status.md
│   │   ├── code/
│   │   │   ├── generate.md
│   │   │   ├── review.md
│   │   │   └── fix.md
│   │   ├── check/
│   │   │   ├── compliance.md
│   │   │   ├── quality.md
│   │   │   └── security.md
│   │   └── ...
│   └── skills/                   # Skill 템플릿
│       ├── spec/
│       │   ├── new.md
│       │   ├── validate.md
│       │   └── ...
│       ├── code/
│       │   ├── generate.md
│       │   ├── review.md
│       │   └── ...
│       └── ...
└── web/src/
    └── api/                      # Web API (Service 호출)
        ├── spec.ts
        ├── code.ts
        └── ...
```

## Command → Service → Skill 매핑

| Command | Service | Skill | 설명 |
|---------|---------|-------|------|
| `/gido:spec-new` | `SpecService::new_spec()` | `gido:spec:new` | 스펙 생성 |
| `/gido:spec-validate` | `SpecService::validate()` | `gido:spec:validate` | 스펙 검증 |
| `/gido:code-generate` | `CodeService::generate()` | `gido:code:generate` | 코드 생성 |
| `/gido:check-quality` | `CheckService::quality()` | `gido:check:quality` | 품질 검사 |
| `/gido:analyze-gap` | `AnalyzeService::gap()` | `gido:analyze:gap` | 갭 분석 |
| `/gido:workflow-plan` | `WorkflowService::plan()` | `gido:workflow:plan` | 계획 수립 |

## 구현 순서

### Phase 1: Service Layer 생성 (1주)

1. `src/services/mod.rs`
2. `src/services/spec_service.rs`
3. `src/services/code_service.rs`
4. `src/services/check_service.rs`

### Phase 2: CLI 리팩터링 (1주)

1. CLI가 Service만 호출하도록 수정
2. 기존 로직을 Service로 이동

### Phase 3: Command 정의 (1주)

1. `.gido/commands/` 디렉토리 구조
2. 각 Command가 Service를 호출하도록 정의

### Phase 4: Skill 템플릿 (1주)

1. `.gido/skills/` 디렉토리 구조
2. Skill → Service 연결

## 예시: spec-new 통합 흐름

```
사용자가 스펙 생성 요청

1. CLI:      gido spec new user-auth
   └─> SpecService::new_spec("user-auth")

2. Command:  /gido:spec-new user-auth
   └─> SpecService::new_spec("user-auth")

3. Web:      POST /api/specs (웹 대시보드)
   └─> SpecService::new_spec("user-auth")

4. Skill:    gido:spec:new (템플릿 제공)
   └─> SpecService가 스킬 로드 후 사용

결과: 모든 경로가 동일한 Service → Skill 사용
```

## CLI ↔ Command 매핑 표

| CLI | Command | Service | Skill |
|-----|---------|---------|-------|
| `gido spec new` | `/gido:spec-new` | `SpecService::new_spec()` | `gido:spec:new` |
| `gido spec validate` | `/gido:spec-validate` | `SpecService::validate()` | `gido:spec:validate` |
| `gido spec status` | `/gido:spec-status` | `SpecService::status()` | `gido:spec:status` |
| `gido spec list` | `/gido:spec-list` | `SpecService::list()` | `gido:spec:list` |
| `gido spec export` | `/gido:spec-export` | `SpecService::export()` | `gido:spec:export` |
| `gido code generate` | `/gido:code-generate` | `CodeService::generate()` | `gido:code:generate` |
| `gido code review` | `/gido:code-review` | `CodeService::review()` | `gido:code:review` |
| `gido code fix` | `/gido:code-fix` | `CodeService::fix()` | `gido:code:fix` |
| `gido code quality` | `/gido:code-quality` | `CodeService::quality()` | `gido:code:quality` |
| `gido check compliance` | `/gido:check-compliance` | `CheckService::compliance()` | `gido:check:compliance` |
| `gido check quality` | `/gido:check-quality` | `CheckService::quality()` | `gido:check:quality` |
| `gido check security` | `/gido:check-security` | `CheckService::security()` | `gido:check:security` |
| `gido check all` | `/gido:check-all` | `CheckService::all()` | `gido:check:all` |
| `gido analyze gap` | `/gido:analyze-gap` | `AnalyzeService::gap()` | `gido:analyze:gap` |
| `gido analyze impact` | `/gido:analyze-impact` | `AnalyzeService::impact()` | `gido:analyze:impact` |
| `gido analyze sync` | `/gido:analyze-sync` | `AnalyzeService::sync()` | `gido:analyze:sync` |
| `gido analyze diff` | `/gido:analyze-diff` | `AnalyzeService::diff()` | `gido:analyze:diff` |
| `gido analyze mapping` | `/gido:analyze-mapping` | `AnalyzeService::mapping()` | `gido:analyze:mapping` |
| `gido analyze reverse` | `/gido:analyze-reverse` | `AnalyzeService::reverse()` | `gido:analyze:reverse` |
| `gido reverse scan` | `/gido:reverse-scan` | `ReverseService::scan()` | `gido:reverse:scan` |
| `gido reverse extract` | `/gido:reverse-extract` | `ReverseService::extract()` | `gido:reverse:extract` |
| `gido reverse create` | `/gido:reverse-create` | `ReverseService::create()` | `gido:reverse:create` |
| `gido workflow start` | `/gido:workflow-start` | `WorkflowService::start()` | `gido:workflow:start` |
| `gido workflow plan` | `/gido:workflow-plan` | `WorkflowService::plan()` | `gido:workflow:plan` |
| `gido workflow execute` | `/gido:workflow-execute` | `WorkflowService::execute()` | `gido:workflow:execute` |
| `gido workflow status` | `/gido:workflow-status` | `WorkflowService::status()` | `gido:workflow:status` |
| `gido project init` | `/gido:project-init` | `ProjectService::init()` | `gido:project:init` |
| `gido project status` | `/gido:project-status` | `ProjectService::status()` | `gido:project:status` |
| `gido chobo new` | `/gido:chobo-new` | `ChoboService::new()` | `gido:chobo:new` |
| `gido chobo next` | `/gido:chobo-next` | `ChoboService::next()` | `gido:chobo:next` |
| `gido tools web` | `/gido:tools-web` | `ToolsService::web()` | `gido:tools:web` |
| `gido search` | `/gido:search` | `UtilService::search()` | `gido:util:search` |
| `gido list` | `/gido:list` | `UtilService::list()` | `gido:util:list` |
| `gido export` | `/gido:export` | `UtilService::export()` | `gido:util:export` |
| `gido watch` | `/gido:watch` | `UtilService::watch()` | `gido:util:watch` |
