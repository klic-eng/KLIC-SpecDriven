# GIDO CLI ↔ Plugin 동기화 계획

> **목표**: CLI (`gido` Rust binary)와 Plugin (`/gido:*` Claude Code)의 명령어 체계 일관성 확보

---

## 현황 분석

### CLI 명령어 (Rust binary)

```
gido init           프로젝트 초기화
gido browser        AI 브라우저 자동화
gido tool           외부 도구 관리
gido update         서브모듈 업데이트
gido changelog      변경사항 조회
gido deps           의존성 관리
gido compliance     AI 기본법 준수 검사
gido spec           스펙 관리
gido status         프로젝트 상태
gido start          워크플로우 시작
gido hook           Claude Code Hook 처리
gido gap            설계-구현 Gap 분석
gido reverse        레거시 역추출
gido impact         영향 분석
gido watch          파일 감시 모드
gido ci             CI/CD 통합
gido lsp            LSP 에디터 통합
gido amen           TDD 코드 생성
gido skill          스킬 라우터
```

### Plugin 스킬 (/gido:*)

```
핵심 워크플로우:
  /gido:start       통합 진입점
  /gido:plan        21개 질문 기획
  /gido:spec        스펙 작성
  /gido:amen        TDD 구현
  /gido:validate    스펙 검증
  /gido:reverse     레거시 역추출
  /gido:progress    기도북 (진행 상황)
  /gido:help        도움말

개발 도구 (dev-*):
  /gido:dev-tdd, dev-review, dev-verify, dev-worktree

문제 해결 (fix-*):
  /gido:fix-build, fix-debug, fix-auto

아이디어 (idea-*):
  /gido:idea-brainstorm, idea-hada, idea-tasks

품질 관리 (quality-*):
  /gido:quality-trust, quality-ddd, quality-security

9단계 파이프라인 (phase-*):
  /gido:phase-1 ~ phase-9

에이전트 (agent-*):
  /gido:agent-planner, agent-architect, agent-tdd, agent-reviewer, agent-security
```

---

## Phase 1: CLI → Plugin 누락 스킬 추가

> CLI에만 있고 Plugin에 없는 명령어를 스킬로 추가

### 1.1 시스템 관리 스킬

| CLI | Plugin | 설명 |
|-----|--------|------|
| `gido init` | `/gido:init` | 프로젝트 초기화 |
| `gido tool` | `/gido:tool` | 외부 도구 관리 |
| `gido deps` | `/gido:deps` | 의존성 관리 |
| `gido update` | `/gido:update` | 서브모듈 업데이트 |

### 1.2 분석 스킬

| CLI | Plugin | 설명 |
|-----|--------|------|
| `gido gap` | `/gido:gap` | 설계-구현 Gap 분석 |
| `gido impact` | `/gido:impact` | 영향 분석 |
| `gido compliance` | `/gido:compliance` | AI 기본법 준수 검사 |

### 1.3 통합 스킬

| CLI | Plugin | 설명 |
|-----|--------|------|
| `gido ci` | `/gido:ci` | CI/CD 통합 |
| `gido lsp` | `/gido:lsp` | LSP 에디터 통합 |
| `gido watch` | `/gido:watch` | 파일 감시 모드 |

### 작업 목록 ✅ 완료

- [x] `skills/init/SKILL.md` 생성
- [x] `skills/tool/SKILL.md` 생성
- [x] `skills/deps/SKILL.md` 생성
- [x] `skills/update/SKILL.md` 생성
- [x] `skills/gap/SKILL.md` 생성
- [x] `skills/impact/SKILL.md` 생성
- [x] `skills/compliance/SKILL.md` 생성
- [x] `skills/ci/SKILL.md` 생성
- [x] `skills/lsp/SKILL.md` 생성
- [x] `skills/watch/SKILL.md` 생성

---

## Phase 2: Plugin → CLI 누락 명령어 추가

> Plugin에만 있고 CLI에 없는 명령어를 Rust로 구현

### 2.1 기획 명령어

