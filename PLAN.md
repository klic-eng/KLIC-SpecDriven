# PLAN: ECC 기능 GIDO 통합

## 개요

**목표**: Everything Claude Code(ECC)의 인프라 기반 규칙들을 GIDO에 통합하여 서브모듈 의존성 제거

**이유**:
- 서브모듈 관리 복잡성 해소
- GIDO 자체 완결성 확보
- 유지보수 용이성 향상

**작업 위치**: `GIDO/` 디렉토리 (Rust CLI 프로젝트)

---

## Phase 1: 디렉토리 구조 설계

### 현재 GIDO/ 구조
```
GIDO/
├── Cargo.toml             # Rust 패키지
├── src/                   # Rust 소스코드
│   └── commands/          # CLI 명령어
├── main-modules/          # GIDO 코어 모듈
│   └── gido/
│       ├── commands/      # 슬래시 커맨드
│       ├── skills/        # 스킬
│       ├── schemas/       # 스키마
│       └── templates/     # 템플릿
├── .gido/                 # 설정
├── .specs/                # 스펙 파일
└── docs/
```

### 통합 후 구조
```
GIDO/
├── Cargo.toml
├── src/
├── main-modules/
│   └── gido/
│       ├── commands/      # 기존 슬래시 커맨드
│       ├── skills/        # 기존 스킬
│       ├── schemas/
│       ├── templates/
│       ├── agents/        # [NEW] ECC 에이전트 통합
│       │   ├── planner.md
│       │   ├── architect.md
│       │   ├── tdd-guide.md
│       │   ├── code-reviewer.md
│       │   ├── security-reviewer.md
│       │   ├── build-error-resolver.md
│       │   ├── e2e-runner.md
│       │   ├── refactor-cleaner.md
│       │   └── doc-updater.md
│       ├── rules/         # [NEW] ECC 규칙 통합
│       │   ├── agents.md
│       │   ├── coding-style.md
│       │   ├── testing.md
│       │   ├── security.md
│       │   ├── git-workflow.md
│       │   ├── hooks.md
│       │   ├── patterns.md
│       │   └── performance.md
│       └── hooks/         # [NEW] ECC 훅 통합
│           └── hooks.json
├── .gido/
├── .specs/
└── docs/
```

---

## Phase 2: Agents 통합 (9개)

### 통합 대상

| 에이전트 | 용도 | 우선순위 |
|---------|------|---------|
| **planner** | 구현 계획 수립 | HIGH |
| **tdd-guide** | TDD RED-GREEN-REFACTOR | HIGH |
| **code-reviewer** | 코드 품질 검토 | HIGH |
| **security-reviewer** | 보안 취약점 분석 | HIGH |
| **architect** | 시스템 설계 | MEDIUM |
| **build-error-resolver** | 빌드 오류 해결 | MEDIUM |
| **e2e-runner** | Playwright E2E 테스트 | MEDIUM |
| **refactor-cleaner** | 데드 코드 정리 | LOW |
| **doc-updater** | 문서 업데이트 | LOW |

### 작업 내용

1. `backup/.everything-claude-code/agents/` → `GIDO/main-modules/gido/agents/` 복사
2. 에이전트 frontmatter GIDO 규칙에 맞게 수정
   - `model: opus` → `model: inherit` (preferences.toml 따름)
3. GIDO/README.md에 에이전트 참조 추가

---

## Phase 3: Rules 통합 (8개)

### 통합 대상

| 규칙 | 내용 | 우선순위 |
|-----|------|---------|
| **security.md** | 하드코딩 금지, 입력 검증 | CRITICAL |
| **testing.md** | TDD 의무화, 80% 커버리지 | HIGH |
| **coding-style.md** | 불변성, 파일 크기 제한 | HIGH |
| **agents.md** | 에이전트 사용 가이드 | HIGH |
| **git-workflow.md** | 커밋 형식, PR 프로세스 | MEDIUM |
| **hooks.md** | 훅 문서화 | MEDIUM |
| **patterns.md** | API 응답 형식 | MEDIUM |
| **performance.md** | 모델 선택, 컨텍스트 관리 | MEDIUM |

