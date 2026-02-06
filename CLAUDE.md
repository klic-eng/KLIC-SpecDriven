# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 프로젝트 개요

**GIDO CLI** (Get It Done with Order)는 Rust로 작성된 스펙 주도 개발 도구입니다. EARS (Easy Approach to Requirements Syntax) + RFC 2119 표기법을 사용하여 명시적인 요구사항 기반 개발을 지원합니다.

## 빌드 및 테스트

**모든 Cargo 명령어는 `GIDO/` 디렉토리에서 실행해야 합니다.**

```bash
# Rust 백엔드 (GIDO/ 디렉토리에서)
cd GIDO
cargo build                              # 개발 빌드
cargo build --release                    # 프로덕션 빌드
cargo run -- <command>                   # CLI 직접 실행

# 테스트
cargo test                               # 전체 테스트
cargo test test_spec_validation          # 특정 테스트 함수
cargo test --lib commands::spec          # 특정 모듈
cargo test -- --nocapture                # stdout 출력 보기

# 린트
cargo fmt --check                        # 포맷 검사
cargo clippy -- -D warnings              # 린트 (경고를 에러로)

# 웹 프론트엔드 (GIDO/web/ 디렉토리에서)
cd GIDO/web
npm install && npm run build             # 프로덕션 빌드 → dist/
npm run dev                              # 개발 서버 (http://localhost:5173)
npm run lint                             # ESLint + TypeScript 검사
```

### 전체 빌드 (웹 변경 시 필수)

웹 대시보드는 `include_dir!` 매크로로 컴파일 타임에 바이너리에 임베드됩니다:
```bash
cd GIDO/web && npm run build && cd .. && cargo build --release
```

## 아키텍처

```
.gido/                           # 프로젝트 루트에 위치 (gido_paths.rs로 자동 탐색)
├── specs/                       # 스펙 파일 저장소
├── config/                      # constitution.toml 등
├── mappings/                    # 스펙-코드 매핑
├── plugins/                     # 플러그인
├── templates/                   # 스펙 템플릿
└── data/                        # 프로젝트 데이터
GIDO/
├── src/
│   ├── main.rs              # CLI 엔트리포인트 (clap derive)
│   ├── gido_paths.rs        # .gido 경로 중앙 관리 모듈
│   ├── commands/            # 30+ 서브커맨드 핸들러
│   │   ├── spec/            # 스펙 CRUD
│   │   ├── web/             # Axum 웹서버 + REST API
│   │   ├── compliance/      # AI 기본법 준수
│   │   ├── amen/            # 스펙→코드 생성
│   │   ├── reverse/         # 코드→스펙 추출
│   │   └── impact/          # 변경 영향 분석
│   ├── analyzers/           # 코드 분석기
│   │   ├── treesitter.rs    # Python, TS, JS, Go, Java
│   │   ├── rust_analyzer.rs # Rust (syn 기반)
│   │   └── binary.rs        # ELF/PE/Mach-O (goblin)
│   ├── compliance/          # PII, 딥페이크, 편향성 필터
│   ├── auto_fix/            # LLM 기반 스펙 자동 수정
│   └── llm/                 # Claude/OpenAI/Gemini API
└── web/                     # React 19 + Vite + Tailwind 4
```

### 핵심 데이터 흐름

1. `gido spec new` → `.gido/specs/{name}/requirements.md` 생성
2. `gido spec validate` → EARS 패턴 + RFC 2119 키워드 검증
3. `gido gap analyze` → 스펙 ↔ 코드 매치율 계산
4. `gido autofix fix` → LLM으로 스펙 자동 수정
5. `gido web start` → Axum 서버 (:5555) + 임베딩된 React SPA

## 웹 대시보드

### 서버 실행

```bash
gido                              # 웹 대시보드 시작 (기본, 포트 5555)
gido web start --port 3000        # 포트 지정
gido web start --host 0.0.0.0     # 외부 접근 허용
gido web stop                     # 서버 중지
```

### 개발 모드

```bash
# 프론트엔드 HMR 개발 서버 (포트 5173)
cd GIDO/web && npm run dev

# 백엔드 API만 실행 (별도 터미널)
cd GIDO && cargo run -- web start
```

**주의**: 개발 시 Vite는 5173, 프로덕션 Axum은 5555 포트 사용

### 웹 페이지 구조

**스펙 관리**
| 페이지 | 경로 | 설명 |
|--------|------|------|
| Dashboard | `/` | 프로젝트 현황, 진행률 차트, 최근 스펙 |
| SpecList | `/specs` | 스펙 목록, 필터링, 신규 생성 |
| SpecDetail | `/specs/:id` | 요구사항/설계/작업 탭, PDF 내보내기 |
| Search | `/search` | 스펙 키워드 검색, 요구사항 ID 검색 |

**개발 워크플로우**
| 페이지 | 경로 | 설명 |
|--------|------|------|
| Phases | `/phases` | 9단계 개발 파이프라인 관리 |
| Amen | `/amen` | 스펙→코드 TDD 생성 |
| AutoFix | `/autofix` | LLM 기반 EARS/RFC 자동 수정 |
| GidoAssistant | `/assistant` | 자연어 명령 (스펙 생성, 분석 등) |

**품질 분석**
| 페이지 | 경로 | 설명 |
|--------|------|------|
| Quality | `/quality` | TRUST 5 품질 메트릭, EARS 검증 |
| SyncStatus | `/sync` | 스펙 ↔ 코드 동기화율 |
| Impact | `/impact/:id` | 변경 영향 분석 그래프 |
| Diff | `/diff/:id` | Git 기반 스펙 변경 비교 |
| DiagramCompare | `/diagram-compare` | D3/Cytoscape/ReactFlow 비교 |

