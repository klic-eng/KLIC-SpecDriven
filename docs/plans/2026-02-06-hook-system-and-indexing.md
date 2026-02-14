# GIDO 전체 훅(Hook) 시스템 구현 계획

## Context

사용자가 제안한 포괄적인 훅 흐름도를 GIDO에 구현하기 위한 계획입니다. 현재 GIDO는 기본적인 4가지 이벤트(session-start, post-write, pre-tool, stop)만 지원하며, Claude Code의 everything-claude-code 서브모듈을 참고하여 확장합니다.

### 현재 상태

**구현된 기능 (`src/commands/hook.rs`):**
- ✅ 4가지 이벤트 지원
  - `session-start`: 프로젝트 레벨 감지, PDCA 단계 확인, 스펙 목록 표시
  - `post-write`: 작업 크기 분류, TDD 가이드라인 제공
  - `pre-tool`: `.env` 파일 보호, 보안 파일 차단
  - `stop`: 세션 요약, 다음 단계 제안
- ✅ JSON stdin/stdout 프로토콜
- ✅ 내장 로직 (Rust 코드로 직접 구현)
- ✅ 테스트 코드 (5개 테스트)

**구현되지 않은 기능 (추가 예정):**
- ❌ 스크립트 기반 훅 실행 (Node.js, Python, Shell)
- ❌ Matcher 기반 조건부 실행 (`tool == "Write" && file matches "\\.rs$"`)
- ❌ 훅 레지스트리 (`.gido/hooks/hooks.json` 저장소)
- ❌ 웹 API (`/api/hooks/*`)
- ❌ 확장 이벤트 (UserPromptSubmit, SubagentStart, PostToolUseFailure 등)
- ❌ 인덱싱 자동화 (qmd 연동)
- ❌ 훅 관리 CLI (`gido hooks list`, `gido hooks add` 등)