### 작업 내용

1. `backup/.everything-claude-code/rules/` → `GIDO/main-modules/gido/rules/` 복사
2. GIDO 컨벤션에 맞게 내용 수정
   - 한국어 주석 추가
   - constitution.toml과 연동

---

## Phase 4: Skills 통합 (기존 skills/에 병합)

### 통합 대상

| 스킬 | 내용 |
|-----|------|
| **backend-patterns.md** | API, DB, 캐싱 패턴 |
| **frontend-patterns.md** | React, Next.js 패턴 |
| **coding-standards.md** | 언어별 베스트 프랙티스 |
| **tdd-workflow/** | TDD 방법론 상세 |

### 작업 내용

1. `backup/.everything-claude-code/skills/` → `GIDO/main-modules/gido/skills/` 병합
2. 기존 skills와 충돌 확인 후 통합
3. Progressive Disclosure 메타데이터 추가

---

## Phase 5: Hooks 통합

### ECC hooks.json 분석

```json
{
  "PreToolUse": [
    // dev 서버 tmux 강제
    // git push 전 리뷰 일시정지
    // 불필요한 .md 파일 생성 차단
  ],
  "PostToolUse": [
    // PR 생성 후 URL 로깅
    // JS/TS 파일 자동 포맷팅
    // TypeScript 타입 체크
    // console.log 경고
  ],
  "Stop": [
    // 세션 종료 전 console.log 감사
  ]
}
```

### 작업 내용

1. `backup/.everything-claude-code/hooks/hooks.json` → `GIDO/main-modules/gido/hooks/` 복사
2. GIDO 전용 훅 추가:
   - SPEC 파일 검증 (EARS 형식)
   - constitution.toml 위반 체크
3. `gido init` 실행 시 훅 자동 설치

---

## Phase 6: GIDO 문서/설정 통합

### 수정 내용

1. `GIDO/main-modules/gido/README.md` 에이전트 카탈로그 추가
2. Rules 참조 경로 추가
3. 훅 설명 추가
4. `gido init` 명령어에서 자동 설치 로직

### README.md 추가 섹션

```markdown
## Agent Orchestration

### 사용 가능한 에이전트

| 에이전트 | 용도 | 자동 호출 조건 |
|---------|------|--------------|
| planner | 구현 계획 | 복잡한 기능 요청 |
| tdd-guide | TDD 가이드 | 새 기능, 버그 수정 |
| code-reviewer | 코드 리뷰 | 코드 작성 후 |
| security-reviewer | 보안 분석 | 커밋 전 |

### 병렬 실행 원칙

독립적인 작업은 항상 병렬로 실행:
- 보안 분석 + 성능 리뷰 + 타입 체크 동시 실행

## Quality Rules

### CRITICAL (위반 시 차단)
- 하드코딩된 시크릿 금지
- 테스트 없는 코드 금지
- 입력 검증 필수

### HIGH (수정 권장)
- 80% 이상 테스트 커버리지
- 파일당 800줄 이하
- 불변성 패턴 사용
```

---

## Phase 7: Rust CLI 연동 (선택)

### src/commands/ 확장

```rust
// src/commands/mod.rs 에 agent 명령어 추가
pub mod agent;

// gido agent list - 에이전트 목록
// gido agent info <name> - 에이전트 상세
```

### 작업 내용

1. `gido init` 시 agents/, rules/, hooks/ 설치
2. `gido agent` 서브커맨드 추가 (선택)

---

## 실행 순서

| 단계 | 작업 | 예상 파일 수 |
|-----|------|-------------|
| 1 | `GIDO/main-modules/gido/agents/` 디렉토리 생성 | - |
| 2 | 에이전트 9개 복사 | 9 |
| 3 | `GIDO/main-modules/gido/rules/` 디렉토리 생성 | - |
| 4 | 규칙 8개 복사 | 8 |
| 5 | `GIDO/main-modules/gido/hooks/` 디렉토리 생성 | - |
| 6 | hooks.json 복사 | 1 |
| 7 | 기존 skills/에 ECC 스킬 병합 | 4+ |
| 8 | README.md 업데이트 | 1 |

**총 예상 파일**: ~23개

---

## 검증 체크리스트

- [ ] 모든 에이전트 `GIDO/main-modules/gido/agents/`에 존재
- [ ] 모든 규칙 `GIDO/main-modules/gido/rules/`에 존재
- [ ] hooks.json `GIDO/main-modules/gido/hooks/`에 존재
- [ ] 기존 skills/와 충돌 없음
- [ ] README.md에 에이전트 카탈로그 포함
- [ ] `cargo build` 성공
- [ ] 기존 GIDO 커맨드 정상 동작

---

## 리스크 및 완화

| 리스크 | 완화 방안 |
|-------|----------|
| 기존 skills/ 충돌 | 파일명 prefix로 구분 (ecc-*) |
| 토큰 증가 | Progressive Disclosure 적용 |
| 기존 기능 충돌 | 단계별 테스트 후 진행 |
| Rust CLI 빌드 실패 | main-modules는 Rust와 독립 |

---

## 파일 복사 명령어 (실행용)

```bash
# Phase 2: Agents
mkdir -p GIDO/main-modules/gido/agents
cp backup/.everything-claude-code/agents/*.md GIDO/main-modules/gido/agents/

# Phase 3: Rules
mkdir -p GIDO/main-modules/gido/rules
cp backup/.everything-claude-code/rules/*.md GIDO/main-modules/gido/rules/

# Phase 5: Hooks
mkdir -p GIDO/main-modules/gido/hooks
cp backup/.everything-claude-code/hooks/hooks.json GIDO/main-modules/gido/hooks/

# Phase 4: Skills (병합)
cp backup/.everything-claude-code/skills/backend-patterns.md GIDO/main-modules/gido/skills/
cp backup/.everything-claude-code/skills/frontend-patterns.md GIDO/main-modules/gido/skills/
cp backup/.everything-claude-code/skills/coding-standards.md GIDO/main-modules/gido/skills/
cp -r backup/.everything-claude-code/skills/tdd-workflow GIDO/main-modules/gido/skills/
cp -r backup/.everything-claude-code/skills/security-review GIDO/main-modules/gido/skills/
```

---

# Part 2: 나머지 Backup 도구 통합 계획

## 📊 도구별 핵심 기능 분석

### 1. Superpowers - TDD/서브에이전트 워크플로우

**출처**: `backup/.superpowers/`

#### 핵심 스킬 (15개)

| 스킬 | 기능 | 통합 가치 |
|-----|------|----------|
| **subagent-driven-development** | 태스크당 서브에이전트 + 2단계 리뷰 | ⭐⭐⭐ HIGH |
| **systematic-debugging** | 4단계 근본원인 분석 | ⭐⭐⭐ HIGH |
| **using-git-worktrees** | 격리된 병렬 개발 환경 | ⭐⭐⭐ HIGH |
| **brainstorming** | 소크라테스식 설계 정제 | ⭐⭐ MEDIUM |
| **writing-plans** | 2-5분 단위 태스크 분해 | ⭐⭐ MEDIUM |
| **executing-plans** | 배치 실행 + 체크포인트 | ⭐⭐ MEDIUM |
| **test-driven-development** | RED-GREEN-REFACTOR 강제 | ⭐⭐⭐ HIGH |
| **finishing-a-development-branch** | 브랜치 완료 워크플로우 | ⭐⭐ MEDIUM |
| **requesting-code-review** | 리뷰 요청 체크리스트 | ⭐ LOW |
| **receiving-code-review** | 리뷰 피드백 처리 | ⭐ LOW |
| **verification-before-completion** | 완료 전 검증 | ⭐⭐ MEDIUM |
| **dispatching-parallel-agents** | 병렬 서브에이전트 | ⭐⭐ MEDIUM |

#### 통합 대상 (우선순위 HIGH)

```
backup/.superpowers/skills/
├── subagent-driven-development/  → 2단계 리뷰 (스펙 준수 → 코드 품질)
├── systematic-debugging/         → 4단계 근본원인 분석
├── using-git-worktrees/          → 격리 개발 환경
└── test-driven-development/      → TDD 강제 (RED-GREEN-REFACTOR)
```

---

### 2. klic-chobo - 초보자용 온보딩

**출처**: `backup/.klic-chobo/`

#### 핵심 스킬 (7개)

| 스킬 | 기능 | 통합 가치 |
|-----|------|----------|
| **socrates** | 21개 질문 기반 기획 | ⭐⭐⭐ HIGH |
| **tasks-generator** | 기획문서/코드 → TASKS.md | ⭐⭐⭐ HIGH |
| **project-bootstrap** | 에이전트 팀 구성 | ⭐⭐ MEDIUM |
| **design-linker** | Figma 디자인 연동 | ⭐ LOW |
| **deep-research** | 기술 리서치 자동화 | ⭐⭐ MEDIUM |
| **chrome-browser** | 브라우저 자동화 | ⭐ LOW |

#### Socrates 21질문 구조

```
Phase 1: 질문 단계 (Q1~Q21)
├── Q1-Q7: 핵심 기능 정의
├── Q7 완료 → 세렌디피티 (8개 도메인 창의적 연결)
├── Q8-Q18: 세부 요구사항
└── Q19-Q21: 기술 스택 선택

Phase 2: 문서 생성 (6개)
├── 01-prd.md
├── 02-trd.md
├── 03-user-flow.md
├── 04-database-design.md
├── 05-design-system.md
└── 07-coding-convention.md

Phase 3: Tasks Generator 호출
└── 06-tasks.md (TDD, Git Worktree, Phase 규칙 적용)
```

---

### 3. bkit - PDCA 방법론

**출처**: `backup/.bkit-claude-code/`

#### 핵심 스킬

| 스킬 | 기능 | 통합 가치 |
|-----|------|----------|
| **development-pipeline** | 9단계 개발 파이프라인 | ⭐⭐⭐ HIGH |
| **pdca-methodology** | Plan-Do-Check-Act 사이클 | ⭐⭐ MEDIUM |
| **phase-1~9** | 단계별 상세 가이드 | ⭐⭐ MEDIUM |
| **starter/dynamic/enterprise** | 프로젝트 레벨별 가이드 | ⭐⭐ MEDIUM |

#### 9단계 파이프라인

```
Phase 1: Schema/Terminology → 데이터 구조, 도메인 용어
Phase 2: Coding Convention  → 코드 작성 규칙
Phase 3: Mockup Development → HTML/CSS/JS + JSON 검증
Phase 4: API Design/Impl    → 백엔드 API + Zero Script QA
Phase 5: Design System      → 컴포넌트 시스템
Phase 6: UI Implementation  → 실제 UI + API 연동
Phase 7: SEO/Security       → 검색 최적화 + 보안
Phase 8: Review             → 아키텍처/컨벤션 검증
Phase 9: Deployment         → 프로덕션 배포
```

#### PDCA 적용 방식

```
❌ 잘못된 이해: 전체 Pipeline을 PDCA에 매핑
✅ 올바른 이해: 각 Phase 내에서 PDCA 사이클 실행

Phase N
├── Plan: 이번 Phase 계획
├── Design: 상세 설계
├── Do: 실행/구현
├── Check: 검증/리뷰
└── Act: 확인 후 다음 Phase
```

---

### 4. moai-adk - 에이전트 오케스트레이션

**출처**: `backup/.moai-adk/`

#### 핵심 기능

| 기능 | 설명 | 통합 가치 |
|-----|------|----------|
| **Alfred 오케스트레이터** | 요청 분석 → 라우팅 → 실행 → 보고 | ⭐⭐ MEDIUM |
| **TRUST 5 프레임워크** | Tested, Readable, Unified, Secured, Trackable | ⭐⭐⭐ HIGH |
| **DDD 사이클** | ANALYZE → PRESERVE → IMPROVE | ⭐⭐⭐ HIGH |
| **Progressive Disclosure** | 3레벨 스킬 로딩 (67% 토큰 절감) | ⭐⭐⭐ HIGH |
| **/moai:loop** | 자율 반복 수정 | ⭐⭐ MEDIUM |
| **/moai:fix** | 빠른 수정 자동화 | ⭐⭐ MEDIUM |