| Plugin | CLI | 설명 |
|--------|-----|------|
| `/gido:plan` | `gido plan` | 21개 질문 기획 |
| `/gido:validate` | `gido validate` | 스펙 검증 |
| `/gido:progress` | `gido progress` | 기도북 (진행 상황) |

### 2.2 개발 도구 명령어

| Plugin | CLI | 설명 |
|--------|-----|------|
| `/gido:dev-tdd` | `gido dev tdd` | TDD 사이클 관리 |
| `/gido:dev-review` | `gido dev review` | 2단계 코드 리뷰 |
| `/gido:dev-verify` | `gido dev verify` | 최종 검증 |
| `/gido:dev-worktree` | `gido dev worktree` | Git Worktree 격리 개발 |

### 2.3 문제 해결 명령어

| Plugin | CLI | 설명 |
|--------|-----|------|
| `/gido:fix-build` | `gido fix build` | 빌드 오류 수정 |
| `/gido:fix-debug` | `gido fix debug` | 4단계 체계적 디버깅 |
| `/gido:fix-auto` | `gido fix auto` | 자동 수정 루프 |

### 2.4 아이디어 명령어

| Plugin | CLI | 설명 |
|--------|-----|------|
| `/gido:idea-brainstorm` | `gido idea brainstorm` | 아이디어 탐색 |
| `/gido:idea-hada` | `gido idea hada` | 10개 도메인 창의적 연결 |
| `/gido:idea-tasks` | `gido idea tasks` | 기획 → 태스크 자동 생성 |

### 2.5 품질 관리 명령어

| Plugin | CLI | 설명 |
|--------|-----|------|
| `/gido:quality-trust` | `gido quality trust` | TRUST 5 검증 |
| `/gido:quality-ddd` | `gido quality ddd` | DDD 사이클 실행 |
| `/gido:quality-security` | `gido quality security` | 보안 분석 |

### 2.6 파이프라인 명령어

| Plugin | CLI | 설명 |
|--------|-----|------|
| `/gido:phase-1` ~ `/gido:phase-9` | `gido phase 1` ~ `gido phase 9` | 9단계 파이프라인 |

### 작업 목록 ✅ 완료

#### Rust 모듈 추가 (src/commands/)

- [x] `plan.rs` - 21개 질문 기획
- [x] `validate.rs` - 스펙 검증 (EARS + RFC 2119)
- [x] `progress.rs` - 기도북 (스펙 대시보드)
- [x] `dev.rs` - 개발 도구 (tdd, review, verify, worktree)
- [x] `fix.rs` - 문제 해결 (build, debug, auto)
- [x] `idea.rs` - 아이디어 (brainstorm, hada, tasks)
- [x] `quality.rs` - 품질 관리 (trust, ddd, security)
- [x] `phase.rs` - 9단계 파이프라인

#### mod.rs 및 main.rs 업데이트

- [x] `mod.rs` 모듈 등록
- [x] `main.rs` Commands 열거형 추가
- [x] `main.rs` match 핸들러 추가

```rust
// Phase 2 추가 (완료)
Commands::Plan { action }
Commands::Validate { action }
Commands::Progress { action }
Commands::Dev { action }
Commands::Fix { action }
Commands::Idea { action }
Commands::Quality { action }
Commands::Phase { action }
```

---

## Phase 3: 명령어 체계 통일

### 3.1 네이밍 컨벤션

```
CLI:      gido <command> [subcommand] [args]
Plugin:   /gido:<command>[-subcommand] [args]

예시:
  gido dev tdd          → /gido:dev-tdd
  gido fix build        → /gido:fix-build
  gido quality trust    → /gido:quality-trust
  gido phase 1          → /gido:phase-1
```

### 3.2 공통 옵션

```
--verbose, -v     상세 출력
--json            JSON 출력
--help, -h        도움말
--version         버전
```

### 3.3 문서화 규칙

- CLI 도움말과 SKILL.md 설명 일치
- 예시 명령어 동일하게 유지
- argument-hint 형식 통일

---

## Phase 4: COMMAND-MAP.md 업데이트 ✅ 완료

