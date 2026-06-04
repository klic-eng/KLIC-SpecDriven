# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 스킬 실행 규칙 (CRITICAL)

**직접 스킬 호출 시 추가 스킬 로드 금지**

사용자가 `/gido:fde:brainstorm`, `/gido:tdd` 등 특정 스킬/커맨드를 직접 호출할 때:

1. 해당 스킬 **하나만** 로드하고 즉시 실행한다
2. `using-superpowers`의 "추가 스킬 탐색" 루프를 **건너뛴다**
3. `find-skills`, `gido:tools:list`, 또는 다른 스킬을 먼저 로드하지 않는다
4. `claude-code-guide` 같은 존재하지 않는 스킬을 환각하지 않는다

**근거**: 사용자가 특정 커맨드를 직접 입력한 것은 이미 스킬을 선택했다는 명시적 의사표현이다.

```
✅ CORRECT: /gido:fde:brainstorm → Skill(gido:fde:brainstorm) 로드 → 실행
❌ WRONG:   /gido:fde:brainstorm → Skill(using-superpowers) → Skill(find-skills) → Skill(gido:tools:list) → ...
```

## 프로젝트 개요

**GIDO CLI** (Get It Done with Order)는 Rust로 작성된 스펙 주도 개발 도구입니다. EARS (Easy Approach to Requirements Syntax) + RFC 2119 표기법을 사용하여 명시적인 요구사항 기반 개발을 지원합니다.

> **`AGENTS.md` 동기화 (CRITICAL)**: 저장소 루트의 `AGENTS.md`(Codex용)는 이 `CLAUDE.md`의 정확한 미러입니다 — `Claude Code`↔`Codex` 단어 치환만 다릅니다. 이 파일의 비치환 내용을 수정하면 `AGENTS.md`도 함께 갱신해야 두 파일이 드리프트하지 않습니다.

## 빌드 및 테스트

**모든 Cargo 명령어는 `GIDO/` 디렉토리에서 실행해야 합니다.**

```bash
# Rust 백엔드 (GIDO/ 디렉토리에서)
cd GIDO
cargo build                              # 개발 빌드
cargo build --release                    # 프로덕션 빌드
./scripts/build-and-install.sh           # 빌드 후 전역 gido 자동 업데이트
./scripts/build-and-install.sh --release # 릴리즈 빌드 + 전역 업데이트
cargo run -- <command>                   # CLI 직접 실행

# 테스트
cargo test                               # 전체 테스트
cargo test test_spec_validation          # 특정 테스트 함수
cargo test --lib commands::spec          # 특정 모듈
cargo test -- --nocapture                # stdout 출력 보기
cargo test --test <filename>             # 특정 테스트 파일

# 린트
cargo fmt --check                        # 포맷 검사
cargo clippy -- -D warnings              # 린트 (경고를 에러로)

# 웹 프론트엔드 (GIDO/web/ 디렉토리에서)
cd GIDO/web
bun install && bun run build             # 프로덕션 빌드 → dist/
bun run dev                              # 개발 서버 (http://localhost:5173)
bun run lint                             # ESLint + TypeScript 검사
bun run test                             # Vitest 테스트 실행
bun run test:coverage                    # 커버리지 포함 테스트
```

### 전체 빌드 (웹 변경 시 필수)

웹 대시보드는 `include_dir!` 매크로로 컴파일 타임에 바이너리에 임베드됩니다:
```bash
cd GIDO/web && bun run build && cd .. && cargo build --release
```

## 환경 설정

- `main.rs`가 시작 시 `dotenvy::dotenv().ok()`로 `.env` 파일을 로드 — LLM API 키(`ANTHROPIC_API_KEY`, `OPENAI_API_KEY` 등)는 `.env`에 설정
- 서브커맨드 없이 `gido`만 실행하면 `spec list`가 기본 동작 (웹 대시보드 아님)

## 핵심 아키텍처 원칙

### .gido 디렉토리 경로 접근

**중요**: `.gido/`는 **프로젝트 루트**에 위치하며, `gido_paths.rs` 모듈을 통해 접근해야 합니다.

```rust
// ✅ 올바른 방법 - gido_paths 모듈 사용
use crate::gido_paths;
let specs_dir = gido_paths::specs_dir();
let config_file = gido_paths::constitution_toml();

// ❌ 피해야 할 방법 - 하드코딩된 경로
let specs_dir = PathBuf::from(".gido/specs");
```

