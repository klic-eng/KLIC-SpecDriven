# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 프로젝트 개요

**GIDO CLI** (Get It Done with Order)는 Rust로 작성된 스펙 주도 개발 도구입니다. EARS (Easy Approach to Requirements Syntax) + RFC 2119 표기법을 사용하여 명시적인 요구사항 기반 개발을 지원합니다.

주요 기능:
- EARS + RFC 2119 스펙 파싱 및 검증
- 21가지 질문 기반 요구사항 도출
- TDD 워크플로우 강제
- 스펙 시각화 및 Gap 분석 웹 대시보드
- 한국 AI 기본법 (2026-01-22 시행) 준수 검사
- tree-sitter 기반 다중 언어 코드 분석 (Python, TypeScript, JavaScript, Go, Java)

## 빌드 명령어

**모든 Cargo 명령어는 `GIDO/` 디렉토리에서 실행해야 합니다.**

### Rust 백엔드
```bash
cd GIDO
cargo build --release          # 프로덕션 빌드
cargo build                    # 개발 빌드
cargo run -- <command>         # 직접 실행
```

### 웹 프론트엔드 (React 19 + Vite + Tailwind 4)
```bash
cd GIDO/web
npm install                    # 의존성 설치
npm run build                  # 프로덕션 빌드 (출력: dist/)
npm run dev                    # HMR 개발 서버 (http://localhost:5173)
```

### 전체 빌드 (중요)
웹 대시보드는 `include_dir!` 매크로로 컴파일 타임에 Rust 바이너리에 임베드됩니다. **웹 변경 시 두 빌드 모두 필요**:
```bash
cd GIDO/web && npm run build && cd .. && cargo build --release
```

## 테스트 및 린트 명령어

```bash
# Rust (GIDO/ 디렉토리에서)
cd GIDO
cargo test                           # 전체 테스트 실행
cargo test <test_name>               # 특정 테스트 함수 실행
cargo test --lib commands::spec      # 특정 모듈 테스트
cargo test -- --nocapture            # 테스트 출력 보기
cargo fmt --check                    # 포맷 검사
cargo clippy -- -D warnings          # 린트 검사

# 프론트엔드 (GIDO/web 디렉토리에서)
cd GIDO/web
npm run lint                   # ESLint
npm run build                  # TypeScript 타입 검사 포함
```

## CLI 사용법

```bash
gido spec new <name>           # 새 스펙 생성
gido spec new <name> --questions    # 21가지 질문 모드
gido spec validate             # 전체 스펙 검증
gido spec validate --strict    # 엄격 모드 (경고도 오류 처리)
gido spec list                 # 스펙 목록
gido spec parse                # 스펙을 JSON으로 파싱

gido web start                 # 대시보드 시작 (:5555)
gido web start --port 3000     # 포트 지정
gido web stop                  # 서버 종료

gido compliance check <file>   # AI 기본법 준수 검사
gido compliance pii <file>     # 개인정보(PII) 검출
gido compliance deepfake       # 딥페이크 위험 평가
```

## 아키텍처

```
GIDO/
├── src/
│   ├── main.rs              # CLI 엔트리포인트 (clap derive 기반)
│   ├── utils.rs             # 공통 유틸리티
│   ├── commands/            # 명령어 핸들러 (30+ 서브커맨드)
│   │   ├── spec/            # spec new/validate/list/parse
│   │   ├── web/             # 웹 대시보드 (Axum 서버 + REST API)
│   │   │   ├── mod.rs       # 라우터 설정, 정적 파일 서빙
│   │   │   └── handlers/    # API 엔드포인트 핸들러
│   │   ├── compliance/      # AI 기본법 준수
│   │   ├── amen/            # 스펙→코드 생성 (TDD)
│   │   ├── chobo/           # 비개발자용 PDCA 워크플로우
│   │   ├── impact/          # 영향 분석
│   │   ├── reverse/         # 레거시 코드→스펙 추출
│   │   └── skill/           # 동적 스킬 레지스트리
│   ├── compliance/          # AI 기본법 준수 모듈 (PII, 딥페이크, 편향성)
│   ├── analyzers/           # 코드 분석
│   │   ├── treesitter.rs    # 다중 언어 파싱 (Python, TS, JS, Go, Java)
│   │   ├── rust_analyzer.rs # Rust syn 기반 네이티브 분석
│   │   ├── binary.rs        # ELF/PE/Mach-O 분석 (goblin)
│   │   └── trust5.rs        # TRUST 5 품질 프레임워크
│   ├── auto_fix/            # LLM 기반 스펙 자동 수정
│   ├── reverse/             # 역공학 스펙 생성
│   ├── llm/                 # LLM 연동 (Claude API)
│   └── installers/          # 플랫폼별 설치 (Claude, Gemini, Codex)
├── web/                     # React 19 + Vite + Tailwind 4
│   ├── src/pages/           # 라우트별 페이지 컴포넌트
│   ├── src/components/      # 재사용 컴포넌트
│   ├── src/hooks/           # 커스텀 React 훅
│   ├── src/api/             # REST API 클라이언트
│   └── src/contexts/        # React Context (Auth 등)
└── .gido/
    ├── specs/               # 스펙 파일 (.gido/specs/{name}/)
    ├── templates/           # 참조용 템플릿
    ├── config/              # constitution.toml, preferences.toml
    └── data/                # 파싱된 JSON 출력
```