COMMAND-MAP.md에 시스템 관리, 분석 도구, 통합 도구 섹션 추가 완료

### 추가 예정 섹션

```markdown
### 시스템 관리

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:init` | 프로젝트 초기화 | `skills/init/` |
| `/gido:tool` | 외부 도구 관리 | `skills/tool/` |
| `/gido:deps` | 의존성 관리 | `skills/deps/` |
| `/gido:update` | 서브모듈 업데이트 | `skills/update/` |

### 분석 도구

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:gap` | 설계-구현 Gap 분석 | `skills/gap/` |
| `/gido:impact` | 영향 분석 | `skills/impact/` |
| `/gido:compliance` | AI 기본법 준수 검사 | `skills/compliance/` |

### 통합 도구

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:ci` | CI/CD 통합 | `skills/ci/` |
| `/gido:lsp` | LSP 에디터 통합 | `skills/lsp/` |
| `/gido:watch` | 파일 감시 모드 | `skills/watch/` |
```

---

## Phase 5: 테스트 및 검증

### 5.1 CLI 테스트

```bash
# 각 명령어 --help 확인
gido plan --help
gido validate --help
gido dev --help
gido fix --help
gido idea --help
gido quality --help
gido phase --help
```

### 5.2 Plugin 테스트

```bash
# Claude Code에서 각 스킬 실행 확인
/gido:init
/gido:tool list
/gido:deps status
/gido:gap analyze
/gido:impact spec
/gido:compliance check
/gido:ci check
```

### 5.3 Cross-validation

| 검증 항목 | 방법 |
|----------|------|
| 명령어 일관성 | CLI와 Plugin 동일 명령어 동일 결과 |
| 도움말 일치 | --help와 SKILL.md 설명 비교 |
| 출력 형식 | --json 옵션 동일 스키마 |

---

## 진행 상황

| Phase | 상태 | 작업 내용 |
|-------|------|----------|
| Phase 1 | ✅ 완료 | 10개 SKILL.md 생성 |
| **Phase 2** | ✅ 완료 | **8개 Rust 모듈 구현** |
| Phase 3 | 🔲 대기 | 문서화 |
| Phase 4 | ✅ 완료 | COMMAND-MAP.md 업데이트 |
| Phase 5 | 🔲 대기 | 테스트 |
| Phase 6 | ✅ 완료 | SDD 도메인별 에이전트 분리 |

---

## Phase 6: SDD 도메인별 에이전트 분리

> Sub-agents를 활용하여 SDD 영역별로 스킬을 분리 관리

### 6.1 SDD 도메인 구조

```
GIDO Plugin
├── skills/                    # 개별 슬래시 커맨드
│   ├── start/
│   ├── plan/
│   ├── spec/
│   └── ...
│
└── agents/                    # 도메인별 서브에이전트
    ├── spec-agent.md          # 스펙 도메인
    ├── dev-agent.md           # 개발 도메인
    ├── fix-agent.md           # 문제 해결 도메인
    ├── quality-agent.md       # 품질 관리 도메인
    ├── pipeline-agent.md      # 파이프라인 도메인
    └── idea-agent.md          # 아이디어 도메인
```

### 6.2 도메인별 에이전트 정의

#### spec-agent (스펙 도메인)

```yaml
---
name: spec-agent
description: EARS + RFC 2119 스펙 관리 전문가. 스펙 작성, 검증, 역추출 시 자동 활성화.
tools: Read, Write, Edit, Grep, Glob
model: sonnet
skills:
  - plan
  - spec
  - validate
  - reverse
  - progress
---

GIDO 스펙 관리 전문 에이전트입니다.
- EARS 형식 요구사항 작성
- RFC 2119 키워드 검증
- 레거시 코드 역추출
```

#### dev-agent (개발 도메인)

```yaml
---
name: dev-agent
description: TDD 기반 개발 전문가. 코드 작성, 테스트, 리뷰 시 자동 활성화.
tools: Read, Write, Edit, Bash, Grep, Glob
model: inherit
skills:
  - dev-tdd
  - dev-review
  - dev-verify
  - dev-worktree
  - amen