**예외**: `init.rs`, `utils.rs`, `installers/`는 `.gido/`를 생성하는 초기화 코드이므로 `.join(".gido")` 사용이 허용됩니다.

### 경로 발견 메커니즘

`gido_paths.rs`는 다음 순서로 `.gido/` 디렉토리를 찾습니다:
1. `GIDO_HOME` 환경변수
2. CWD에서 상위로 10레벨까지 탐색
3. GIDO CLI 자체의 `.gido/`는 스펙이 없으면 건너뜀

### 플러그인 개발 워크플로우 (CRITICAL)

**이 프로젝트는 GIDO CLI 자체를 개발하는 저장소다.** 플러그인 변경은 반드시 `GIDO/` 에서 시작하여 `.gido/`로 전파한다. 역방향(`.gido/` → `GIDO/`)은 절대 금지.

```
GIDO/marketplace/plugins/gido/   ← 개발 원본 (여기서만 편집)
        ↓  (동기화)
.gido/plugins/gido/              ← 설치 미러 (편집 금지, 동기화 결과물)
        ↓  (설치)
~/.claude/plugins/cache/gido-marketplace/gido/0.3.0/   ← Claude Code 캐시
```

드리프트 검증:
```bash
cd GIDO && bash scripts/check-plugin-drift.sh
```

**pre-commit 훅 자동 동작**: `commands/` 변경 시 훅이 자동으로 `skills/` 동기화를 수행하고 commit에 포함시킨다.

### 플러그인 파일 구조 규칙

| 유형 | 경로 패턴 | name 필드 |
|------|----------|-----------|
| **skill** | `skills/스킬명/SKILL.md` 또는 `skills/카테고리/서브스킬/SKILL.md` | `name: fde:brainstorm`, `name: code:tdd` (플러그인 접두사 제외, 전체 경로) |
| **command (단일)** | `commands/커맨드.md` | `name: gido:커맨드` |
| **command (계층형)** | `commands/카테고리/서브.md` | `name: gido:카테고리:서브` (예: `gido:spec:new`) |
| **agent** | `agents/에이전트명.md` (flat 파일) | — |

- `skills/` 루트에 `SKILL.md` 금지 — 하위 스킬 탐색 전체 차단됨
- `commands/` 하위 디렉토리는 계층형 슬래시 커맨드(`/gido:카테고리:서브`)를 정의할 때만 허용. 디렉토리 내부에는 .md 파일만 두고, `name` 필드는 전체 슬래시 경로로 작성한다 (예: `commands/spec/new.md` → `name: gido:spec:new`)
- 동일 이름의 flat 파일과 디렉토리가 공존할 수 있다 (예: `commands/spec.md` + `commands/spec/`). flat은 카테고리 단독 호출, 디렉토리 내부는 서브커맨드로 해석된다
- `debug/` 는 `.gitignore` 에 걸릴 수 있으므로 `git add -f` 필요

### FDE 플러그인 동기화 위치 (7곳)

`fde:*` 스킬/커맨드 수정 시 7곳 모두 동기화:

```
GIDO/marketplace/plugins/gido/commands/fde/     ← 개발 원본 (commands)
GIDO/marketplace/plugins/gido/skills/fde/       ← 개발 원본 (skills, name: fde:*)
.gido/plugins/gido/commands/fde/                ← 미러
.gido/plugins/gido/skills/fde/                  ← 미러
~/.claude/plugins/cache/.../commands/fde/       ← Claude Code 캐시
~/.claude/plugins/cache/.../skills/fde/         ← Claude Code 캐시
~/.claude/plugins/cache/.../.claude-plugin/skills/fde/  ← Claude Code 캐시
```

**주의**: `_vendor/fde/` CSS 파일 목록 — `layout.css` 없음, `typography.css` 사용. 정확한 목록은 `_vendor/fde/MANIFEST.md` 참조.

**CRLF 주의**: `/mnt/d/` 경로 파일은 Windows 줄바꿈(CRLF). `sed '$'` 앵커 불일치 주의. 변환:
```bash
sed 's/\r//' file | sed 's/pattern/replace/'
```

### 템플릿 변수 명명 규칙

