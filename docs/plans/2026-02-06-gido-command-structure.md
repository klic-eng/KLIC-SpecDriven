# GIDO 명령어 구조 통합 계획

## 개요

GIDO의 명령어 체계를 3가지 관점에서 정리합니다:
1. **CLI 구조**: 사용자가 입력하는 명령어 (`gido spec new`)
2. **Commands 연계**: Claude Code Commands (`/gido:spec-new`)
3. **3계층 통합**: CLI → Command → Service → Skill

## 명령어 카테고리 (9개)

```
gido                          # 웹 대시보드 (기본)

# 0. Chobo - 초보자용 PDCA (비개발자/PM/기획자용)
gido chobo new <name>        # 새 프로젝트 (5단계 PDCA)
gido chobo next <name>       # 다음 단계 안내
gido chobo guide            # 워크플로우 가이드
gido chobo status <name>     # 상태 확인
gido chobo list             # 프로젝트 목록
gido chobo convert <name>   # 정식 스펙으로 승격
gido chobo archive <name>    # 완료 후 보관

# 1. Spec - 스펙 관리
gido spec new <name>        # 새 스펙 생성
gido spec validate [name]   # 스펙 검증 (EARS + RFC 2119)
gido spec status [name]     # 스펙 상태 확인
gido spec list              # 스펙 목록
gido spec export <fmt>      # 내보내기 (HTML/JSON/CSV)

# 2. Code - 코드 관리
gido code create <spec>     # 스펙→코드 생성 (amen → code create)
gido code analyze <path>    # 코드 분석 (reverse → code analyze)
gido code review [target]   # 코드 리뷰
gido code fix [path]        # 자동 수정
gido code quality <path>    # 품질 검사

# 3. Check - 검사/검증
gido check compliance [f]   # AI 기본법 준수
gido check quality [path]   # 품질 검사
gido check security [path]  # 보안 검사
gido check spec [name]      # 스펙 검증
gido check all              # 전체 검사

# 4. Analyze - 분석
gido analyze gap [spec]     # 갭 분석
gido analyze impact <spec>  # 영향 분석
gido analyze sync [spec]    # 동기화 분석
gido analyze diff [spec]    # 변경 분석
gido analyze mapping        # 매핑 분석
gido analyze reverse        # 코드→스펙 분석 (기존 reverse)

# 4.5. Reverse - 코드→스펙 (완성된 도구 유지)
gido reverse scan           # 스캔
gido reverse extract        # 추출
gido reverse create         # 생성

# 5. Workflow - 워크플로우
gido workflow start         # 워크플로우 시작
gido workflow plan <spec>   # 계획 수립
gido workflow execute <sp>  # 실행 (flow 통합)
gido workflow status        # 상태 확인
gido workflow phase <n>     # 9단계 파이프라인

# 6. Project - 프로젝트 관리
gido project init <name>    # 초기화
gido project status         # 상태 확인
gido project domain         # 도메인 관리
gido project change         # 변경 제안

# 7. Tools - 도구
gido tools web              # 웹 대시보드
gido tools lsp              # LSP 서버
gido tools ci               # CI/CD
gido tools hook             # 훅 관리
gido tools skill            # 스킬 라우터

# 8. Util - 유틸리티
gido search <keyword>       # 검색
gido list specs|all         # 목록
gido export <format>        # 내보내기
gido watch <path>           # 파일 감시
```

## CLI ↔ Command 매핑 (전체)