#### TRUST 5 프레임워크

```
T - Test-first       : 테스트 먼저 작성
R - Readable         : 읽기 쉬운 코드
U - Unified          : 일관된 스타일
S - Secured          : 보안 검증
T - Trackable        : 추적 가능한 변경
```

#### DDD (Domain-Driven Development) 사이클

```
1. ANALYZE   : 기존 코드/동작 분석, 특성 테스트 작성
2. PRESERVE  : 동작 보존 확인, 회귀 테스트
3. IMPROVE   : 점진적 개선, 기존 테스트 통과 확인
```

---

## 🎯 Phase 8-11: 나머지 도구 통합

### Phase 8: Superpowers 핵심 스킬 통합

**대상**: HIGH 우선순위 4개 스킬

```bash
# 복사 명령어
mkdir -p GIDO/main-modules/gido/skills/superpowers
cp -r backup/.superpowers/skills/subagent-driven-development GIDO/main-modules/gido/skills/superpowers/
cp -r backup/.superpowers/skills/systematic-debugging GIDO/main-modules/gido/skills/superpowers/
cp -r backup/.superpowers/skills/using-git-worktrees GIDO/main-modules/gido/skills/superpowers/
cp -r backup/.superpowers/skills/test-driven-development GIDO/main-modules/gido/skills/superpowers/
```