### 레퍼런스 (everything-claude-code)
- 이벤트: PreToolUse, PostToolUse, PreCompact, SessionStart, SessionEnd, Stop, Notification, SubagentStop
- Matcher 문법: `tool == "Bash" && tool_input.command matches "npm.*"`
- Async 훅 with timeout, Node.js 스크립트 지원

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                         Hook System Architecture                    │
├─────────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐      ┌──────────────┐      ┌──────────────┐     │
│  │   CLI Layer  │      │   Web Layer  │      │  Script Layer│     │
│  │ gido hooks   │      │ /api/hooks/* │      │ Node.js/Py   │     │
│  │ trigger/list │      │ Axum Router │      │ exec hooks   │     │
│  └──────┬───────┘      └──────┬───────┘      └──────┬───────┘     │
│         └─────────────────────┴──────────────────────┘             │
│                    ┌─────────▼──────────┐                          │
│                    │  Hook Registry     │                          │
│                    └─────────┬──────────┘                          │
│  ┌──────────────┐    ┌───────▼───────┐   ┌───────────────┐       │
│  │ Event Types │    │ Hook Matchers │   │  Hook Runner  │       │
│  │ 10+ types   │    │ Conditional   │   │ Async/Timeout │       │
│  └─────────────┘    │ Execution     │   │ Error Handling│       │
│                     └───────────────┘   └───────────────┘       │
├─────────────────────────────────────────────────────────────────────┤
│ Config: .gido/hooks/hooks.json + hooks.toml                         │
└─────────────────────────────────────────────────────────────────────┘
```

## File Structure

```
GIDO/
├── src/
│   ├── hooks/                    # NEW: Core hook system
│   │   ├── mod.rs                # Public exports
│   │   ├── registry.rs           # HookRegistry
│   │   ├── types.rs              # Event, Hook, Matcher types
│   │   ├── matcher.rs            # Matcher parsing/evaluation
│   │   ├── runner.rs             # Hook execution engine
│   │   ├── script.rs             # Script-based execution
│   │   ├── indexing.rs           # Indexing automation (qmd, optional)
│   │   └── config.rs             # Configuration loading
│   ├── commands/
│   │   ├── hook.rs               # MODIFY: Extend events
│   │   ├── hooks.rs              # NEW: Hook management CLI
│   │   ├── indexing.rs           # NEW: Indexing CLI commands (optional)
│   │   └── web/
│   │       ├── mod.rs            # MODIFY: Add hook routes
│   │       └── handlers/
│   │           └── hooks.rs      # NEW: Hook API handlers
│   └── lib.rs                    # MODIFY: Export hooks
├── web/src/
│   ├── pages/Hooks.tsx           # NEW: Hook management UI
│   ├── api/hooks.ts              # NEW: Hook API client
│   └── components/hooks/         # NEW: Hook components
├── .gido/hooks/
│   ├── hooks.json                # Hook definitions
│   ├── hooks.toml                # Hook settings
│   └── scripts/                  # User hook scripts
├── .gido/indexing/               # OPTIONAL: qmd integration
│   ├── cache.json                # File hash cache
│   └── INDEX.md                  # Auto-generated index (git-ignored)
└── tests/hooks_integration.rs    # Hook system tests
```

## Event Types

### Reference Events (everything-claude-code 호환)

| Event | Description | Source |
|-------|-------------|--------|
| SessionStart | 세션 시작 | Reference |
| SessionEnd | 세션 종료 | Reference |
| PreToolUse | 도구 실행 전 | Reference |
| PostToolUse | 도구 실행 후 | Reference |
| PreCompact | 컨텍스트 압축 전 | Reference |
| Stop | 세션 중지 | Reference (GIDO 기존 지원) |
| Notification | 알림 수신 | Reference |
| SubagentStop | 서브에이전트 종료 | Reference |

### GIDO Extended Events

| Event | Description | Example Use Cases* |
|-------|-------------|-------------------|
| UserPromptSubmit | 사용자 입력 전 | todo-enforcer, plan-mode-analyzer, keyword-detector |
| SubagentStart | 서브에이전트 시작 | context-injector |
| PostToolUseFailure | 도구 실패 후 | error-analyzer, retry-handler |

> * Example Use Cases는 예시 이름이며, 실제 구현 시 사용자 정의 훅으로 생성

### GIDO 기존 지원 이벤트 (역호환)

| Event | Status | 설명 |
|-------|--------|------|
| session-start | ✅ 기존 | `gido hooks trigger session-start` |
| pre-tool | ✅ 기존 | `gido hooks trigger pre-tool` |
| post-write | ✅ 기존 | `gido hooks trigger post-write` |
| stop | ✅ 기존 | `gido hooks trigger stop` |

## Implementation Phases

### Phase 1: Core Hook System (1-2주)

**Files to Create/Modify:**
1. `src/hooks/types.rs` - HookEvent enum, Hook, HookMatcher structs
2. `src/hooks/registry.rs` - HookRegistry with JSON persistence
3. `src/hooks/runner.rs` - HookRunner with async/timeout
4. `src/hooks/matcher.rs` - Matcher parsing/evaluation
5. `src/commands/hook.rs` - Extend with new events
6. `src/lib.rs` - Export hooks module

**Key Tasks:**
- Define all 10+ event types (8 reference + 2+ extended)
- Implement registry with `.gido/hooks/hooks.json` persistence
- Add sequential/parallel execution modes
- Backward compatible with existing `gido hook` commands

### Phase 2: Script-Based Hooks (1주)

**Files:**
1. `src/hooks/script.rs` - Script execution framework
2. `.gido/hooks/scripts/` - Built-in hook implementations

**Key Tasks:**
- Execute Node.js, Python, Shell scripts
- Pass event data via stdin (JSON)
- Environment variables (GIDO_EVENT_TYPE, GIDO_HOOK_ID)
- Timeout handling

## GIDO 기존 검사 도구와 훅 연계

### 현재 구현된 검사 도구

| 모듈 | 파일 | 기능 | CLI 명령 |
|------|------|------|----------|
| **Compliance** | `compliance/pii_filter.rs` | 개인정보 필터링 | `gido compliance check` |
| | `compliance/bias_filter.rs` | 편향성 필터링 | `gido compliance check` |
| | `compliance/deepfake.rs` | 딥페이크 검출 | `gido compliance check` |
| | `compliance/risk_assessment.rs` | 위험도 평가 | `gido compliance check` |
| | `compliance/constitution.rs` | 헌법 준수 검사 | `gido constitution` |
| **Code Quality** | `code_quality/rules.rs` | 품질 규칙 검사 | `gido quality check` |
| | `code_quality/metrics.rs` | TRUST 점수 계산 | `gido quality report` |
| **Spec** | `commands/validate.rs` | EARS+RFC 검증 | `gido spec validate` |
| | `commands/gap.rs` | 스펙-코드 갭 분석 | `gido gap analyze` |
| | `commands/autofix.rs` | LLM 자동 수정 | `gido autofix fix` |
| **Mapping** | `mapping/` | 스펙-코드 매핑 | `gido mapping sync` |

### 훅 연계 방안

```bash
# 훅에서 기존 검사 도구 호출 예시

# PostToolUse 훅 → 코드 품질 검사
.gido/hooks/scripts/post-quality-check.sh:
    gido quality check --file "$FILE_PATH"
    gido compliance check --file "$FILE_PATH"

# PreToolUse 훅 → 스펙 검증
.gido/hooks/scripts/pre-spec-validator.sh:
    gido spec validate --strict

# Stop 훅 → 갭 분석 + 헌법 준수
.gido/hooks/scripts/session-summary.sh:
    gido gap analyze --all
    gido constitution check
```

### 내장 훅에서 기존 도구 사용

| Hook 파일 | 이벤트 | 호출할 GIDO 명령 |
|----------|--------|------------------|
| `security-scanner.sh` | PostToolUse | `gido compliance check --file "$FILE"` |
| `post-edit-validator.sh` | PostToolUse | `gido spec validate --file "$FILE"` |
| `constitution-checker.sh` | Stop | `gido constitution check` |
| `quality-reporter.sh` | Stop | `gido quality report` |
| `gap-analyzer.sh` | PostWrite | `gido gap analyze --spec "$SPEC_NAME"` |

### Rust 코드에서 직접 호출 (내장 훅)

```rust
// src/hooks/runner.rs - 훅 실행기
impl HookRunner {
    pub fn run_hook(&self, event: HookEvent, ctx: &Context) -> HookResult {
        // 내장 훅인지 확인
        if let Some(builtin) = self.builtin_hooks.get(&event) {
            return match builtin {
                BuiltinHook::ComplianceCheck => {
                    // 기존 compliance 모듈 직접 호출
                    crate::compliance::check_file(&ctx.file_path)
                }
                BuiltinHook::QualityCheck => {
                    // 기존 code_quality 모듈 직접 호출
                    crate::code_quality::check_rules(&ctx.file_path)
                }
                BuiltinHook::SpecValidate => {
                    // 기존 validate 모듈 직접 호출
                    crate::commands::validate::run(&ctx.spec_name)
                }
                _ => HookResult::Continue,
            };
        }

        // 사용자 정의 스크립트 훅 실행
        self.run_script_hook(event, ctx)
    }
}
```

### 연계 아키텍처

```
┌─────────────────────────────────────────────────────────────┐
│                    Hook System Integration                  │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  Event Trigger                                               │
│       │                                                      │
│       ▼                                                      │
│  ┌──────────────────┐                                       │
│  │  Hook Runner     │                                       │
│  └────────┬─────────┘                                       │
│           │                                                  │
│           ├───► Builtin Hook ──► Rust Module (직접 호출)    │
│           │       │               │                         │
│           │       │               ├──► compliance::check()  │
│           │       │               ├──► code_quality::check()│
│           │       │               ├──► validate::run()      │
│           │       │               └──► gap::analyze()       │
│           │       │                                         │
│           │       └───► Script Hook ──► Shell Command       │
│           │                   │                             │
│           │                   └──► `gido compliance check` │
│           │                   └──► `gido quality check`    │
│           │                   └──► `gido spec validate`   │
│           │                                                 │
│           ▼                                                 │
│    Hook Output (JSON)                                       │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

**Built-in Hooks to Implement:**

| Hook 파일 | 이벤트 | 역할 | 구현 내용 |
|----------|--------|------|----------|
| `todo-enforcer.sh` | UserPromptSubmit | TODO 확인 | 작업 완료 전 새 작업 방지 |
| `plan-mode-analyzer.sh` | UserPromptSubmit | 계획 모드 감지 | 복잡한 작업 시 Plan Mode 진입 제안 |
| `keyword-detector.sh` | UserPromptSubmit | 키워드 추출 | 컨텍스트에 관련 키워드 자생성 |
| `context-injector.sh` | SubagentStart | 컨텍스트 주입 | 서브에이전트에 프로젝트 컨텍스트 전달 |
| `error-analyzer.sh` | PostToolUseFailure | 에러 분석 | 실패 원인 파악 및 해결책 제안 |
| `retry-handler.sh` | PostToolUseFailure | 재시도 처리 | 일시적 오류 시 자동 재시도 |
| `security-scanner.sh` | PostToolUse | 보안 검사 | 시크릿 노출, 취약 함수 검사 |
| `post-edit-validator.sh` | PostToolUse | 편집 검증 | EARS/RFC 준수 여부 확인 |
| `pre-commit-checker.sh` | PreToolUse | 커밋 전 검사 | 커밋 메시지, 변경사항 검토 |
| `auto-cleanup.sh` | Stop | 정리 | 임시 파일, 세션 데이터 정리 |

**Hook Script Examples:**

```bash
# .gido/hooks/scripts/todo-enforcer.sh
#!/bin/bash
# UserPromptSubmit 시 TODO 확인

INPUT=$(cat)
PROMPT=$(echo "$INPUT" | jq -r '.prompt')

# TODO 목록 확인
TODOS=$(gido todo list 2>/dev/null | jq '.pending | length')

if [ "$TODOS" -gt 0 ]; then
    cat <<EOF
{
  "action": "warn",
  "message": "⚠️ $TODOS개 미완료 TODO가 있습니다. 계속 진행하시겠습니까?",
  "suggestions": ["gido todo status", "gido todo complete <id>"]
}
EOF
fi
```

```bash
# .gido/hooks/scripts/security-scanner.sh
#!/bin/bash
# PostToolUse 후 보안 검사

INPUT=$(cat)
TOOL=$(echo "$INPUT" | jq -r '.tool')
FILE=$(echo "$INPUT" | jq -r '.tool_input.file_path // empty')

if [ "$TOOL" = "Write" ] && [ -n "$FILE" ]; then
    # 시크릿 패턴 검사
    if grep -qiE "(api[_-]?key|secret|password|token)" "$FILE" 2>/dev/null; then
        cat <<EOF
{
  "action": "warn",
  "message": "⚠️ 보안 민감 단어 발견: $FILE",
  "suggestions": ["시크릿을 환경 변수로 이동", ".env.example 추가 확인"]
}
EOF
    fi
fi
```

```bash
# .gido/hooks/scripts/plan-mode-analyzer.sh
#!/bin/bash
# UserPromptSubmit 복잡도 분석

INPUT=$(cat)
PROMPT=$(echo "$INPUT" | jq -r '.prompt')

# 복잡도 키워드 감지
COMPLEX_KEYWORDS=("시스템" "아키텍처" "설계" "구현" "리팩토링")
SCORE=0

for keyword in "${COMPLEX_KEYWORDS[@]}"; do
    if echo "$PROMPT" | grep -qi "$keyword"; then
        ((SCORE++))
    fi
done

if [ "$SCORE" -ge 2 ]; then
    cat <<EOF
{
  "action": "suggest",
  "message": "이 작업은 복잡도가 높습니다. Plan Mode를 진입하시겠습니까?",
  "suggestions": ["/plan 작업-계획-세우기"]
}
EOF
fi
```

### Phase 3: Matcher-Based Execution (1주)

**Already covered in Phase 1** (matcher.rs)

**Key Tasks:**
- Parse `tool == "Bash"` syntax
- Regex pattern matching: `command matches "npm.*"`
- Composite matchers: `&&`, `||`, `!` operators
- Cached compiled regex patterns

### Phase 4: Web API & Frontend (2주)

**Backend (`src/commands/web/handlers/hooks.rs`):**
- GET/POST /api/hooks - List/Create hooks
- PUT/DELETE /api/hooks/:id - Update/Delete
- POST /api/hooks/:id/test - Test hook with sample data
- PATCH /api/hooks/:id/toggle - Enable/Disable

**Frontend (`web/src/pages/Hooks.tsx`):**
- Hook list table with filters
- Hook editor modal with matcher builder
- Test interface with output display

### Phase 5: Indexing Automation (OPTIONAL, 1-2주)

**Prerequisites:**
- Node.js installed (qmd dependency)
- User consent for 2GB model download

**Files:**
1. `src/hooks/indexing.rs` - Indexing automation
2. `src/commands/indexing.rs` - Indexing CLI

**Key Tasks:**
- qmd integration (optional feature)
- Git hook automation
- Incremental indexing with hash cache

### Phase 6: Advanced Features (2주)

**Tasks:**
- Hook chains (sequential execution with data passing)
- Hook templates (pre-built hooks gallery)
- Monitoring dashboard (execution logs, metrics)
- Security sandboxing

## Configuration Format

### `.gido/hooks/hooks.json`
```json
{
  "$schema": "./hooks.schema.json",
  "version": "1.0",
  "hooks": [
    {
      "id": "security-scanner",
      "name": "Security Scanner",
      "event": "PostToolUse",
      "script": ".gido/hooks/scripts/security.js",
      "matchers": ["tool == 'Write' && file_path matches '\\\\.(ts|js)$'"],
      "timeout": 5000,
      "enabled": true,
      "runAsync": false
    }
  ]
}
```

### `.gido/hooks/hooks.toml`
```toml
[general]
default_timeout = 5000
max_parallel_hooks = 3

[execution]
mode = "parallel"
stop_on_first_error = false

[security]
sandbox_scripts = true
allowed_executables = ["node", "python3", "bash"]

[indexing]
enabled = false              # OPTIONAL: qmd integration
git_hooks_enabled = true     # Git hook vs PostToolUse hook (둘 다 X)
realtime_enabled = false     # 하나만 true
```

## Critical Files (Implementation Order)

1. `src/hooks/mod.rs` - Module exports
2. `src/hooks/types.rs` - Core types (HookEvent, Hook, Matcher)
3. `src/hooks/matcher.rs` - Matcher parsing/evaluation
4. `src/hooks/registry.rs` - HookRegistry with persistence
5. `src/hooks/runner.rs` - Hook execution engine
6. `src/hooks/script.rs` - Script execution framework
7. `src/commands/hook.rs` - Extend existing hook command
8. `src/commands/hooks.rs` - New hook management commands
9. `src/commands/web/handlers/hooks.rs` - Web API handlers
10. `web/src/pages/Hooks.tsx` - Hook management UI
11. `src/hooks/indexing.rs` - Indexing automation (OPTIONAL)
12. `src/commands/indexing.rs` - Indexing CLI (OPTIONAL)

## CLI Commands

### Hook Management
```bash
# Lifecycle triggers (unified into hooks.rs)
gido hooks trigger session-start
gido hooks trigger post-write
gido hooks trigger pre-tool
gido hooks trigger stop

# New management commands
gido hooks list
gido hooks add <script>
gido hooks remove <id>
gido hooks enable/disable <id>
gido hooks test <id>
gido hooks logs
```

### Indexing (OPTIONAL - requires Node.js + qmd)
```bash
gido indexing init              # .gido/indexing/INDEX.md 생성
gido indexing update <file>     # 파일 인덱싱
gido indexing status            # 인덱싱 상태
gido indexing rebuild           # 전체 재인덱싱
gido indexing watch             # 변경 감지 모드
gido indexing install-git-hooks # Git hook 자동 설치
```

## Testing Strategy

- Unit tests: registry, matcher, runner, script (85%+ coverage)
- Integration tests: CLI, Web API (80%+ coverage)
- E2E tests: Full workflow with Playwright
- Optional: Indexing tests (with qmd mock)

## Success Criteria

1. All 10+ event types supported (8 reference + 2+ extended)
2. Script hooks work for Node.js, Python, Shell
3. Matcher syntax supports all reference patterns
4. Web UI provides full CRUD operations
5. Zero breaking changes to existing functionality
6. **Hook Performance**: < 100ms overhead per hook (excluding script execution time)
7. **Indexing Performance**: < 5 seconds per file (qmd embedding, optional feature)
8. Git hooks for automatic indexing (optional, qmd dependent)

## Indexing Automation (OPTIONAL)

> **의존성 주의**: 이 기능은 Node.js와 qmd가 필요합니다. 선택 사항입니다.

코드 변경 후 자동 인덱싱을 통해 Claude Code 컨텍스트 효율화 (qmd 기반)

### 참고 자료
- [qmd (tobi/qmd)](https://github.com/tobi/qmd) - Quick Markdown Decoder
- [You're using Claude Code wrong](https://medium.com/@simonsruggi/youre-using-claude-code-wrong-here-s-how-to-save-95-of-tokens-db6114c1f4d6)

### qmd 모델 자동 설치 (Node.js 필요)

qmd는 모델을 자동으로 다운로드합니다. 수동 설치가 필요 없습니다.

```bash
# 첫 실행 시 자동 다운로드 (사용자 확인 필요)
npx @tobi/qmd index ./src
```

**사전 요구사항:**
- Node.js 18+ 설치
- 인터넷 연결 (HuggingFace에서 모델 다운로드)
- 디스크 공간 2GB 여유

**캐시 위치:** `~/.cache/qmd/models/`
- `embeddinggemma-300M.gguf` (300MB) - 임베딩 생성
- `qwen3-reranker.gguf` (640MB) - 재순위
- `qmd-query-expansion.gguf` (1.1GB) - 쿼리 확장

**총 크기:** ~2GB (한 번만 다운로드, 이후 캐시 재사용)

### 경로 설계 (순환 참조 방지)

```
.gido/indexing/
├── cache.json        # 파일 해시 캐시
└── INDEX.md          # 생성된 인덱스 (.gitignore에 추가)
```

**중요**: `.gitignore`에 `.gido/indexing/INDEX.md`를 추가하여 Git hook 순환 참조를 방지합니다.

### 증분 업데이트 (Incremental Updates)

**1. 파일 변경 감지**
```bash
# git 상태 체크
git diff --name-only HEAD

# 또는 파일 시스템 이벤트 모니터링 (fswatch)
fswatch -o src/ | xargs -n1 -I{} gido hooks trigger PostToolUse
```

**2. 부분 갱신**
- 수정된 파일에 대해서만 qmd 재실행
- 해당 섹션의 마크다운 요약본만 교체

**3. 캐싱**
- 각 파일의 해시(Hash)값 저장
- 해시가 변한 파일만 골라내어 인덱싱

### Hook 기반 인덱싱 흐름

```
┌─────────────────┐    PostToolUse    ┌──────────────────┐
│  코드 수정       │ ─────────────────→ │  Indexing Hook   │
│  (Write/Edit)   │                   │  (qmd 트리거)     │
└─────────────────┘                   └────────┬─────────┘
                                               │
                                               ▼
┌─────────────────┐    File Changed?   ┌──────────────────┐
│  해시 비교       │ ─────────────────→ │  qmd 재실행      │
│  (Cache Check)  │                   │  (증분 업데이트)  │
└─────────────────┘                   └────────┬─────────┘
                                               │
                                               ▼
┌─────────────────┐    Update Index    ┌──────────────────┐
│ .gido/indexing/ │ ─────────────────→ │  Claude Context  │
│   INDEX.md      │                   │  (95% 토큰 절약)  │
└─────────────────┘                   └──────────────────┘
```

### 구현 파일

**1. `src/hooks/indexing.rs` (OPTIONAL)**
```rust
pub struct IndexingHook {
    cache_path: PathBuf,  // .gido/indexing/cache.json
    index_path: PathBuf,  // .gido/indexing/INDEX.md
    node_available: bool, // Node.js 설치 확인
}

impl IndexingHook {
    pub fn new() -> Result<Self> {
        let node_available = Self::check_nodejs()?;
        Ok(Self { cache_path, index_path, node_available })
    }

    pub fn check_and_update(&self, file: &Path) -> Result<bool> {
        if !self.node_available {
            return Ok(false); // Silent fail if Node.js not available
        }

        let current_hash = self.hash_file(file)?;
        let cached_hash = self.get_cached_hash(file)?;

        if current_hash != cached_hash {
            self.run_qmd(file)?;
            self.update_cache(file, &current_hash)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn check_nodejs() -> Result<bool> {
        Ok(Command::new("node").arg("--version").output().is_ok())
    }
}
```

**2. `.gido/hooks/scripts/index-post-write.sh`**
```bash
#!/bin/bash
# PostToolUse 후 인덱싱 훅

FILE=$(echo "$1" | jq -r '.tool_input.file_path')
gido indexing update "$FILE"
```

**3. `.gido/indexing/cache.json`**
```json
{
  "src/main.rs": "abc123...",
  "src/auth.rs": "def456...",
  "last_updated": "2026-02-06T10:00:00Z"
}
```

**4. `.gitignore` 추가**
```
# Auto-generated index (qmd)
.gido/indexing/INDEX.md
```

### Git Hook 연동

**장점:**
- Git이 이미 변경 감지 (별도 파일 시스템 모니터링 불필요)
- `pre-commit` 시 자동 인덱싱
- `post-merge` 시 전체 재인덱싱
- 개발자가 git workflow 자연스럽게 사용

**설정 방법:**

**1. `.git/hooks/pre-commit`**
```bash
#!/bin/bash
# 커밋 전 변경 파일만 인덱싱

# 순환 참조 방지: GIDO_INDEXING_RUNNING 환경 변수 확인
if [ -n "$GIDO_INDEXING_RUNNING" ]; then
    exit 0
fi
export GIDO_INDEXING_RUNNING=1

CHANGED_FILES=$(git diff --cached --name-only --diff-filter=ACM | grep '\.rs$\|\.ts$\|\.js$')

for file in $CHANGED_FILES; do
    gido indexing update "$file" 2>/dev/null || true
done

# .gido/ 내부 파일이므로 git add 불필요 (git-ignored)
unset GIDO_INDEXING_RUNNING
exit 0
```

**2. `.git/hooks/post-merge`**
```bash
#!/bin/bash
# 머지/풀백 후 전체 재인덱싱
gido indexing rebuild 2>/dev/null || true
```

**3. GIDO에서 git hook 자동 설치**
```bash
gido indexing install-git-hooks
# → .git/hooks/에 스크립트 복사
```

### 이중 훅 방지 (단일 소스 of Truth)

```
┌─────────────────────────────────────────────────────────┐
│                  Single Trigger Source                  │
│                                                          │
│  Option A: Git Hook Only (권장)                         │
│  pre-commit → 변경 파일 인덱싱                          │
│                                                          │
│  Option B: PostToolUse Hook (선택)                      │
│  실시간 인덱싱 (개발 중만 사용)                          │
└─────────────────────────────────────────────────────────┘
```

**설정 옵션 (둘 중 하나만 true):**
```toml
[indexing]
enabled = false              # 전체 기능 ON/OFF
git_hooks_enabled = true     # Git hook 사용 (권장)
realtime_enabled = false     # PostToolUse 훅 사용 (개발 중)
```

## 데이터 저장소 확인

**JSON 사용 확정** (DB 불필요)
- 10K 파일 ≈ 1MB
- 100만 줄 코드 ≈ 10MB
- Git으로 버전 관리 가능
- 단순하고 유지보수 용이

## References

- everything-claude-code: `.gido/sub-modules/workflow/everything-claude-code/`
- qmd: https://github.com/tobi/qmd
- GIDO hooks: `.gido/plugins/gido/hooks/`