### 핵심 데이터 흐름

1. **스펙 생성**: `gido spec new` → `.gido/specs/{name}/requirements.md` 생성
2. **스펙 검증**: EARS 패턴 + RFC 2119 키워드 파싱 → 검증 결과 리포트
3. **Gap 분석**: requirements.md ↔ 실제 코드 비교 → 매치율 계산
4. **Auto-Fix**: LLM API 호출 → 스펙 자동 수정 → 재검증 반복
5. **웹 대시보드**: Rust Axum 서버 + 임베딩된 React SPA

### 웹 API 엔드포인트 (포트 5555)

```
GET  /api/specs              # 스펙 목록
GET  /api/specs/{id}         # 스펙 상세
POST /api/specs              # 스펙 생성
GET  /api/specs/{id}/gap     # Gap 분석
POST /api/autofix/fix        # 자동 수정 실행
GET  /api/constitution       # 헌법 준수 현황
POST /api/llm/stream         # LLM 스트리밍 응답
```

## 스펙 형식

스펙은 `.gido/specs/{feature-name}/`에 다음 파일로 구성:
- `requirements.md` - EARS + RFC 2119 요구사항
- `design.md` - 설계 문서
- `tasks.md` - 구현 태스크

요구사항 형식:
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

요구사항 카테고리: G-SFR (기능), G-DAR (데이터), G-INR (인터페이스), G-COR (제약), G-PER (성능), G-SER (보안), G-TER (테스트), G-ACR (접근성), G-OPR (운영), G-MNR (유지보수), G-USR (UX), G-SUR (지속가능성)

티어: ✅ MVP → 🔵 Core → 🟡 Product → 🔴 RFP

## 개발 규칙 (Constitution)

`.gido/config/constitution.toml` 기반:

- **K-TDD-001/002**: 프로덕션 코드 작성 전 실패하는 테스트 먼저 작성. 테스트 없이 머지 금지.
- **K-SPEC-001**: requirements.md에 없는 기능 구현 금지
- **K-SPEC-002**: EARS + RFC 2119 표기법 사용 (MUST, SHOULD, MAY)
- **K-SPEC-003**: 티어 제약 준수 (목표 티어 초과 금지)
- **K-SEC-001**: 시크릿 하드코딩 금지
- **K-SEC-002**: OWASP Top 10 취약점 방지

헌법 준수 검증:
```bash
gido sync --constitution
gido sync --fix              # 위반 자동 수정
```

## 주요 기술 세부사항

- **웹 임베딩**: `include_dir!` 매크로로 `web/dist/`를 컴파일 타임에 바이너리에 포함
- **비동기 런타임**: Tokio (full features)
- **웹 서버**: Axum 0.8 + tower-http 미들웨어 (CORS, 정적 파일)
- **코드 분석**: tree-sitter 다중 언어 파싱 + syn (Rust 네이티브)
- **바이너리 분석**: goblin (ELF/PE/Mach-O) + capstone (디스어셈블리)
- **LLM 연동**: reqwest로 Claude API 호출 (auto-fix 기능)
- **프론트엔드**: React 19 + Vite 7 + Tailwind 4 + React Query

## 커밋 컨벤션

```
feat: 새 기능 추가
fix: 버그 수정
chore: 유지보수/정리
refactor: 코드 리팩토링
test: 테스트 추가
docs: 문서 업데이트
```

## 주요 CLI 커맨드 카테고리

| 카테고리 | 명령어 | 설명 |
|----------|--------|------|
| 스펙 관리 | `spec`, `validate`, `gap`, `autofix` | EARS 스펙 생성/검증/수정 |
| 코드 생성 | `amen`, `reverse` | 스펙→코드, 코드→스펙 |
| 분석 | `impact`, `quality`, `search` | 영향/품질/검색 분석 |
| 준법 | `compliance` | AI 기본법 준수 검사 |
| 워크플로우 | `chobo`, `phase`, `plan` | 개발 프로세스 가이드 |
| 인프라 | `web`, `ci`, `lsp`, `watch` | 대시보드/CI/LSP/감시 |