**통합 후 구조**:
```
GIDO/main-modules/gido/skills/superpowers/
├── subagent-driven-development/
│   ├── SKILL.md
│   ├── implementer-prompt.md
│   ├── spec-reviewer-prompt.md
│   └── code-quality-reviewer-prompt.md
├── systematic-debugging/
│   ├── SKILL.md
│   ├── root-cause-tracing.md
│   ├── defense-in-depth.md
│   └── condition-based-waiting.md
├── using-git-worktrees/
│   └── SKILL.md
└── test-driven-development/
    └── SKILL.md
```

---

### Phase 9: klic-chobo 핵심 스킬 통합

**대상**: socrates, tasks-generator

```bash
# 복사 명령어
mkdir -p GIDO/main-modules/gido/skills/onboarding
cp -r backup/.klic-chobo/socrates GIDO/main-modules/gido/skills/onboarding/
cp -r backup/.klic-chobo/tasks-generator GIDO/main-modules/gido/skills/onboarding/
cp -r backup/.klic-chobo/references GIDO/main-modules/gido/skills/onboarding/
```

**통합 후 구조**:
```
GIDO/main-modules/gido/skills/onboarding/
├── socrates/
│   ├── SKILL.md
│   └── references/
│       ├── questions.md           # 21개 질문
│       ├── conversation-rules.md
│       ├── serendipity-domains.md # 8개 창의 도메인
│       └── templates/             # 6개 문서 템플릿
└── tasks-generator/
    ├── SKILL.md
    └── references/
        └── tasks-rules.md
```