모든 템플릿은 **한국어 변수명**을 사용합니다:

| 변수 | 설명 | 예시 |
|------|------|------|
| `{{스펙명}}` | 스펙 식별자 (kebab-case) | `user-auth` |
| `{{기능명}}` | 기능 표시 이름 | `User Authentication` |
| `{{날짜}}` | 생성 날짜 (YYYY-MM-DD) | `2026-02-11` |
| `{{프로젝트명}}` | 프로젝트 식별자 | `my-project` |

### 티어 아이콘 시스템

| 티어 | 아이콘 | 색상 | 우선순위 |
|------|--------|------|----------|
| MVP | 🟢 | 녹색 | 1순위 (반드시 구현) |
| Core | 🔵 | 파란색 | 2순위 (첫 릴리스) |
| Product | 🟡 | 노란색 | 3순위 (향후 릴리스) |
| RFP | 🔴 | 빨간색 | 4순위 (향후 고려) |

## 주요 CLI 명령어 (v0.2.0+)

### 새로운 계층적 명령 구조

```bash
# === 스펙 관리 ===
gido spec new <name>              # 새 스펙 생성
gido spec edit <name>             # 스펙 편집
gido spec validate                # 스펙 검증

# === 코드 관리 ===
gido code create <spec>           # 스펙에서 코드 생성 (TDD)
gido code review [target]         # 코드 검토
gido code fix [name]              # 코드 수정

# === 검사/검증 ===
gido check compliance <file>      # AI 기본법 준수 검사
gido check quality <path>         # 코드 품질 검사
gido check security <path>        # 보안 검사
gido check spec [name]            # 스펙 검증
gido check invariants <path>      # K-INV-001~007 구조적 불변성 검사

# === 분석 ===
gido analyze gap <spec>           # 갭 분석
gido analyze impact <spec>        # 영향 분석
gido analyze reverse <path>       # 코드→스펙 추출
gido analyze sync [spec]          # 동기화 상태 분석
gido analyze diff <spec>          # 변경사항 비교
gido analyze mapping [spec]       # 스펙-코드 매핑

# === 유틸리티 ===
gido util search <keyword>        # 스펙 검색
gido util list [target]           # 목록 조회
gido util export <spec>           # 내보내기

# === 프로젝트 관리 ===
gido project init <name>          # 프로젝트 초기화 (CLI)
gido project status               # 프로젝트 상태 확인 (CLI)
# 슬래시 커맨드 (스킬, CLI 미노출):
# /gido:project:plan <spec>       # 티어별 구현 계획
# /gido:project:implement <spec>  # 순차적 TDD 구현

# === MUSE (자기 개선 엔진) ===
gido muse init                    # MUSE 메모리 초기화
gido muse list                    # MUSE 파일 목록
gido muse suggest                 # 개선 제안 생성

# === Sponte (자율 실험 루프) ===
gido sponte setup --track <spec|code>  # 인터랙티브 셋업
gido sponte run --track <spec|code>    # 실험 사이클 시작 (NEVER STOP)
gido sponte run --track code --strategy # 실험 + 전략 자동 전환
gido sponte strategy --track <spec|code> # 전략 사이클 1회
gido sponte resume --track <spec|code> # 세션 이어받기
gido sponte status                     # 양 트랙 상태 요약
gido sponte report                     # 실험 히스토리 보고서
gido sponte query --track <spec|code> --failures/--confirmed/--hypotheses

# === Hooks (이벤트 자동화) ===
gido hooks list                   # 등록된 훅 목록
gido hooks register <id>          # 훅 등록
gido hooks run <id>               # 훅 실행

# === Harness (코드 레벨 불변량 강제) ===
# scalar-loop 인사이트 기반 — sealed file SHA-256 pinning + precondition gate + scope enforcement
gido harness check [--config <path>]  # 전제조건 게이트 실행
gido harness seal <files...>          # 파일 SHA-256 실링
gido harness verify                   # 실링 무결성 검증
gido harness results                  # 결과 TSV 조회

# === Copula (지식 축적 엔진) ===
# 스펙/코드/의사결정/규칙을 지식 그래프로 축적·검색
gido copula search <query>        # 지식 검색
gido copula health                # 건강 점수 확인
gido copula stats                 # 통계 정보
gido copula index                 # 인덱싱 실행

# === Lex (임시 lex 강제 검사) ===
gido lex check [spec] [--staged]  # lex enforcement 검사 (--staged: 스테이징 파일만)

# === Auth (LLM 제공자 인증) ===
gido auth login <provider>        # 브라우저/Device Code 로그인 (예: openai)
gido auth logout <provider>       # 로그아웃
gido auth status                  # 인증 상태 확인
```

