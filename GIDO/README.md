# GIDO CLI

```
                                        ╔█╗
   ██████╗  ██╗ ██████╗   ██████╗      ╔█ █╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗    ╔██ ██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║   ║███ ███║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║    ║██ ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝  ╔████ ████╗
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝   ╚═════════╝

  Spec-Driven Development CLI v0.1.0
```

EARS + RFC 2119 표기법 기반 스펙 주도 개발 도구입니다.
**한국 AI 기본법 (2026-01-22 시행) 준수 검사 내장**

## 빠른 시작

```bash
gido                      # 웹 대시보드 (http://localhost:5555)
gido spec new <name>      # 새 스펙 생성
gido code create <spec>   # 스펙에서 코드 생성 (TDD)
gido check quality <path> # 코드 품질 검사
```

## 빌드

```bash
cargo build --release                        # Rust 바이너리
./scripts/build-and-install.sh --release        # 빌드 + 전역 설치
cd web && npm run build && cd .. && cargo build --release  # 웹 변경 시 전체 빌드
```

## /gido: 스킬/커맨드 사용법 (WORKFLOWS 순)

### 1. 프로젝트 초기화

| 커맨드 | 설명 |
|------|------|
| `/gido:project:init` | GIDO 프로젝트 초기화 (`.gido/` 디렉토리 생성) |
| `/gido:init` | 새 스펙/프로젝트 생성 |
| `/gido:project:workflow` | 프로젝트 워크플로우 설정·관리 |

### 2. 스펙 작성

| 커맨드 | 설명 |
|------|------|
| `/gido:spec` | 스펙 작성 (EARS + RFC 2119) |
| `/gido:brainstorm` | 브레인스토밍 — 아이디어 → 설계 문서 |
| `/gido:check:spec` | 스펙 문법 검증 (EARS + RFC 2119) |
| `/gido:util:search <keyword>` | 스펙 키워드 전문 검색 |
| `/gido:util:list` | 스펙·매핑·템플릿 목록 조회 |
| `/gido:util:export <spec>` | 스펙을 Markdown/JSON으로 내보내기 |

### 3. 분석

| 커맨드 | 설명 |
|------|------|
| `/gido:analyze:gap <spec>` | 스펙 대비 구현 누락 갭 분석 |
| `/gido:analyze:impact <spec>` | 스펙 변경 시 코드 영향 범위 분석 |
| `/gido:analyze:diff <spec>` | 스펙 변경사항 Git diff 비교 |
| `/gido:analyze:sync <spec>` | 스펙과 코드 간 동기화 상태 확인 |
| `/gido:analyze:mapping <spec>` | 스펙↔코드 매핑 현황 조회 |
| `/gido:analyze:reverse <path>` | 기존 코드에서 스펙 역추출 |
| `/gido:code:analyze` | 코드 구조·의존성·복잡도 분석 |
| `/gido:analyze:learn <path>` | 코드베이스를 인터랙티브 HTML 강좌로 변환 |

### 4. 코드 생성 (TDD)

| 커맨드 | 설명 |
|------|------|
| `/gido:code:create <spec>` | 스펙 기반 TDD 코드 생성 (RED-GREEN-REFACTOR) |
| `/gido:tdd` | TDD 사이클 강제 실행 |
| `/gido:code:fix` | 품질 이슈 LLM 자동 수정 |
| `/gido:fix` | 빌드/타입 오류 수정 |
| `/gido:code:review` | 스펙 준수 기반 코드 리뷰 |

### 5. 검증/품질

| 커맨드 | 설명 |
|------|------|
| `/gido:verify` | 구현 검증 (스펙 vs 코드) |
| `/gido:validate` | 스펙 형식 유효성 검증 |
| `/gido:check:quality <path>` | 코드 품질 분석 — 복잡도, 중복, 린트 |
| `/gido:check:security <path>` | OWASP Top 10 기반 보안 취약점 검사 |
| `/gido:check:compliance <file>` | AI 기본법(K-LAW) 준수 검사 |
| `/gido:check:gate` | CI/CD 품질 게이트 통과 여부 검사 |
| `/gido:quality:report` | 프로젝트 전체 품질 종합 리포트 |

### 6. 프로젝트 관리

| 커맨드 | 설명 |
|------|------|
| `/gido:project:status` | 프로젝트 스펙·구현·품질 현황 요약 |
| `/gido:project:implement <spec>` | 스펙 티어별 순차 TDD 구현 |
| `/gido:project:plan <spec>` | 티어별 구현 계획 생성 |
| `/gido:project:worktree` | 프로젝트 worktree 관리 |
| `/gido:progress` | 진행률 (기도북) |

### 7. FDE 프로토타입

| 커맨드 | 설명 |
|------|------|
| `/gido:fde:brainstorm` | FDE 브레인스토밍 — 서비스 분류 + UX/UI 전략 설계 |
| `/gido:fde:generate` | Design Brief 기반 HTML/CSS/JS 프로토타입 생성 |
| `/gido:fde:verify` | FDE 프로토타입 BRIEF 준수·가이드 위반 검증 |
| `/gido:fde:list` | FDE 프로토타입 목록 및 상태 조회 |
| `/gido:fde:serve` | FDE 프로토타입 로컬 프리뷰 서버 |
| `/gido:fde:export` | FDE 프로토타입 ZIP 내보내기 |

### 8. Sponte 자율 실험 루프

