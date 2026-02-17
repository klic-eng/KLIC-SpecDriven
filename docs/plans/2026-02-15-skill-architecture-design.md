# GIDO 4-Agent Architecture Design

**Goal:** 기존 스킬 분류를 유지하면서, 4개 라틴명 에이전트로 스킬을 매핑

**원칙:** 스킬이 기준, 에이전트는 스킬에 맞춘다

---

## 1. 현재 스킬 카테고리 (변경 없음)

```
.gido/plugins/gido/.claude-plugin/skills/
├── analyze:*    (6)  diff, gap, impact, mapping, reverse, sync
├── check:*      (5)  compliance, gate, quality, security, spec
├── code:*       (4)  analyze, create, fix, review
├── project:*    (5)  implement, init, plan, status, workflow
├── hooks:*      (4)  list, register, remove, run
├── muse:*      (10)  analyze, append, claude, init, inject-context,
│                      list, read, suggest, suggestions, write
├── util:*       (3)  export, list, search
├── quality:*    (2)  quality, quality:report
├── tools:*      (1)  list
└── standalone  (19)  archive, auto, brainstorm, convert, debug,
                       fix, flow, guide, help, index, init, list,
                       new, next, progress, spec, status, tdd,
                       validate, verify
```

**총 59개 스킬** (SKILL.md, index.md 제외)

---

## 2. 4-Agent Design

### 2.1 에이전트 개요

```
┌──────────────────────────────────────────────────────────┐
│                    GIDO 4-Agent System                    │
├──────────┬──────────┬──────────┬─────────────────────────┤
│  Ratio   │ Veritas  │  Corpus  │         Axis            │
│  (논리)  │  (진리)  │  (구현)  │        (중심)           │
│ 분석+학습│ 검증+검사│ 코드+빌드│      프로젝트+관리      │
├──────────┼──────────┼──────────┼─────────────────────────┤
│analyze:* │ check:*  │ code:*   │ project:*               │
│muse:*    │quality:* │ tdd      │ flow                    │
│          │validate  │ fix      │ auto                    │
│          │verify    │ debug    │ spec                    │
│          │          │ hooks:*  │ init, new, next         │
│          │          │          │ brainstorm, convert     │
│          │          │          │ progress, status        │
│          │          │          │ guide, help             │
│          │          │          │ util:*, tools:*         │
│          │          │          │ archive, list           │
├──────────┼──────────┼──────────┼─────────────────────────┤
│ 16 skills│ 9 skills │ 11 skills│ 23 skills               │
│ Expert   │ Expert   │ Builder  │ Manager                 │
│ Read-only│ Read-only│ Read+Write│ Orchestration           │
└──────────┴──────────┴──────────┴─────────────────────────┘
```

### 2.2 Ratio (논리) — 분석 + 학습

**역할**: 코드/스펙을 분석하고, 패턴을 학습하고, 인사이트를 제공
**티어**: Expert (읽기 전용, 분석 특화)

```yaml
---
name: ratio
description: "GIDO 분석/학습 에이전트 - 코드 분석, 갭 분석, MUSE 패턴 학습"
model: sonnet
permissionMode: default
tools:
  - Read
  - Glob
  - Grep
  - Bash
skills:
  - gido
  - gido/analyze:gap
  - gido/analyze:diff
  - gido/analyze:impact
  - gido/analyze:mapping
  - gido/analyze:reverse
  - gido/analyze:sync
  - gido/code:analyze
  - gido/muse:analyze
  - gido/muse:suggest
  - gido/muse:suggestions
  - gido/muse:read
  - gido/muse:write
  - gido/muse:append
  - gido/muse:list
  - gido/muse:inject-context
triggers:
  keywords:
    EN: [analyze, gap, impact, mapping, muse, pattern, learn, trend]
    KO: [분석, 갭, 영향, 매핑, 패턴, 학습, 추세, 역공학]
---
```

**담당 스킬 (16개)**:

| 스킬 | CLI 명령어 |
|------|-----------|
| `analyze:diff` | `gido analyze diff` |
| `analyze:gap` | `gido analyze gap` |
| `analyze:impact` | `gido analyze impact` |
| `analyze:mapping` | `gido analyze mapping` |
| `analyze:reverse` | `gido analyze reverse` |
| `analyze:sync` | `gido analyze sync` |
| `code:analyze` | `gido code analyze` |
| `muse:analyze` | `gido muse analyze` |
| `muse:append` | `gido muse append` |
| `muse:claude` | `gido muse claude` |
| `muse:init` | `gido muse init` |
| `muse:inject-context` | `gido muse inject-context` |
| `muse:list` | `gido muse list` |
| `muse:read` | `gido muse read` |
| `muse:suggest` | `gido muse suggest` |
| `muse:suggestions` | `gido muse suggestions` |
| `muse:write` | `gido muse write` |

### 2.3 Veritas (진리) — 검증 + 검사

**역할**: 스펙 준수, 보안, 품질, 준법 검사 — 판정자
**티어**: Expert (읽기 전용, 판정 특화)

```yaml
---
name: veritas
description: "GIDO 검증/검사 에이전트 - 품질 게이트, 보안 검사, 스펙 검증, 준법 검사"
model: sonnet
permissionMode: default
tools:
  - Read
  - Glob
  - Grep
  - Bash
skills:
  - gido
  - gido/check:compliance
  - gido/check:gate
  - gido/check:quality
  - gido/check:security
  - gido/check:spec
  - gido/quality
  - gido/quality:report
  - gido/validate
  - gido/verify
triggers:
  keywords:
    EN: [check, quality, security, compliance, validate, verify, gate, trust]
    KO: [검사, 품질, 보안, 준수, 검증, 확인, 게이트, 신뢰]
---
```

**담당 스킬 (9개)**:

| 스킬 | CLI 명령어 |
|------|-----------|
| `check:compliance` | `gido check compliance` |
| `check:gate` | `gido check gate` |
| `check:quality` | `gido check quality` |
| `check:security` | `gido check security` |
| `check:spec` | `gido check spec` |
| `quality` | `gido quality` |
| `quality:report` | `gido quality report` |
| `validate` | `gido validate` |
| `verify` | `gido verify` |

### 2.4 Corpus (구현) — 코드 + 빌드

**역할**: 코드 생성, TDD, 디버깅, 수정, 훅 관리 — 실행자
**티어**: Builder (읽기+쓰기, 구현 특화)

```yaml
---
name: corpus
description: "GIDO 구현 에이전트 - TDD 코드 생성, 디버깅, 코드 리뷰, 훅 관리"
model: sonnet
permissionMode: acceptEdits
tools:
  - Read
  - Write
  - Edit
  - Glob
  - Grep
  - Bash
skills:
  - gido
  - gido/code:create
  - gido/code:fix
  - gido/code:review
  - gido/tdd
  - gido/debug
  - gido/fix
  - gido/hooks:list
  - gido/hooks:register
  - gido/hooks:remove
  - gido/hooks:run
triggers:
  keywords:
    EN: [code, create, fix, debug, tdd, review, hook, implement, build]
    KO: [코드, 생성, 수정, 디버그, 구현, 리뷰, 훅, 빌드]
---
```

**담당 스킬 (11개)**:

| 스킬 | CLI 명령어 |
|------|-----------|
| `code:create` | `gido code create` |
| `code:fix` | `gido code fix` |
| `code:review` | `gido code review` |
| `tdd` | (standalone) |
| `debug` | (standalone) |
| `fix` | (standalone) |
| `hooks:list` | `gido hooks list` |
| `hooks:register` | `gido hooks register` |
| `hooks:remove` | `gido hooks remove` |
| `hooks:run` | `gido hooks run` |

### 2.5 Axis (중심) — 프로젝트 + 관리