---

GIDO 개발 전문 에이전트입니다.
- TDD 사이클 (RED → GREEN → REFACTOR)
- 2단계 코드 리뷰
- Git Worktree 격리 개발
```

#### fix-agent (문제 해결 도메인)

```yaml
---
name: fix-agent
description: 디버깅 및 빌드 오류 해결 전문가. 오류 발생 시 자동 활성화.
tools: Read, Write, Edit, Bash, Grep, Glob
model: sonnet
skills:
  - fix-build
  - fix-debug
  - fix-auto
---

GIDO 문제 해결 전문 에이전트입니다.
- 4단계 체계적 디버깅
- 빌드 오류 자동 수정
- 자동 수정 루프
```

#### quality-agent (품질 관리 도메인)

```yaml
---
name: quality-agent
description: 코드 품질 및 보안 전문가. 품질 검증 요청 시 자동 활성화.
tools: Read, Grep, Glob, Bash
model: sonnet
skills:
  - quality-trust
  - quality-ddd
  - quality-security
---

GIDO 품질 관리 전문 에이전트입니다.
- TRUST 5 검증 (Tested, Readable, Unified, Secured, Trackable)
- DDD 사이클 (ANALYZE → PRESERVE → IMPROVE)
- 보안 분석
```

#### pipeline-agent (파이프라인 도메인)

```yaml
---
name: pipeline-agent
description: 9단계 개발 파이프라인 전문가. 단계별 실행 시 자동 활성화.
tools: Read, Write, Edit, Bash, Grep, Glob
model: inherit
skills:
  - phase-1
  - phase-2
  - phase-3
  - phase-4
  - phase-5
  - phase-6
  - phase-7
  - phase-8
  - phase-9
---

GIDO 9단계 파이프라인 전문 에이전트입니다.
1. Schema/Terminology
2. Coding Convention
3. Mockup Development
4. API Design/Impl
5. Design System
6. UI Integration
7. SEO/Security
8. Review
9. Deployment
```

#### idea-agent (아이디어 도메인)

```yaml
---
name: idea-agent
description: 아이디어 탐색 및 기획 전문가. 브레인스토밍, 태스크 생성 시 자동 활성화.
tools: Read, Write, Grep, Glob
model: haiku
skills:
  - idea-brainstorm
  - idea-hada
  - idea-tasks
---

GIDO 아이디어 전문 에이전트입니다.
- 브레인스토밍
- 10개 도메인 창의적 연결 (hada)
- 기획 → 태스크 자동 생성
```

### 6.3 에이전트 활용 예시

```bash
# Claude가 자동으로 적절한 에이전트 선택
"스펙 검증해줘"        → spec-agent 활성화
"빌드 에러 고쳐줘"     → fix-agent 활성화
"TRUST 5 검증해줘"     → quality-agent 활성화
"Phase 3 실행해줘"     → pipeline-agent 활성화

# 명시적 에이전트 지정
"spec-agent를 사용해서 AUTH-001 스펙 검증해줘"
"dev-agent로 TDD 사이클 실행해줘"
```

### 6.4 작업 목록 ✅ 완료

- [x] `agents/spec-agent.md` 생성
- [x] `agents/dev-agent.md` 생성
- [x] `agents/fix-agent.md` 생성
- [x] `agents/quality-agent.md` 생성
- [x] `agents/pipeline-agent.md` 생성
- [x] `agents/idea-agent.md` 생성
- [x] COMMAND-MAP.md 에이전트 섹션 추가

---

## 즉시 실행 가능한 작업

### Phase 1 스킬 생성 (Plugin에 추가)

```bash
# 디렉토리 생성
mkdir -p skills/{init,tool,deps,update,gap,impact,compliance,ci,lsp,watch}
```

각 스킬은 CLI의 해당 명령어 도움말을 기반으로 SKILL.md 작성

---

**Last Updated:** 2026-01-24
**Version:** 1.0.0