### 레거시 명령어 (v0.4.0에서 제거 예정)

| 구 명령어 | 신 명령어 |
|----------|----------|
| `gido amen <spec>` | `gido code create <spec>` |
| `gido compliance check` | `gido check compliance` |
| `gido quality check` | `gido check quality` |
| `gido gap analyze` | `gido analyze gap` |
| `gido impact` | `gido analyze impact` |
| `gido search` | `gido util search` |
| `gido list` | `gido util list` |
| `gido export` | `gido util export` |
| `gido autofix fix` | `gido code fix` |
| `gido sync` | `gido analyze sync` |
| `gido diff` | `gido analyze diff` |
| `gido reverse` | `gido analyze reverse` |

## MUSE (자기 개선 엔진)

MUSE는 코드베이스를 분석하여 학습된 패턴을 스킬, 규칙, 훅으로 자동 생성하는 시스템입니다.

### 아키텍처

```
.gido/muse/
├── memory.md              # 학습된 패턴 요약
├── skills/                # 자동 생성된 스킬 (muse:skill:* 형식)
└── templates/             # 스킬 생성 템플릿
```

### MUSE 워크플로우

```bash
gido muse analyze   # 코드베이스 분석 → instincts 추출
gido muse suggest   # 학습된 패턴으로 스킬/규칙/훅 제안
gido muse list      # MUSE 메모리 확인
```

## 아키텍처

### 디렉토리 구조

```
.gido/                           # 프로젝트 루트 (gido_paths.rs로 자동 탐색)
├── specs/                       # 스펙 파일 저장소
├── config/                      # constitution.toml 등
├── mappings/                    # 스펙-코드 매핑
├── plugins/                     # 플러그인
│   └── gido/                    # GIDO 내장 플러그인
│       ├── rules/               # 개발 규칙 (헌법)
│       ├── skills/              # 스킬 문서
│       ├── templates/           # 스펙 템플릿
│       └── hooks/               # 훅 스크립트
├── templates/                   # (레거시) 스펙 템플릿
├── data/                        # 프로젝트 데이터
│   ├── hada/                    # HADA 검토 결과
│   ├── trends/                  # 품질 추이 데이터
│   └── muse/                    # MUSE 메모리
├── hooks/                       # 이벤트 훅
└── web.pid                      # 웹 서버 PID
GIDO/
├── src/
│   ├── main.rs                  # CLI 엔트리포인트
│   ├── gido_paths.rs            # .gido 경로 중앙 관리 ⭐
│   ├── cli.rs                   # clap 명령어 정의
│   ├── commands/                # 서브커맨드 핸들러
│   │   ├── spec/                # 스펙 CRUD
│   │   ├── code.rs              # 코드 생성/검토/수정
│   │   ├── check.rs             # 품질/보안/준수 검사
│   │   ├── analyze.rs           # 분석 도구
│   │   ├── project/             # 프로젝트 관리
│   │   ├── web/                 # Axum 웹서버
│   │   ├── amen/                # 코드 생성 (레거시)
│   │   ├── autofix.rs           # LLM 자동 수정
│   │   ├── gap.rs               # 갭 분석 (레거시)
│   │   └── ...
│   ├── analyzers/               # 코드 분석기
│   │   ├── spec_trust5.rs       # TRUST+ 품질 분석
│   │   ├── treesitter.rs        # Python, TS, JS, Go, Java
│   │   ├── rust_analyzer.rs     # Rust (syn 기반)
│   │   └── binary.rs            # ELF/PE/Mach-O (goblin)
│   ├── compliance/              # AI 기본법 준수 검사
│   ├── llm/                     # Claude/OpenAI/Gemini API
│   ├── sponte/              # 자율 실험 루프 엔진
│   ├── i18n.rs                  # 다국어 지원
│   └── ...
└── web/                         # React 19 + Vite + Tailwind 4
    └── src/
        ├── pages/               # 라우트별 페이지
        ├── components/          # 재사용 컴포넌트
        │   ├── common/          # MarkdownRenderer 등
        │   ├── specs/           # TierBadge, StatusBadge
        │   └── diagram/         # D3/Cytoscape/ReactFlow
        ├── api/                 # REST API 클라이언트
        └── hooks/               # 커스텀 React 훅
```