**역할**: 프로젝트 오케스트레이션, 스펙 관리, 유틸리티 — 지휘자
**티어**: Manager (오케스트레이션, Task 위임)

```yaml
---
name: axis
description: "GIDO 프로젝트 관리 에이전트 - 워크플로우, 스펙 관리, 유틸리티"
model: sonnet
permissionMode: default
tools:
  - Read
  - Write
  - Edit
  - Glob
  - Grep
  - Bash
  - Task
skills:
  - gido
  - gido/project:implement
  - gido/project:init
  - gido/project:plan
  - gido/project:status
  - gido/project:workflow
  - gido/flow
  - gido/auto
  - gido/spec
  - gido/init
  - gido/brainstorm
  - gido/convert
  - gido/guide
  - gido/help
triggers:
  keywords:
    EN: [project, plan, workflow, spec, init, new, flow, auto, status, progress]
    KO: [프로젝트, 계획, 워크플로우, 스펙, 초기화, 생성, 상태, 진행]
---
```

**담당 스킬 (23개)**:

| 스킬 | CLI 명령어 |
|------|-----------|
| `project:implement` | `gido project implement` |
| `project:init` | `gido project init` |
| `project:plan` | `gido project plan` |
| `project:status` | `gido project status` |
| `project:workflow` | `gido project workflow` |
| `flow` | (standalone) |
| `auto` | (standalone) |
| `spec` | `gido spec new` |
| `init` | `gido init` |
| `new` | (standalone) |
| `next` | (standalone) |
| `brainstorm` | (standalone) |
| `convert` | (standalone) |
| `progress` | (standalone) |
| `status` | (standalone) |
| `guide` | (standalone) |
| `help` | (standalone) |
| `archive` | (standalone) |
| `list` | (standalone) |
| `util:export` | `gido util export` |
| `util:list` | `gido util list` |
| `util:search` | `gido util search` |
| `tools:list` | `gido tools list` |

---

## 3. 현재 에이전트 → 4-Agent 전환

| 현재 (9개) | → | 새 에이전트 | 이유 |
|-----------|---|-----------|------|
| `planner` | → | **Axis** | `project:plan` 담당 |
| `code-reviewer` | → | **Corpus** | `code:review` 담당 |
| `security-reviewer` | → | **Veritas** | `check:security` 담당 |
| `tdd-implementer` | → | **Corpus** | `code:create` + `tdd` 담당 |
| `spec-writer` | → | **Axis** | `spec` 담당 |
| `debug-agent` | → | **Corpus** | `debug` + `code:fix` 담당 |
| `flow-orchestrator` | → | **Axis** | `flow` + `project:workflow` 담당 |
| `chobo/pdca-guide` | → | **Axis** | chobo 관련 관리 |
| `chobo/spec-converter` | → | **Axis** | `convert` 담당 |

---

## 4. 라우팅 흐름

```
사용자 입력
    │
    ├─ /gido:analyze:gap ──────→ Ratio   (분석)
    ├─ /gido:muse:suggest ─────→ Ratio   (학습)
    │
    ├─ /gido:check:security ───→ Veritas (검사)
    ├─ /gido:validate ─────────→ Veritas (검증)
    ├─ /gido:quality:report ───→ Veritas (품질)
    │
    ├─ /gido:code:create ──────→ Corpus  (생성)
    ├─ /gido:tdd ──────────────→ Corpus  (TDD)
    ├─ /gido:debug ────────────→ Corpus  (디버그)
    ├─ /gido:hooks:register ───→ Corpus  (훅)
    │
    ├─ /gido:project:plan ─────→ Axis    (계획)
    ├─ /gido:spec ─────────────→ Axis    (스펙)
    ├─ /gido:flow ─────────────→ Axis    (워크플로우)
    └─ /gido:auto ─────────────→ Axis    (자동화)
```

### Axis의 다른 에이전트 위임 (Manager 역할)