| CLI | Command | Service | Skill |
|-----|---------|---------|-------|
| **Spec** |
| `gido spec new` | `/gido:spec-new` | `SpecService::new()` | `gido:spec:new` |
| `gido spec validate` | `/gido:spec-validate` | `SpecService::validate()` | `gido:spec:validate` |
| `gido spec status` | `/gido:spec-status` | `SpecService::status()` | `gido:spec:status` |
| `gido spec list` | `/gido:spec-list` | `SpecService::list()` | `gido:spec:list` |
| `gido spec export` | `/gido:spec-export` | `SpecService::export()` | `gido:spec:export` |
| **Code** |
| `gido code create` | `/gido:code-create` | `CodeService::create()` | `gido:code:create` |
| `gido code analyze` | `/gido:code-analyze` | `CodeService::analyze()` | `gido:code:analyze` |
| `gido code review` | `/gido:code-review` | `CodeService::review()` | `gido:code:review` |
| `gido code fix` | `/gido:code-fix` | `CodeService::fix()` | `gido:code:fix` |
| `gido code quality` | `/gido:code-quality` | `CodeService::quality()` | `gido:code:quality` |
| **Check** |
| `gido check compliance` | `/gido:check-compliance` | `CheckService::compliance()` | `gido:check:compliance` |
| `gido check quality` | `/gido:check-quality` | `CheckService::quality()` | `gido:check:quality` |
| `gido check security` | `/gido:check-security` | `CheckService::security()` | `gido:check:security` |
| `gido check spec` | `/gido:check-spec` | `CheckService::spec()` | `gido:check:spec` |
| `gido check all` | `/gido:check-all` | `CheckService::all()` | `gido:check:all` |
| **Analyze** |
| `gido analyze gap` | `/gido:analyze-gap` | `AnalyzeService::gap()` | `gido:analyze:gap` |
| `gido analyze impact` | `/gido:analyze-impact` | `AnalyzeService::impact()` | `gido:analyze:impact` |
| `gido analyze sync` | `/gido:analyze-sync` | `AnalyzeService::sync()` | `gido:analyze:sync` |
| `gido analyze diff` | `/gido:analyze-diff` | `AnalyzeService::diff()` | `gido:analyze:diff` |
| `gido analyze mapping` | `/gido:analyze-mapping` | `AnalyzeService::mapping()` | `gido:analyze:mapping` |
| `gido analyze reverse` | `/gido:analyze-reverse` | `AnalyzeService::reverse()` | `gido:analyze:reverse` |
| **Reverse** |
| `gido reverse scan` | `/gido:reverse-scan` | `ReverseService::scan()` | `gido:reverse:scan` |
| `gido reverse extract` | `/gido:reverse-extract` | `ReverseService::extract()` | `gido:reverse:extract` |
| `gido reverse create` | `/gido:reverse-create` | `ReverseService::create()` | `gido:reverse:create` |
| **Workflow** |
| `gido workflow start` | `/gido:workflow-start` | `WorkflowService::start()` | `gido:workflow:start` |
| `gido workflow plan` | `/gido:workflow-plan` | `WorkflowService::plan()` | `gido:workflow:plan` |
| `gido workflow execute` | `/gido:workflow-execute` | `WorkflowService::execute()` | `gido:workflow:execute` |
| `gido workflow status` | `/gido:workflow-status` | `WorkflowService::status()` | `gido:workflow:status` |
| `gido workflow phase` | `/gido:workflow-phase` | `WorkflowService::phase()` | `gido:workflow:phase` |
| **Project** |
| `gido project init` | `/gido:project-init` | `ProjectService::init()` | `gido:project:init` |
| `gido project status` | `/gido:project-status` | `ProjectService::status()` | `gido:project:status` |
| `gido project domain` | `/gido:project-domain` | `ProjectService::domain()` | `gido:project:domain` |
| `gido project change` | `/gido:project-change` | `ProjectService::change()` | `gido:project:change` |
| **Chobo** |
| `gido chobo new` | `/gido:chobo-new` | `ChoboService::new()` | `gido:chobo:new` |
| `gido chobo next` | `/gido:chobo-next` | `ChoboService::next()` | `gido:chobo:next` |
| `gido chobo guide` | `/gido:chobo-guide` | `ChoboService::guide()` | `gido:chobo:guide` |
| `gido chobo status` | `/gido:chobo-status` | `ChoboService::status()` | `gido:chobo:status` |
| `gido chobo convert` | `/gido:chobo-convert` | `ChoboService::convert()` | `gido:chobo:convert` |
| **Tools** |
| `gido tools web` | `/gido:tools-web` | `ToolsService::web()` | `gido:tools:web` |
| `gido tools lsp` | `/gido:tools-lsp` | `ToolsService::lsp()` | `gido:tools:lsp` |
| `gido tools ci` | `/gido:tools-ci` | `ToolsService::ci()` | `gido:tools:ci` |
| `gido tools hook` | `/gido:tools-hook` | `ToolsService::hook()` | `gido:tools:hook` |
| `gido tools skill` | `/gido:tools-skill` | `ToolsService::skill()` | `gido:tools:skill` |
| **Util** |
| `gido search` | `/gido:search` | `UtilService::search()` | `gido:util:search` |
| `gido list` | `/gido:list` | `UtilService::list()` | `gido:util:list` |
| `gido export` | `/gido:export` | `UtilService::export()` | `gido:util:export` |
| `gido watch` | `/gido:watch` | `UtilService::watch()` | `gido:util:watch` |