**거버넌스**
| 페이지 | 경로 | 설명 |
|--------|------|------|
| Constitution | `/constitution` | 헌법 준수 현황, 위반 목록 |
| Compliance | `/compliance` | 한국 AI 기본법 준수 검사 |

### 프론트엔드 구조

```
web/src/
├── pages/              # 페이지 컴포넌트 (라우트별)
├── components/         # 재사용 컴포넌트
│   ├── common/         # MarkdownRenderer, Collapsible, ExportButton
│   ├── layout/         # Header, Sidebar, Layout
│   ├── specs/          # TierBadge, StatusBadge, SpecTable
│   ├── dashboard/      # StatCard, TierChart, CategoryChart
│   ├── assistant/      # ChatMessage, QuickActions
│   └── diagram/        # D3Diagram, CytoscapeDiagram, ReactFlowDiagram
├── hooks/              # 커스텀 React 훅
├── api/                # REST API 클라이언트 (React Query)
└── contexts/           # AuthContext 등
```

### REST API (포트 5555)

| Method | Endpoint | 핸들러 | 설명 |
|--------|----------|--------|------|
| GET | /api/specs | spec.rs | 스펙 목록 |
| GET | /api/specs/{id} | spec.rs | 스펙 상세 |
| POST | /api/specs | spec.rs | 스펙 생성 |
| DELETE | /api/specs/{id} | spec.rs | 스펙 삭제 |
| GET | /api/specs/{id}/gap | analysis.rs | Gap 분석 |
| GET | /api/specs/{id}/validate | analysis.rs | 스펙 검증 |
| POST | /api/autofix/fix | autofix.rs | 자동 수정 실행 |
| GET | /api/autofix/status | autofix.rs | 수정 상태 |
| POST | /api/llm/stream | llm.rs | LLM 스트리밍 응답 |
| POST | /api/assistant/chat | assistant.rs | 자연어 명령 처리 |
| GET | /api/constitution | spec.rs | 헌법 준수 현황 |
| GET | /api/code-deps/{path} | code_deps.rs | 코드 의존성 |
| POST | /api/export/{format} | export.rs | PDF/HTML 내보내기 |

## 스펙 형식

스펙은 `.gido/specs/{name}/`에 저장되며 EARS + RFC 2119 표기법 사용:

```markdown
---
spec_id: "feature-name"
version: "1.0.0"
tier: "mvp|core|product|rfp"
status: "draft|review|approved|implemented"
---

✅ **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면, 시스템은 JWT 토큰을 **MUST** 발급한다
```

**티어**: ✅ MVP → 🔵 Core → 🟡 Product → 🔴 RFP
**카테고리**: G-SFR(기능), G-DAR(데이터), G-SER(보안), G-PER(성능), G-TER(테스트) 등

## 개발 규칙 (Constitution)

`.gido/config/constitution.toml`에 정의된 필수 규칙:

| ID | 규칙 | 심각도 |
|----|------|--------|
| K-TDD-001 | 프로덕션 코드 전 테스트 먼저 작성 | critical |
| K-TDD-002 | 테스트 없이 머지 금지 | critical |
| K-SPEC-001 | requirements.md에 없는 기능 구현 금지 | critical |
| K-SPEC-002 | EARS + RFC 2119 표기법 사용 | high |
| K-SEC-001 | 시크릿 하드코딩 금지 | critical |

## 기술 스택

- **CLI**: clap 4.5 (derive 매크로)
- **비동기**: Tokio (full features)
- **웹서버**: Axum 0.8 + tower-http
- **코드분석**: tree-sitter, syn, goblin
- **LLM**: reqwest (Claude API)
- **프론트엔드**: React 19, Vite 7, Tailwind 4, React Query

## 주요 CLI 명령어

### New Hierarchical Commands (0.2.0+)

```bash
# === 스펙 관리 ===
gido spec new <name>              # 새 스펙 생성
gido spec validate                # 스펙 검증

# === 코드 관리 ===
gido code create <spec>           # 스펙에서 코드 생성 (new: amen → code create)
gido code review [target]         # 코드 검토
gido code fix [name]              # 코드 수정 (new: autofix → code fix)

# === 검사/검증 ===
gido check compliance <file>      # AI 기본법 준수 검사 (new)
gido check quality <path>         # 코드 품질 검사 (new)
gido check security <path>        # 보안 검사 (new)
gido check spec [name]            # 스펙 검증 (new)

# === 분석 ===
gido analyze gap <spec>           # 갭 분석 (new)
gido analyze impact <spec>        # 영향 분석 (new)
gido analyze reverse <path>       # 코드→스펙 추출 (new)

# === 유틸리티 ===
gido util search <keyword>        # 스펙 검색 (new)
gido util list [target]           # 목록 조회 (new)
gido util export <spec>           # 내보내기 (new)

# === 프로젝트 관리 ===
gido project init <name>          # 프로젝트 초기화 (new)
gido project status               # 프로젝트 상태 확인 (new)
```

### Deprecated Commands (0.3.0에서 제거 예정)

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

> **참고**: 구 명령어는 여전히 작동하지만, deprecation warning가 표시됩니다.

## 커밋 컨벤션

```
feat: 새 기능
fix: 버그 수정
refactor: 리팩토링
test: 테스트
docs: 문서
chore: 유지보수
```