| 커맨드 | 설명 |
|------|------|
| `/gido:sponte:setup` | Sponte 자율 실험 루프 셋업 (인터랙티브) |
| `/gido:sponte:run` | 실험 사이클 시작 (Ratio→Corpus→Veritas 자율 루프) |
| `/gido:sponte:strategy` | 전략 사이클 수동 실행 |
| `/gido:sponte:status` | 양 트랙(spec/code/policy) 현재 상태 요약 |
| `/gido:sponte:query` | memory.md 세분화 쿼리 (failures/confirmed/hypotheses) |
| `/gido:sponte:report` | 실험 히스토리 보고서 생성 |
| `/gido:sponte:resume` | Sponte 세션 이어받기 (session.json 기반) |

### 9. MUSE 자기강화 학습

| 커맨드 | 설명 |
|------|------|
| `/gido:muse:init` | MUSE 메모리 디렉토리 초기화 |
| `/gido:muse:analyze` | 코드베이스 패턴 추출·분석 |
| `/gido:muse:suggest` | MUSE 패턴 기반 스킬·규칙·훅 제안 |
| `/gido:muse:suggestions` | 미처리 제안 목록 조회 |
| `/gido:muse:list` | MUSE 메모리 파일 목록 조회 |
| `/gido:muse:read` | MUSE 메모리 파일 내용 읽기 |
| `/gido:muse:write` | MUSE 메모리 파일 작성·수정 |
| `/gido:muse:append` | MUSE 메모리에 학습 엔트리 추가 |
| `/gido:muse:claude` | MUSE 학습 결과를 Claude 스킬로 연동 |
| `/gido:muse:inject-context` | MUSE 학습 컨텍스트를 세션에 주입 |

### 10. Hooks (이벤트 자동화)

| 커맨드 | 설명 |
|------|------|
| `/gido:hooks:list` | 등록된 이벤트 훅 목록 조회 |
| `/gido:hooks:register <id>` | 이벤트 훅 신규 등록 |
| `/gido:hooks:remove <id>` | 이벤트 훅 삭제 |
| `/gido:hooks:run <id>` | 이벤트 훅 수동 실행 |

### 11. 유틸리티

| 커맨드 | 설명 |
|------|------|
| `/gido:tools:list` | GIDO 사용 가능 도구·스킬 전체 목록 |
| `/gido:help` | 도움말 |
| `/gido:assistant` | GIDO 어시스턴트 (자연어 명령 처리) |
| `/gido:auto` | 자동화 워크플로우 |
| `/gido:flow` | 병렬 에이전트 오케스트레이션 |
| `/gido:quality` | 종합 품질 검사 |
| `/gido:red-flags` | 합리화 패턴 감지 및 차단 |

## 웹 대시보드

```bash
gido                      # 시작 (기본 포트 5555)
gido web start --port 3000  # 포트 지정
gido web stop             # 중지
```

REST API: `/api/specs`, `/api/fde/prototypes`, `/api/dashboard`, `/api/quality`, `/api/muse/`, `/api/hada/` 등

## 티어 아이콘

| 티어 | 아이콘 | 우선순위 |
|------|--------|----------|
| MVP | 🟢 | 1순위 (반드시 구현) |
| Core | 🔵 | 2순위 (첫 릴리스) |
| Product | 🟡 | 3순위 (향후 릴리스) |
| RFP | 🔴 | 4순위 (향후 고려) |

## CLI 명령어 (터미널)

```
gido spec new|edit|validate|list     # 스펙 관리
gido code create|fix|review|analyze   # 코드 관리
gido check compliance|quality|security|spec|gate  # 검사/검증
gido analyze gap|impact|diff|sync|reverse|mapping|learn  # 분석
gido util search|list|export               # 유틸리티
gido project init|implement|status|workflow|worktree|plan  # 프로젝트
gido muse init|analyze|suggest|list|read|write|append|claude|inject-context  # MUSE
gido sponte setup|run|strategy|status|query|report|resume  # Sponte
gido hooks list|register|remove|run        # Hooks
gido tools list|help|assistant|auto|flow|quality|red-flags  # 유틸리티
gido auth login|logout|status             # OAuth 인증
gido lex                                  # Lex enforcement
gido web start|stop                       # 웹 서버
gido markdown                            # Markdown 저장소 관리
```

## 프로젝트 구조

```
GIDO/
├── src/
│   ├── main.rs              # CLI 엔트리포인트 (clap derive)
│   ├── commands/            # 30+ 서브커맨드 핸들러
│   ├── analyzers/           # 코드 분석기
│   ├── compliance/          # AI 기본법 준수
│   ├── llm/                 # Claude/OpenAI/Gemini API
│   └── sponte/              # 자율 실험 루프 엔진
├── web/                     # React 19 + Vite 7 + Tailwind 4
└── .gido/
    ├── specs/               # 스펙 파일
    ├── config/              # constitution.toml
    └── data/                # 분석 결과
```

## 기술 스택

### Rust (CLI)

| 크레이트 | 용도 |
|---------|------|
| clap 4.5 | CLI 파서 |
| axum 0.8 | 웹 서버 |
| tokio | 비동기 런타임 |
| tree-sitter | 다중 언어 파싱 |
| syn | Rust AST 분석 |
| goblin | 바이너리 분석 |
| reqwest | LLM API 호출 |

### Web (프론트엔드)

| 패키지 | 용도 |
|--------|------|
| React 19 | UI 프레임워크 |
| Vite 7 | 빌드 도구 |
| Tailwind 4 | 스타일링 |
| React Query | 서버 상태 관리 |
| Mermaid | 다이어그램 |

## 라이선스

MIT License - KLIC Engineering