### 핵심 모듈

| 모듈 | 역할 | 주요 함수/타입 |
|------|------|----------------|
| `gido_paths.rs` | .gido 경로 중앙 관리 | `specs_dir()`, `gido_dir()`, `config_dir()` |
| `commands/spec/` | 스펙 CRUD | `handle_spec()`, `validate_spec()` |
| `commands/web/` | Axum 서버 | `start_server()`, `build_router()` |
| `analyzers/spec_trust5.rs` | TRUST+ 분석 | `analyze_spec_trust5()` |
| `compliance/` | AI 기본법 준수 | `check_pii()`, `check_deepfake()` |
| `llm/` | LLM API 호출 | `call_claude()`, `stream_response()` |
| `hada_types.rs` | HADA 검토 타입 | `HadaReview`, `ReviewPhase`, `Persona` |
| `hada_agents.rs` | HADA 페르소나 에이전트 | `AnalystAgent`, `CriticAgent`, `SynthesizerAgent` |
| `lacuna/` | 메타-분석 엔진 | (lib.rs에서 pub export) |
| `hooks/` | 이벤트 훅 시스템 | (lib.rs에서 pub export) |
| `muse/` | 자기 개선 엔진 | `InstinctStore`, `SkillGenerator`, `ContextService` |
| `sponte/` | 자율 실험 루프 (31 모듈) | `Track`, `Verdict`, `Memory`, `orchestrator`, `dispatch`, `scaffold`, `metric`, `mem` |
| `harness/` | 코드 레벨 불변량 강제 | `HarnessConfig`, `HarnessResult`, `precondition`, `seal`, `scope` |
| `lex/` | lex 계약/게이트 검사 | `contract`, `gate`, `constraints`, `adapters` |
| `commands/copula/` | 지식 축적 그래프 엔진 | `search`, `health`, `stats`, `index` |

## 개발 규칙 (Constitution)

`.gido/config/constitution.toml`과 `.gido/plugins/gido/rules/`에 정의된 필수 규칙:

### GIDO 개발 규칙 (제9장)

| ID | 규칙 | 심각도 |
|----|------|--------|
| K-TDD-001 | 프로덕션 코드 전 테스트 먼저 작성 | CRITICAL |
| K-TDD-002 | 테스트 없이 머지 금지 | CRITICAL |
| K-TDD-003 | 테스트 일괄 작성 금지 (종단반복 원칙) | HIGH |
| K-SPEC-001 | requirements.md에 없는 기능 구현 금지 | CRITICAL |
| K-SPEC-002 | EARS + RFC 2119 표기법 사용 | HIGH |
| K-SPEC-003 | 구현 범위는 목표 티어로 제한 | HIGH |
| K-SPEC-004 | 모든 스펙은 헌법 준수 요구사항 포함 | CRITICAL |
| K-SEC-001 | 시크릿 하드코딩 금지 | CRITICAL |
| K-SEC-002 | OWASP Top 10 취약점 방지 | CRITICAL |
| K-THINK-001 | AI는 모든 사고 과정을 영어로 수행 | CRITICAL |
| K-THINK-002 | 추론은 영어로, 출력은 사용자 언어로 | CRITICAL |

### K-LAW (한국 AI 기본법) 준수 (제10장)

| ID | 규칙 | 심각도 |
|----|------|--------|
| K-LAW_004 | AI 생성 콘텐츠 표시 | HIGH |
| K-LAW_024 | 주민번호 등 고유식별정보 입력 금지 | ABSOLUTE |
| K-LAW_025 | 계좌번호, 카드번호 입력 금지 | ABSOLUTE |
| K-LAW_026 | 고객 리스트(개인정보 포함) 입력 금지 | CRITICAL |
| K-LAW_030 | 내부 소스코드를 외부 AI에 그대로 입력 금지 | CRITICAL |

## 스펙 형식

### EARS + RFC 2119 표기법