---

### Phase 10: bkit 개발 파이프라인 통합

**대상**: development-pipeline, phase-1~9

```bash
# 복사 명령어
mkdir -p GIDO/main-modules/gido/skills/pipeline
cp backup/.bkit-claude-code/skills/development-pipeline/SKILL.md GIDO/main-modules/gido/skills/pipeline/
cp -r backup/.bkit-claude-code/skills/phase-* GIDO/main-modules/gido/skills/pipeline/
```

**통합 후 구조**:
```
GIDO/main-modules/gido/skills/pipeline/
├── SKILL.md                    # 9단계 파이프라인 개요
├── phase-1-schema/
├── phase-2-convention/
├── phase-3-mockup/
├── phase-4-api/
├── phase-5-design-system/
├── phase-6-ui-integration/
├── phase-7-seo-security/
├── phase-8-review/
└── phase-9-deployment/
```

---

### Phase 11: moai-adk 품질 프레임워크 통합

**대상**: TRUST 5, DDD 사이클

```bash
# 복사 명령어
mkdir -p GIDO/main-modules/gido/skills/quality
# TRUST 5 규칙 생성 (신규 작성)
# DDD 사이클 가이드 생성 (신규 작성)
```

**신규 작성 파일**:
```
GIDO/main-modules/gido/skills/quality/
├── trust-5.md                  # TRUST 5 프레임워크
├── ddd-cycle.md                # ANALYZE-PRESERVE-IMPROVE
└── progressive-disclosure.md   # 3레벨 스킬 로딩
```

