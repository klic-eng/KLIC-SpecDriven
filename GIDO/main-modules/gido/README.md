# GIDO

**기도(祈禱) - Spec-Driven Development CLI** - AI와 함께하는 명세 기반 개발 도구

## 개요

GIDO는 **Claude Code**와 함께 사용하도록 설계된 명세 기반 개발(Spec-Driven Development) CLI입니다. **슬래시 커맨드**를 통해 AI와 대화하며 명세를 작성하고, 코드를 구현합니다.

### 핵심 개념

| 용어 | 의미 |
|------|------|
| **기도(祈禱)** | 스펙/요구사항 문서 |
| **아멘** | 스펙을 코드로 변환 |
| **기도북** | 스펙 대시보드 |

### 기술 스택

- **EARS + RFC 2119**: 요구사항 표기법
- **TDD**: RED → GREEN → REFACTOR 사이클
- **Constitution**: 프로젝트 핵심 원칙

---

## 설치

### Claude Code 플러그인 (권장)

```bash
# Claude Code에서 플러그인 설치
/plugin install gido

# 또는 로컬 개발 모드
claude --plugin-dir ./GIDO/main-modules/gido
```

### Rust CLI (선택)

```bash
# Rust CLI 설치
cargo install gido

# 또는 소스에서 빌드
git clone https://github.com/gido-dev/gido.git
cd gido
cargo build --release
```

---

## 빠른 시작

```bash
# 1. Claude Code 실행
claude

# 2. 플러그인 설치 (최초 1회)
/plugin install gido

# 3. 워크플로우 시작
/gido:start

# 4. 21개 질문으로 기획 (비개발자)
/gido:plan

# 또는 직접 스펙 작성 (개발자)
/gido:spec new auth
```

---

## 전체 워크플로우

```
┌─────────────────────────────────────────────────────────────┐
│                   GIDO 슬래시 커맨드 워크플로우                │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  1. /gido:start     → 워크플로우 시작                       │
│     │                                                       │
│     ▼                                                       │
│  2. /gido:spec      → 스펙(기도) 작성 (EARS + RFC 2119)     │
│     │                                                       │
│     ▼                                                       │
│  3. /gido:plan      → 구현 계획 수립                        │
│     │                                                       │
│     ▼                                                       │
│  4. /gido:amen      → TDD 기반 코드 생성 (아멘)             │
│     │                                                       │
│     ▼                                                       │
│  5. /gido:review    → 코드 리뷰                             │
│     │                                                       │
│     ▼                                                       │
│  6. /gido:verify    → 최종 검증                             │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 슬래시 커맨드 (통합 네임스페이스)

> **모든 명령어는 `/gido:*` 형식으로 통일**
> 상세: [COMMAND-MAP.md](./COMMAND-MAP.md)

### 핵심 워크플로우 (`/gido:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:start` | 통합 진입점 |
| `/gido:plan` | 21개 질문 기획 (비개발자) |
| `/gido:spec` | 스펙(기도) 작성 |
| `/gido:amen` | TDD 구현 |
| `/gido:validate` | 스펙 검증 |
| `/gido:progress` | 기도북 |
| `/gido:help` | 도움말 |

### 개발 도구 (`/gido:dev:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:dev:tdd` | TDD 사이클 관리 |
| `/gido:dev:implement` | 순차 구현 |
| `/gido:dev:review` | 2단계 코드 리뷰 |
| `/gido:dev:verify` | 최종 검증 |
| `/gido:dev:worktree` | Git Worktree 격리 개발 |

### 문제 해결 (`/gido:fix:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:fix:build` | 빌드 오류 수정 |
| `/gido:fix:debug` | 4단계 체계적 디버깅 |
| `/gido:fix:auto` | 자동 수정 루프 |

### 아이디어/기획 (`/gido:idea:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:idea:brainstorm` | 아이디어 탐색 |
| `/gido:idea:hada` | 10개 도메인 창의적 연결 |
| `/gido:idea:tasks` | 기획 → 태스크 자동 생성 |

### 품질 관리 (`/gido:quality:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:quality:trust` | TRUST 5 검증 |
| `/gido:quality:ddd` | DDD 사이클 실행 |
| `/gido:quality:security` | 보안 분석 |

### 9단계 파이프라인 (`/gido:phase:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:phase:1` ~ `/gido:phase:9` | Schema → Deployment |

### 에이전트 (`/gido:agent:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:agent:planner` | 구현 계획 |
| `/gido:agent:architect` | 시스템 설계 |
| `/gido:agent:tdd` | TDD 가이드 |
| `/gido:agent:reviewer` | 코드 리뷰 |
| `/gido:agent:security` | 보안 리뷰 |

### 브라우저 (`/gido:browser:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:browser:open` | 브라우저 열기 |
| `/gido:browser:click` | 요소 클릭 |
| `/gido:browser:snapshot` | 스냅샷 |

### 프레임워크 스킬 (`/gido:skill:*`)

| 커맨드 | 설명 |
|--------|------|
| `/gido:skill:react` | React 패턴 |
| `/gido:skill:svelte` | Svelte 패턴 |
| `/gido:skill:sveltekit` | SvelteKit 패턴 |

---

## 스펙 형식 (EARS + RFC 2119)

```markdown
## 요구사항