## 3계층 통합 구조

```
┌─────────────────────────────────────────────────────────────┐
│                      사용자 인터페이스                       │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐ │
│  │  Rust CLI    │    │  Claude      │    │  Web UI      │ │
│  │  gido code   │    │  Code        │    │  Button      │ │
│  │     create   │    │  /gido:code- │    │              │ │
│  │              │    │     create    │    │              │ │
│  └──────┬───────┘    └──────┬───────┘    └──────┬───────┘ │
│         │                    │                    │         │
│         └────────────────────┼────────────────────┘         │
│                    ┌─────────▼──────────┐                     │
│                    │  Command Layer    │                     │
│                    │  (.gido/commands/) │                     │
│                    └─────────┬──────────┘                     │
│                              │                                 │
│                    ┌─────────▼──────────┐                     │
│                    │  Service Layer    │                     │
│                    │  (src/services/)  │                     │
│                    └─────────┬──────────┘                     │
│                              │                                 │
│                    ┌─────────▼──────────┐                     │
│                    │   Skill Layer     │                     │
│                    │  (.gido/skills/)   │                     │
│                    └───────────────────┘                     │
└─────────────────────────────────────────────────────────────┘
```

## 디렉토리 구조

```
GIDO/
├── src/
│   ├── services/                 # NEW: Service Layer
│   │   ├── mod.rs
│   │   ├── spec_service.rs       # SpecService
│   │   ├── code_service.rs       # CodeService
│   │   ├── check_service.rs      # CheckService
│   │   ├── analyze_service.rs    # AnalyzeService
│   │   ├── workflow_service.rs   # WorkflowService
│   │   ├── project_service.rs    # ProjectService
│   │   ├── chobo_service.rs      # ChoboService
│   │   ├── tools_service.rs      # ToolsService
│   │   └── util_service.rs       # UtilService
│   ├── commands/                 # CLI (입력만)
│   │   ├── mod.rs
│   │   ├── spec.rs
│   │   ├── code.rs
│   │   ├── check.rs
│   │   └── ...
│   └── main.rs
├── .gido/
│   ├── commands/                 # Command 정의
│   │   ├── spec/
│   │   │   ├── new.md
│   │   │   ├── validate.md
│   │   │   └── ...
│   │   ├── code/
│   │   │   ├── create.md          # NEW: amen → create
│   │   │   ├── analyze.md
│   │   │   └── ...
│   │   ├── check/
│   │   ├── analyze/
│   │   ├── workflow/
│   │   ├── project/
│   │   ├── chobo/
│   │   └── tools/
│   └── skills/                   # Skill 템플릿
│       ├── spec/
│       │   ├── new.md
│       │   └── ...
│       ├── code/
│       │   ├── create.md          # NEW
│       │   └── ...
│       ├── check/
│       ├── analyze/
│       ├── workflow/
│       ├── project/
│       ├── chobo/
│       └── tools/
└── web/src/
    └── api/                      # Web API (Service 호출)
        ├── spec.ts
        ├── code.ts
        └── ...
```

## 기존 → 신규 명령어 매핑

| 기존 | 신규 | 변경 사유 |
|------|------|----------|
| `amen` | `code create` | 직관적인 용어 |
| `compliance` | `check compliance` | 카테고리 통합 |
| `quality` | `check quality` | 카테고리 통합 |
| `validate` | `check spec` | 카테고리 통합 |
| `gap` | `analyze gap` | 카테고리 통합 |
| `autofix` | `code fix` | 카테고리 통합 |
| `reverse` | `reverse` + `analyze reverse` | **유지** + analyze 추가 |
| `impact` | `analyze impact` | 카테고리 통합 |
| `watch` | `util watch` | 유틸리티 |
| `ci` | `tools ci` | 도구 카테고리 |
| `lsp` | `tools lsp` | 도구 카테고리 |
| `skill` | `tools skill` | 도구 카테고리 |
| `domain` | `project domain` | 프로젝트 카테고리 |
| `change` | `project change` | 프로젝트 카테고리 |
| `plan` | `workflow plan` | 워크플로우 카테고리 |
| `progress` | `workflow status` | 워크플로우 카테고리 |
| `dev` | `code review` | 코드 카테고리 |
| `fix` | `code fix` | 코드 카테고리 |
| `idea` | `util idea` | 유틸리티 (또는 삭제) |
| `phase` | `workflow phase` | 워크플로우 카테고리 |
| `sync` | `analyze sync` | 분석 카테고리 |
| `diff` | `analyze diff` | 분석 카테고리 |
| `search` | `util search` | 유틸리티 |
| `list` | `util list` | 유틸리티 |
| `export` | `util export` | 유틸리티 |
| `template` | `tools template` | 도구 카테고리 |
| `flow` | `workflow` | 메인 카테고리 |
| `mapping` | `analyze mapping` | 분석 카테고리 |
| `web` | `tools web` | 도구 카테고리 |
| `hook` | `tools hook` | 도구 카테고리 |
| `status` | `project status` | 프로젝트 카테고리 |
| `start` | `workflow start` | 워크플로우 카테고리 |
| `init` | `project init` | 프로젝트 카테고리 |
| `browser` | `tools browser` | 도구 카테고리 |
| `tool` | `tools` | 메인 카테고리 |
| `update` | `tools update` | 도구 카테고리 |
| `changelog` | `util changelog` | 유틸리티 |
| `deps` | `tools deps` | 도구 카테고리 |