```markdown
---
spec_id: "feature-name"
version: "1.0.0"
tier: "mvp|core|product|rfp"
status: "draft|review|approved|implemented"
---

🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 **MUST** 발급한다
```

### 요구사항 ID 체계

#### 1. 기능 및 아키텍처 (Functional & Architecture)

| 접두사 | 카테고리 | 설명 | 예시 |
|--------|----------|------|------|
| G-SFR | 기능 요구사항 | 시스템이 수행해야 할 구체적 기능 | G-SFR-AUTH-001 |
| G-ECR | 시스템/배포 | H/W, S/W 구성 및 도입 내역 | G-ECR-INFRA-001 |
| G-DAR | 데이터 요구사항 | DB 설계 및 데이터 이관 | G-DAR-USER-001 |
| G-SIR | 인터페이스 | 내·외부 연계 및 UI 편의성 | G-SIR-API-001 |

#### 2. 비기능 및 품질 (Non-Functional & Quality)

| 접두사 | 카테고리 | 설명 | 예시 |
|--------|----------|------|------|
| G-PER | 성능 | 처리 속도, 응답 시간, 가용성 | G-PER-API-001 |
| G-SER | 보안 | 기밀성, 암호화, 접근 통제 | G-SER-AUTH-001 |
| G-QUR | 품질 | 신뢰성, 호환성, 유지보수성 | G-QUR-REL-001 |
| G-STR | 표준 | 법령, 웹 표준, 프레임워크 준수 | G-STR-WEB-001 |
| G-COR | 제약조건 | 기술적 제약, 지식재산권 등 | G-COR-LIC-001 |

#### 3. 관리 및 지원 (Management & Operation)

| 접두사 | 카테고리 | 설명 | 예시 |
|--------|----------|------|------|
| G-TER | 테스트 | 단계별 테스트 계획 및 수행 | G-TER-AUTH-001 |
| G-PMR | 관리 | 일정, 인력, 위험 관리 | G-PMR-SCHED-001 |
| G-PSR | 지원 | 교육, 기술이전, 하자보수 | G-PSR-EDU-001 |

#### 4. 특수 목적 (Special Purpose)

| 접두사 | 카테고리 | 설명 | 예시 |
|--------|----------|------|------|
| G-COR-CONST | 헌법 준수 | GIDO 개발 규칙 준수 (K-TDD-001 등) | G-COR-CONST-001 |
| G-SNR-PERF | 성능 | 시스템 성능 요구사항 | G-SNR-PERF-001 |
| G-SNR-SEC | 보안 | 시스템 보안 요구사항 | G-SNR-SEC-001 |
| G-SNR-REL | 신뢰성 | 시스템 신뢰성 요구사항 | G-SNR-REL-001 |
| G-UIR | UI 요구사항 | 사용자 인터페이스 요구사항 | G-UIR-001 |
| G-BIR-API | API 요구사항 | API 인터페이스 요구사항 | G-BIR-API-001 |

## 웹 대시보드

### 서버 실행

```bash
gido                              # 웹 대시보드 시작 (포트 5555)
gido web start --port 3000        # 포트 지정
gido web stop                     # 서버 중지
```

### 개발 모드

```bash
# 프론트엔드 HMR 개발 서버 (포트 5173)
cd GIDO/web && bun run dev

# 백엔드 API만 실행 (별도 터미널)
cd GIDO && cargo run -- web start
```

**주의**: 개발 시 Vite는 5173, 프로덕션 Axum은 5555 포트 사용

### 주요 REST API

| Method | Endpoint | 설명 |
|--------|----------|------|
| GET | /api/specs | 스펙 목록 |
| GET | /api/specs/{id} | 스펙 상세 |
| POST | /api/specs | 스펙 생성 |
| DELETE | /api/specs/{id} | 스펙 삭제 |
| GET | /api/specs/{id}/gap | 갭 분석 |
| GET | /api/specs/{id}/validate | 스펙 검증 |
| POST | /api/autofix/fix | 자동 수정 실행 |
| POST | /api/assistant/chat | 자연어 명령 처리 |
| GET | /api/constitution | 헌법 준수 현황 |

## 커밋 컨벤션

```
feat: 새 기능
fix: 버그 수정
refactor: 리팩토링
test: 테스트
docs: 문서
chore: 유지보수
```