---

## 📋 전체 통합 실행 계획

| Phase | 출처 | 대상 | 파일 수 | 상태 |
|-------|------|------|--------|------|
| 1-7 | ECC | agents, rules, hooks, skills | ~23 | ✅ 완료 |
| 8 | Superpowers | 8개 핵심 스킬 | ~20 | ✅ 완료 |
| 9 | klic-chobo | socrates, tasks-generator | ~25 | ✅ 완료 |
| 10 | bkit | development-pipeline, phase-1~9, PDCA | ~35 | ✅ 완료 |
| 11 | moai-adk | TRUST 5, DDD (신규 작성) | ~3 | ✅ 완료 |

**총 통합 파일**: 140개 ✅

---

## 🔧 통합 후 GIDO 최종 구조

```
GIDO/main-modules/gido/
├── commands/                    # 슬래시 커맨드
├── skills/
│   ├── dev-*.md                # 기존 개발 스킬
│   ├── spec-*.md               # 기존 스펙 스킬
│   ├── backend-patterns.md     # ECC
│   ├── frontend-patterns.md    # ECC
│   ├── coding-standards.md     # ECC
│   ├── tdd-workflow/           # ECC
│   ├── security-review/        # ECC
│   ├── superpowers/            # [NEW] Superpowers 핵심
│   │   ├── subagent-driven-development/
│   │   ├── systematic-debugging/
│   │   ├── using-git-worktrees/
│   │   └── test-driven-development/
│   ├── onboarding/             # [NEW] klic-chobo
│   │   ├── socrates/
│   │   └── tasks-generator/
│   ├── pipeline/               # [NEW] bkit 파이프라인
│   │   └── phase-1~9/
│   └── quality/                # [NEW] moai-adk 품질
│       ├── trust-5.md
│       └── ddd-cycle.md
├── agents/                      # ECC 에이전트
├── rules/                       # ECC 규칙
├── hooks/                       # ECC 훅
├── schemas/
└── templates/
```

---

## ✅ 전체 검증 체크리스트

### Phase 1-7 (ECC) - 완료
- [x] agents/ 디렉토리 생성 및 9개 에이전트 복사
- [x] rules/ 디렉토리 생성 및 8개 규칙 복사
- [x] hooks/ 디렉토리 생성 및 hooks.json 복사
- [x] skills/에 ECC 스킬 병합
- [x] README.md 업데이트

### Phase 8-11 (나머지 도구) - ✅ 완료 (2026-01-24)
- [x] superpowers/ 8개 핵심 스킬 복사
- [x] onboarding/ socrates, tasks-generator 복사
- [x] pipeline/ 9단계 파이프라인 + PDCA 복사
- [x] quality/ TRUST 5, DDD 작성
- [x] README.md 업데이트
- [x] 전체 140개 파일 통합 완료