## 구현 단계

### Phase 1: Service Layer 생성 (1-2주)

**파일:**
1. `src/services/mod.rs`
2. `src/services/code_service.rs` (가장 중요, `amen` → `code create`)
3. `src/services/spec_service.rs`
4. `src/services/check_service.rs`
5. `src/services/analyze_service.rs`
6. `src/services/workflow_service.rs`
7. `src/services/project_service.rs`
8. `src/services/chobo_service.rs`
9. `src/services/tools_service.rs`
10. `src/services/util_service.rs`

### Phase 2: CLI 리팩터링 (1주)

**작업:**
1. CLI가 Service만 호출하도록 수정
2. 기존 로직을 Service로 이동
3. `amen` → `code create`로 명령어 변경

### Phase 3: Command 정의 (1주)

**작업:**
1. `.gido/commands/` 디렉토리 구조 생성
2. 각 Command가 Service를 호출하도록 정의
3. Command → Service → Skill 연결

### Phase 4: Skill 템플릿 (1주)

**작업:**
1. `.gido/skills/` 디렉토리 구조 생성
2. Skill 템플릿 작성
3. Skill → Service 연결

### Phase 5: Web API 연동 (1주)

**작업:**
1. Web API가 Service 호출하도록 수정
2. REST API ↔ Service 통합

## 핵심 변경: amen → code create

```rust
// 기존
Commands::Amen(args) => handle_amen(args)

// 신규
Commands::Code { action: CodeAction::Create { spec } } => {
    CodeService::create(&spec)?;
}

// Service
impl CodeService {
    pub fn create(spec: &str) -> Result<Code> {
        // 1. 스펙 로드
        let spec_data = SpecService::load(spec)?;

        // 2. 코드 생성
        let code = LlmService::generate_code(&spec_data)?;

        // 3. 파일 저장
        write_code(&code)?;

        Ok(code)
    }
}
```

## 별칭 (Aliases) 지원

```bash
# 자주 사용하는 명령어 단축
gido s new         # gido spec new
gido s val          # gido spec validate
gido c cr           # gido code create
gido c an           # gido code analyze
gido c rev          # gido code review
gido chk all        # gido check all
gido wf ex          # gido workflow execute
gido pj st          # gido project status
```

## 자동 감지 로직

```
입력: gido check quality

1. 인자 없으면? 현재 디렉토리 감지
   ├─ .gido/specs/ 있으면? → 전체 스펙 검사
   ├─ src/ 있으면? → 전체 코드 검사
   └─ 둘 다 있으면? → 스펙 + 코드 + 갭 전체 검사

2. 파일/경로 지정하면?
   ├─ .md 파일 → 스펙 검사
   ├─ .rs/.ts/.js/.py/.go/.java/.c/.cpp → 코드 검사
   └─ 스펙 이름 → 스펙 + 코드 갭 검사

3. 지원 언어
   ├─ C/C++ (.c, .cpp, .h, .hpp)
   ├─ Rust (.rs)
   ├─ Python (.py)
   ├─ TypeScript/JavaScript (.ts, .js, .tsx, .jsx)
   ├─ Go (.go)
   └─ Java (.java)

4. 무슨 검사?
   ├─ 스펙: EARS + RFC 2119 준수
   ├─ 코드: 복잡도, 커버리지, 코딩 규칙
   └─ 갭: 스펙-코드 매칭률
```