AUTH-001: 로그인
WHEN 사용자가 유효한 자격증명을 제출하면
THE SYSTEM SHALL JWT 토큰을 반환해야 한다 (MUST)
```

### RFC 2119 키워드

| 키워드 | 의미 |
|--------|------|
| **MUST/SHALL** | 절대 필수 |
| **SHOULD** | 권장 (예외 허용) |
| **MAY** | 선택적 |

---

## 디렉토리 구조

```
your-project/
├── .gido/
│   ├── constitution.toml    # 프로젝트 헌법
│   ├── preferences.toml     # 사용자 설정
│   └── config/              # 설정 파일
│
├── .specs/                  # 스펙 문서
│   └── <feature>/
│       ├── requirements.md  # 요구사항 (EARS + RFC 2119)
│       ├── design.md        # 설계 문서
│       └── tasks.md         # 태스크 목록
│
└── .claude/
    ├── commands/gido/       # GIDO 슬래시 커맨드
    ├── skills/gido/         # GIDO 스킬
    └── agents/              # 에이전트
```

### GIDO 모듈 구조 (main-modules/gido/)

```
main-modules/gido/
├── commands/                # 슬래시 커맨드
├── skills/                  # 스킬
│   ├── dev-*.md            # 개발 스킬
│   ├── spec-*.md           # 스펙 스킬
│   ├── backend-patterns.md # 백엔드 패턴
│   ├── frontend-patterns.md # 프론트엔드 패턴
│   ├── coding-standards.md # 코딩 표준
│   ├── tdd-workflow/       # TDD 워크플로우
│   ├── security-review/    # 보안 리뷰
│   ├── superpowers/        # Superpowers 스킬 (8개)
│   │   ├── subagent-driven-development/
│   │   ├── systematic-debugging/
│   │   ├── using-git-worktrees/
│   │   ├── test-driven-development/
│   │   ├── brainstorming/
│   │   ├── dispatching-parallel-agents/
│   │   ├── executing-plans/
│   │   └── verification-before-completion/
│   ├── onboarding/         # 온보딩 스킬
│   │   ├── socrates/       # 21개 질문
│   │   └── tasks-generator/
│   ├── pipeline/           # 9-Phase 파이프라인
│   │   ├── development-pipeline/
│   │   ├── phase-1-schema/
│   │   ├── phase-2-convention/
│   │   ├── phase-3-mockup/
│   │   ├── phase-4-api/
│   │   ├── phase-5-design-system/
│   │   ├── phase-6-ui-integration/
│   │   ├── phase-7-seo-security/
│   │   ├── phase-8-review/
│   │   ├── phase-9-deployment/
│   │   └── philosophy/     # PDCA 방법론
│   └── quality/            # 품질 프레임워크
│       ├── TRUST5.md       # TRUST 5 프레임워크
│       ├── DDD.md          # DDD 사이클
│       └── quality.yaml    # 품질 설정
├── agents/                  # 에이전트 (9개)
│   ├── planner.md
│   ├── architect.md
│   ├── tdd-guide.md
│   ├── code-reviewer.md
│   ├── security-reviewer.md
│   └── ...
├── rules/                   # 품질 규칙 (8개)
│   ├── security.md
│   ├── testing.md
│   ├── coding-style.md
│   └── ...
├── hooks/                   # 자동화 훅
│   └── hooks.json
├── schemas/                 # 스키마
└── templates/               # 템플릿
```

---

## CLI 명령어

```bash
gido init                    # 프로젝트 초기화
gido init -w all             # 모든 워크플로우 설치
gido validate                # 스펙 검증
gido validate --ci           # CI 모드
```

---

## 에이전트 (Agents)

`main-modules/gido/agents/`에 위치한 전문 에이전트들입니다.

### 사용 가능한 에이전트

| 에이전트 | 용도 | 자동 호출 조건 |
|---------|------|--------------|
| **planner** | 구현 계획 수립 | 복잡한 기능 요청 |
| **architect** | 시스템 설계 | 아키텍처 결정 |
| **tdd-guide** | TDD 가이드 | 새 기능, 버그 수정 |
| **code-reviewer** | 코드 리뷰 | 코드 작성 후 |
| **security-reviewer** | 보안 분석 | 커밋 전 |
| **build-error-resolver** | 빌드 오류 해결 | 빌드 실패 시 |
| **e2e-runner** | E2E 테스트 | Playwright 테스트 |
| **refactor-cleaner** | 데드 코드 정리 | 리팩토링 |
| **doc-updater** | 문서 업데이트 | 문서화 필요 시 |

### 병렬 실행 원칙

독립적인 작업은 항상 병렬로 실행:
- 보안 분석 + 성능 리뷰 + 타입 체크 동시 실행

---

## 품질 규칙 (Rules)

`main-modules/gido/rules/`에 위치한 규칙들입니다.

### CRITICAL (위반 시 차단)
- `security.md` - 하드코딩된 시크릿 금지, 입력 검증 필수
- `testing.md` - 테스트 없는 코드 금지

### HIGH (수정 권장)
- `coding-style.md` - 불변성 패턴, 파일당 800줄 이하
- `agents.md` - 에이전트 사용 가이드

### MEDIUM
- `git-workflow.md` - 커밋 형식, PR 프로세스
- `patterns.md` - API 응답 형식
- `performance.md` - 모델 선택, 컨텍스트 관리
- `hooks.md` - 훅 문서화

---

## 훅 (Hooks)

`main-modules/gido/hooks/hooks.json`에 정의된 자동화 훅입니다.

### PreToolUse
- dev 서버 tmux 강제
- git push 전 리뷰 일시정지
- 불필요한 .md 파일 생성 차단

### PostToolUse
- PR 생성 후 URL 로깅
- JS/TS 파일 자동 포맷팅
- TypeScript 타입 체크
- console.log 경고

### Stop
- 세션 종료 전 console.log 감사

---

## Superpowers 스킬

`main-modules/gido/skills/superpowers/`에 위치한 고급 스킬들입니다.

### 핵심 스킬

| 스킬 | 설명 |
|------|------|
| **subagent-driven-development** | 2단계 리뷰 (스펙 준수 → 코드 품질) |
| **systematic-debugging** | 4단계 근본 원인 분석 |
| **using-git-worktrees** | 격리된 병렬 개발 |
| **test-driven-development** | RED-GREEN-REFACTOR 사이클 |

### 보조 스킬

| 스킬 | 설명 |
|------|------|
| **brainstorming** | 아이디어 탐색 |
| **dispatching-parallel-agents** | 병렬 에이전트 실행 |
| **executing-plans** | 계획 실행 |
| **verification-before-completion** | 완료 전 검증 |

---

## 온보딩 스킬

`main-modules/gido/skills/onboarding/`에 위치한 비개발자/초보자용 스킬입니다.

### Socrates 21개 질문

| 단계 | 질문 영역 |
|------|----------|
| 1-7 | 프로젝트 정의 |
| 8-14 | 기술 요구사항 |
| 15-21 | 제약 조건 및 우선순위 |

**진입점:** `/gido:plan` (비개발자/초보자)

### Tasks Generator

스펙에서 자동으로 태스크 목록 생성:
- 의존성 순서대로 정렬
- 우선순위 자동 할당
- 체크리스트 형식 출력

---

## 9-Phase 파이프라인

`main-modules/gido/skills/pipeline/`에 위치한 개발 파이프라인입니다.

### 단계별 흐름

| Phase | 이름 | 설명 |
|-------|------|------|
| 1 | Schema | 데이터 스키마 설계 |
| 2 | Convention | 코딩 컨벤션 정의 |
| 3 | Mockup | UI/UX 목업 |
| 4 | API | API 설계 및 구현 |
| 5 | Design System | 디자인 시스템 |
| 6 | UI Integration | UI 통합 |
| 7 | SEO & Security | SEO 및 보안 |
| 8 | Review | 코드 리뷰 |
| 9 | Deployment | 배포 |

### PDCA 방법론

각 Phase 내에서 PDCA 사이클 적용:
- **Plan**: 계획 수립
- **Do**: 실행
- **Check**: 검증
- **Act**: 개선

---

## 품질 프레임워크

`main-modules/gido/skills/quality/`에 위치한 품질 시스템입니다.

### TRUST 5 원칙

| 원칙 | 설명 |
|------|------|
| **T**ested | 100% 테스트 커버리지 |
| **R**eadable | 가독성 높은 코드 |
| **U**nified | 일관된 스타일 |
| **S**ecured | 보안 검증 |
| **T**rackable | 변경 이력 추적 |

### DDD 사이클

```
ANALYZE → PRESERVE → IMPROVE
   ↑                    │
   └────────────────────┘
```

- **ANALYZE**: 기존 코드 분석
- **PRESERVE**: 동작 보존 (Characterization 테스트)
- **IMPROVE**: 점진적 개선

---

## Constitution 규칙

⚠️ 위반 시 실행 차단:

| 규칙 | 설명 |
|------|------|
| **TEST_001** | 테스트 먼저 작성 필수 |
| **TEST_002** | 테스트 없이 머지 금지 |
| **SPEC_001** | 스펙에 없는 기능 구현 금지 |
| **SEC_001** | 하드코딩된 시크릿 금지 |

---

## 라이선스

MIT License