```
Axis (Manager)
  │
  ├─ "분석이 필요해" ──→ Task(Ratio)
  ├─ "검증해줘" ───────→ Task(Veritas)
  ├─ "구현해" ─────────→ Task(Corpus)
  │
  └─ 결과 종합 → 사용자에게 보고
```

---

## 5. Skill Frontmatter 표준

기존 스킬 frontmatter에 `agent` 필드만 추가:

```yaml
---
name: gido:code:create              # 기존 이름 유지
description: 코드 생성
cli_command: gido code create <spec>
category: code
agent: corpus                        # ← 추가: 담당 에이전트
arguments:
  - name: spec
    description: Spec name
    required: true
    type: string
---
```

### MUSE 스킬 frontmatter (이름만 통일)

```yaml
---
name: gido:muse:skill:api-handler    # 기존 유지 (접두사 gido: 추가)
description: Axum 비동기 API 핸들러 패턴
category: muse
agent: ratio                          # ← 추가
source: auto
domain: api
confidence: 0.92
occurrences: 132
---
```

---

## 6. Agent Frontmatter 표준

```yaml
---
name: ratio                           # 라틴명
alias: 논리                            # 한국어 별명
tier: expert                           # expert|builder|manager
description: "분석/학습 전문 에이전트"
model: sonnet
permissionMode: default

tools:                                 # 허용 도구
  - Read
  - Glob
  - Grep
  - Bash

skills:                                # 담당 스킬 카테고리
  - analyze:*
  - muse:*
  - code:analyze

triggers:
  keywords:
    EN: [analyze, gap, pattern, muse]
    KO: [분석, 갭, 패턴, 학습]
---
```

---

## 7. 파일 변경 계획

### 7.1 삭제

| 파일 | 이유 |
|------|------|
| `agents/planner.md` | → Axis로 통합 |
| `agents/code-reviewer.md` | → Corpus로 통합 |
| `agents/security-reviewer.md` | → Veritas로 통합 |
| `agents/tdd-implementer.md` | → Corpus로 통합 |
| `agents/spec-writer.md` | → Axis로 통합 |
| `agents/debug-agent.md` | → Corpus로 통합 |
| `agents/flow-orchestrator.md` | → Axis로 통합 |
| `agents/chobo/pdca-guide.md` | → Axis로 통합 |
| `agents/chobo/spec-converter.md` | → Axis로 통합 |

### 7.2 생성

| 파일 | 내용 |
|------|------|
| `agents/ratio.md` | 분석+학습 에이전트 (16 skills) |
| `agents/veritas.md` | 검증+검사 에이전트 (9 skills) |
| `agents/corpus.md` | 구현+빌드 에이전트 (11 skills) |
| `agents/axis.md` | 프로젝트+관리 에이전트 (23 skills) |

### 7.3 수정

| 대상 | 변경 |
|------|------|
| 59개 스킬 frontmatter | `agent:` 필드 추가 |
| MUSE 11개 스킬 이름 | `muse:skill:X` → `gido:muse:skill:X` |
| `index.md` | 에이전트 매핑 테이블 추가 |

### 7.4 변경 없음

| 대상 | 이유 |
|------|------|
| 스킬 파일명 | 기존 분류 유지 |
| 스킬 내용 | 지식 컨텍스트 유지 |
| CLI 명령어 | Rust 코드 변경 없음 |
| `.gido/plugins/gido/skills/` | 별도 정리 (이 설계 범위 밖) |

---

## 8. 요약

```
Before (9 agents, 이름 불일치):
  planner, code-reviewer, security-reviewer,
  tdd-implementer, spec-writer, debug-agent,
  flow-orchestrator, pdca-guide, spec-converter

After (4 agents, 스킬 기반):
  Ratio    = analyze:* + muse:*           (16 skills, Expert)
  Veritas  = check:* + quality:* + 검증    (9 skills, Expert)
  Corpus   = code:* + tdd/debug + hooks:*  (11 skills, Builder)
  Axis     = project:* + spec + util + 관리 (23 skills, Manager)
```
