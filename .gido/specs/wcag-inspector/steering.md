---
id: "wcag-inspector-steering"
title: "WCAG Inspector 조종(Steering) 문서"
version: "1.0.0"
type: steering
status: draft
created: "2026-02-25"
updated: "2026-02-25"
spec_id: "wcag-inspector"
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  phase: planning

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:
    - path: "./.gido/config/constitution.toml"
      when: "before_planning"
      purpose: "헌법 규칙 확인"

ai_instructions: |
  1. 방향 설정: 제품/기술/구조 3축을 명확히 정의
  2. 합의 도출: 팀이 동의할 수 있는 단일 기준 수립
  3. 범위 제한: MVP/Core/Product/RFP 티어로 우선순위 지정
  4. 의사결정: 모호한 상황에서 참조할 가이드라인 제공

tags: [steering, planning, "wcag-inspector"]
---

# WCAG Inspector 조종(Steering) 문서

> 스펙: wcag-inspector
> 버전: 1.0.0
> 작성일: 2026-02-25
> 상태: 초안(Draft)

이 문서는 **스펙 작성 전** 프로젝트 방향을 확정하는 조종(Steering) 문서입니다.
제품(Product/업무) · 기술(Tech/표준) · 구조(Structure/레포 운영) 3축을 정의합니다.

---

## A. 제품(Product) 축

> 무엇을 왜 만드는가 — 팀이 합의한 단 하나의 기준

### A-1. 제품 목적 (문제 → 결과)

| 항목 | 내용 |
|------|------|
| **문제(Problem)** | 한국 웹 접근성(KWCAG 2.2)을 지원하는 통합 접근성 검사 도구가 없음. 기존 도구(axe, Pa11y)는 KWCAG 미지원 |
| **결과(Outcome)** | WCAG 2.0/2.1/2.2 + KWCAG 2.2 기준으로 웹사이트 접근성을 자동 분석하고 점수/보고서/수정 제안을 제공 |
| **한 줄 목적** | "우리는 웹 개발자/QA가 WCAG·KWCAG 접근성 미준수 문제를 자동으로 발견·수정하도록 돕는다" |

### A-2. 타깃 사용자 / 이해관계자

| 우선순위 | 역할 | 설명 | 핵심 니즈 |
|----------|------|------|----------|
| P0 (주 사용자) | 웹 프론트엔드 개발자 | WCAG/KWCAG 준수 코드를 작성하는 개발자 | URL 입력 → 접근성 점수 + 수정 방법 즉시 확인 |
| P1 (보조 사용자) | QA 엔지니어 | 접근성 테스트를 수행하는 품질 담당자 | 자동화된 접근성 검사 + PDF/CSV 보고서 내보내기 |
| P1 (보조 사용자) | DevOps/CI 담당자 | CI/CD 파이프라인에서 접근성 게이트를 적용하는 담당자 | GitHub Actions 통합 + pre-commit 훅 |
| P2 (이해관계자) | 프로젝트 관리자 | 다수 페이지/프로젝트의 접근성 현황을 파악하는 관리자 | 프로젝트 전체 준수율 대시보드 + 크롤링 |

> **우선순위 기준**: P0은 이 제품이 없으면 목표 달성 불가능한 사용자

### A-3. 핵심 사용자 여정 (User Journey)

> 최대 3개. "입력 → 처리 → 결과" 흐름으로 요약

**여정 1: URL 기반 즉시 접근성 검사**

```
URL 입력 + 표준/레벨 선택 (WCAG 2.2 AA)
    ↓
HTML 파싱 → axe-core/Pa11y 엔진 실행
    ↓
접근성 점수(%) + 위반 항목 목록 + 요소 위치(CSS selector/XPath)
    ↓
수정 권장사항 + AI 코드 수정 제안
```

**여정 2: CI/CD 파이프라인 통합**

```
git push / PR 생성
    ↓
GitHub Actions에서 wcag-inspector 실행
    ↓
접근성 점수 ≥ 80% 통과 / 미달 시 PR 블록
    ↓
위반 사항 코멘트 자동 생성
```

**여정 3: 프로젝트 단위 접근성 관리**

```
프로젝트 생성 + 대상 URL 등록
    ↓
크롤러가 하위 페이지 자동 수집
    ↓
전체 페이지 일괄 검사 실행
    ↓
프로젝트 전체 준수율 대시보드 + PDF 보고서
```

### A-4. 범위 정의 (포함 / 제외)

**포함 범위(In-Scope)** (이번 스펙에서 다루는 것):

- [x] URL/파일 기반 접근성 분석 (axe-core, Pa11y)
- [x] WCAG 2.0/2.1/2.2 + KWCAG 2.2 표준 평가
- [x] 접근성 점수 계산 (전체/원칙별/기준별)
- [x] 보고서 생성 + PDF/CSV 내보내기
- [x] CI/CD 통합 (GitHub Actions, pre-commit hook)
- [x] 프로젝트 관리 + 크롤링
- [x] AI 수정 제안 (LLM)
- [x] 접근성 트리 검사
- [x] 다중 뷰포트 렌더링
- [x] Tauri 2.x 데스크톱 앱

**제외 범위(Out-of-Scope)** (이번 스펙에서 다루지 않는 것, 최소 5개):

| # | 항목 | 제외 이유 | 추후 검토 |
|---|------|----------|----------|
| 1 | 수동 접근성 검사 체크리스트 UI | 자동 검사에 집중, 수동 검사는 별도 도구 | ☐ |
| 2 | 접근성 교육/가이드 콘텐츠 | 제품 범위 초과, 별도 문서화 프로젝트 | ☐ |
| 3 | 브라우저 확장 프로그램 (Chrome/Firefox) | 1차 릴리스 범위 초과, Tauri 데스크톱 우선 | ☑ |
| 4 | 서버사이드 렌더링 사이트 전용 분석 | Puppeteer/Playwright로 CSR 커버, SSR 특화 불필요 | ☐ |
| 5 | 다국어(i18n) UI | 1차 릴리스는 한국어 UI 우선 | ☑ |
| 6 | 사용자 인증/로그인 | 로컬 도구로 인증 불필요 | ☐ |
| 7 | 접근성 준수 인증서 자동 발급 | 법적 인증 절차는 제품 범위 밖 | ☐ |

### A-5. 성공 지표 (KPI)

> 측정 방법과 주기를 반드시 포함. 최대 3개.

| # | KPI | 목표값 | 측정 방법 | 측정 주기 | 담당 |
|---|-----|--------|----------|----------|------|
| 1 | WCAG 위반 탐지 정확도 | ≥ 95% (axe-core 기준 대비) | 벤치마크 사이트 대상 비교 테스트 | 릴리스마다 | QA |
| 2 | 분석 소요 시간 | ≤ 30초 (단일 페이지) | 성능 테스트 (다양한 페이지 크기) | 월 1회 | Dev |
| 3 | KWCAG 33개 체크포인트 커버리지 | ≥ 80% 자동 검사 | 체크포인트별 자동/수동 분류표 | 분기 1회 | QA |

### A-6. 비즈니스 규칙 초안

> 권한, 요금, 정책, 승인 흐름 등 도메인 규칙

🟢 **[BIZ-001]** MVP
When 사용자가 URL을 입력하면, 시스템은 **SHALL** SSRF 방지를 위해 내부 네트워크(private IP) 접근을 차단해야 한다.
- **근거**: 보안 요구사항 G-SER-INPUT-001~002

🟢 **[BIZ-002]** MVP
When 분석이 완료되면, 시스템은 **SHALL** 0~100% 범위의 접근성 점수를 생성해야 한다.
- **근거**: 사용자는 명확한 수치로 현재 상태를 파악 필요

🔵 **[BIZ-003]** Core
When CI/CD에서 접근성 검사를 실행하면, 시스템은 **SHALL** 설정된 임계값 미달 시 종료 코드 1을 반환해야 한다.
- **근거**: CI 파이프라인 게이트 기능 G-SFR-CI-003

🟡 **[BIZ-004]** Product
When AI 수정 제안을 생성하면, 시스템은 **SHALL** AI 생성 콘텐츠임을 명시해야 한다.
- **근거**: 한국 AI 기본법 K-LAW_004 준수

> 추가 규칙은 requirements.md의 관련 카테고리로 이동

### A-7. 리스크 / 가정 / 의존성

**리스크(Risk)**

| 리스크 | 발생 가능성 | 영향도 | 대응 방안 | 담당 |
|--------|-----------|--------|----------|------|
| axe-core 브라우저 환경 필수 (서버사이드 직접 실행 불가) | 상 | 상 | Puppeteer/Playwright headless 브라우저 사용 | Dev |
| KWCAG 2.2 공식 규격 접근 어려움 | 중 | 상 | NIA 가이드라인 확보, 한국인터넷진흥원 문서 참조 | PM |
| LLM API 외부 의존성 (오프라인 미작동) | 중 | 중 | fallback 규칙 기반 수정 제안 구현 | Dev |
| Tauri Rust 툴체인 빌드 복잡성 | 중 | 중 | CI에서 자동 설정, 문서화된 빌드 가이드 | DevOps |

**가정(Assumption)**

| # | 가정 사항 | 미충족 시 영향 | 검증 방법 |
|---|----------|--------------|----------|
| 1 | axe-core v4.x가 WCAG 2.2 기준을 커버함 | 누락된 기준은 커스텀 룰로 보완 필요 | axe-core 공식 문서 확인 |
| 2 | 대상 웹사이트의 HTML이 유효한 구조임 | 비정상 HTML에 대한 파싱 에러 핸들링 필요 | 다양한 사이트 테스트 |
| 3 | 사용자가 Node.js 18+ 환경을 갖추고 있음 | 설치 가이드 제공 필요 | 패키지 engines 필드 설정 |

**외부 의존성(Dependency)**

| 의존 대상 | 유형 | 담당팀/서비스 | 준비 기한 | 상태 |
|----------|------|-------------|---------|------|
| axe-core npm 패키지 | 오픈소스 | Deque Systems | 즉시 가용 | ✅ 가용 |
| Pa11y npm 패키지 | 오픈소스 | Pa11y Team | 즉시 가용 | ✅ 가용 |
| Tauri 2.x 프레임워크 | 오픈소스 | Tauri Foundation | 즉시 가용 | ✅ 가용 |
| LLM API (Claude/OpenAI) | 외부 API | Anthropic/OpenAI | API 키 필요 | ⏸️ 설정 필요 |
| NIA KWCAG 2.2 가이드라인 | 정부 문서 | 한국인터넷진흥원 | 확보 필요 | ⏸️ 대기 |

---

## B. 기술(Tech) 축

> 어떻게 만드는가 — 팀이 따르는 기술 기준

### B-1. 표준 기술 스택

| 레이어 | 기술 | 버전 | 선택 근거 |
|--------|------|------|----------|
| 언어(Language) | TypeScript | ^5.x | 타입 안전성 + 프론트엔드/백엔드 통합 |
| 프레임워크(Framework) | React | ^19.x | 최신 Concurrent 기능, Hooks 기반 |
| 빌드 도구(Build Tool) | Vite | ^6.x | 빠른 HMR, 프로덕션 최적화 |
| CSS | Tailwind CSS | ^4.x | 유틸리티 클래스 기반, 반응형 디자인 |
| 데스크톱(Desktop) | Tauri | ^2.x | Rust 기반, 경량 크로스 플랫폼 |
| 접근성 엔진(Engine) | axe-core + Pa11y | ^4.x / ^7.x | 업계 표준, 넓은 WCAG 커버리지 |
| DOM 파싱 | Cheerio | ^1.x | 서버사이드 경량 HTML 파싱 |
| PDF 생성 | jsPDF | latest | 클라이언트사이드 PDF 생성 |
| 브라우저 자동화 | Playwright | latest | 다중 브라우저/뷰포트 지원 |
| 테스트 | Vitest | latest | Vite 네이티브 테스트 러너 |

### B-2. 금지 / 제한 사항

| 분류 | 금지/제한 항목 | 이유 | 대안 |
|------|--------------|------|------|
| 런타임 | jQuery 사용 금지 | 모던 DOM API 충분, 번들 크기 증가 | 네이티브 DOM API + React |
| 스타일 | CSS-in-JS (styled-components 등) 금지 | 런타임 오버헤드, Tailwind로 통일 | Tailwind CSS 4 |
| 패턴 | 전역 상태 남용 (Redux 등) 금지 | 과도한 복잡성 | React Context + 로컬 상태 |
| 보안 | innerHTML 직접 사용 금지 | XSS 취약점 | React JSX / DOMPurify |
| 외부 의존 | 라이선스 GPL 라이브러리 사용 제한 | 라이선스 호환성 문제 | MIT/Apache 2.0 라이브러리 |

### B-3. 품질 기준

| 기준 | 목표값 | 측정 도구 | 미달 시 조치 |
|------|--------|----------|------------|
| 단위 테스트 커버리지 | ≥ 80% | Vitest + c8 | PR 블록 |
| 통합 테스트 커버리지 | ≥ 60% | Vitest | PR 블록 |
| 타입 검사 통과율 | 100% | tsc --noEmit | PR 블록 |
| 순환 복잡도 | ≤ 10 | ESLint complexity rule | 경고 |
| 함수 최대 라인 수 | ≤ 50줄 | ESLint max-lines-per-function | 경고 |
| 파일 최대 라인 수 | ≤ 800줄 | ESLint max-lines | 경고 |

### B-4. 정적 분석 / 포맷터 / 린터 / 타입체크

| 도구 유형 | 도구명 | 설정 파일 | 실행 시점 | 강제 여부 |
|----------|--------|----------|----------|----------|
| 포맷터(Formatter) | Prettier | `.prettierrc` | pre-commit | 필수 |
| 린터(Linter) | ESLint | `eslint.config.js` | pre-commit | 필수 |
| 타입체크(Type Check) | tsc | `tsconfig.json` | CI | 필수 |
| 접근성 린터 | eslint-plugin-jsx-a11y | `eslint.config.js` | CI | 필수 |
| 의존성 감사 | npm audit | - | CI (주 1회) | 권장 |

```bash
# 로컬 품질 검사 실행 명령
npm run lint && npm run typecheck && npm run test:coverage
```

### B-5. 보안 기본 원칙

🟢 **[SEC-STD-001]** MVP
When 비밀(API 키, 토큰)을 관리하면, 시스템은 **SHALL** 환경변수를 사용해야 한다.
- **금지**: 코드/설정파일에 평문 하드코딩
- **도구**: `.env` + `.gitignore`, Tauri secure store

🟢 **[SEC-STD-002]** MVP
When URL 입력을 처리하면, 시스템은 **SHALL** 형식 검증 + SSRF 방지 검증을 수행해야 한다.
- **방식**: URL 파싱 후 private IP 대역 차단 (10.x, 172.16-31.x, 192.168.x, 127.x)
- **적용**: URL_Validator 컴포넌트

🟢 **[SEC-STD-003]** MVP
When 외부 API(LLM)와 통신하면, 시스템은 **SHALL** TLS 1.2 이상으로 암호화해야 한다.

🔵 **[SEC-STD-004]** Core
When Tauri 데스크톱 앱이 파일에 접근하면, 시스템은 **SHALL** 최소 권한 원칙을 적용해야 한다.
- **방식**: Tauri allowlist로 파일시스템 접근 범위 제한

| 항목 | 원칙 | 도구/방법 |
|------|------|----------|
| 비밀 관리 | 환경변수 / Tauri secure store | `.env` + `.gitignore` |
| API 키 | AI API 키 환경변수 관리, 클라이언트에 노출 금지 | 서버 프록시 또는 Tauri 커맨드 |
| 입력 검증 | URL 검증 + SSRF 방지 | URL_Validator |
| 의존성 취약점 | 주기적 CVE 스캔 | `npm audit` |

### B-6. 배포 원칙 (CI/CD)

**브랜치 전략**:

```
main ──────────────────────────────────────→ (프로덕션)
  ↑
  └── develop ────────────────────────────→ (스테이징)
        ↑
        └── feature/wcag-inspector-[task] ─→ (개발)
```

**CI/CD 파이프라인 단계**:

| 단계 | 트리거 | 작업 | 통과 기준 |
|------|--------|------|----------|
| 1. 린트 및 포맷(Lint & Format) | PR 생성 | ESLint + Prettier | 경고 0개 |
| 2. 타입 체크(Type Check) | PR 생성 | tsc --noEmit | 에러 0개 |
| 3. 테스트(Test) | PR 생성 | Vitest 단위/통합 | 커버리지 ≥ 80% |
| 4. 보안 스캔(Security Scan) | PR 생성 | npm audit | 치명적(Critical) 0개 |
| 5. 빌드(Build) | main 머지 | Vite build + Tauri build | 빌드 성공 |
| 6. 릴리스(Release) | 태그 생성 | GitHub Release + 바이너리 업로드 | Tauri 빌드 성공 |

**릴리즈 방식**: 시맨틱 버전닝(Semantic Versioning) v{major}.{minor}.{patch}

### B-7. 관측성 표준 (Observability)

| 항목 | 표준 | 도구 | 알람 기준 |
|------|------|------|----------|
| **로그(Logs)** | 콘솔 구조화 로그, 레벨(debug/info/warn/error) | 브라우저 콘솔 / Tauri 로그 | error 발생 시 |
| **메트릭(Metrics)** | 분석 소요 시간, 페이지 크기, 위반 수 | 내장 타이머 | 분석 시간 > 30초 |
| **에러 추적(Error Tracking)** | 미처리 예외 캡처 | 에러 바운더리 + 로그 | 에러 발생 즉시 |

> 로컬 도구이므로 서버 관측성(APM, 분산 트레이싱)은 적용하지 않음

### B-8. 성능 / 가용성 SLO

| 지표 | SLO 목표 | 측정 방법 | 미달 대응 |
|------|---------|----------|---------|
| 단일 페이지 분석 시간 | < 30초 | 내장 타이머 | 엔진 최적화 / 타임아웃 설정 |
| 앱 초기 로딩 시간 | < 3초 | Lighthouse | 번들 최적화 |
| 메모리 사용량 | < 512MB (Tauri) | 프로파일러 | 메모리 누수 수정 |
| 동시 분석 안정성 | 1건/세션 | 수동 테스트 | 큐잉 처리 |
| PDF 생성 시간 | < 10초 | 내장 타이머 | 비동기 처리 |

> 로컬 도구이므로 가용성(uptime) SLO는 적용하지 않음

---

## C. 구조(Structure) 축

> 어디에 무엇을 두는가 — 팀이 따르는 구조 기준

### C-1. 레포 폴더 구조

```
wcag-inspector/
├── src/
│   ├── engines/             # 접근성 검사 엔진 (axe-core, Pa11y)
│   ├── analyzers/           # WCAG/KWCAG 평가 로직
│   ├── parsers/             # HTML DOM 파싱
│   ├── scoring/             # 점수 계산
│   ├── reports/             # 보고서 생성
│   ├── exports/             # PDF/CSV 내보내기
│   ├── ci/                  # CI/CD 통합 (GitHub Actions, hooks)
│   ├── scanner/             # 코드 스캔 (HTML/CSS/JSX/TSX)
│   ├── projects/            # 프로젝트 관리 + 크롤링
│   ├── ai/                  # AI 수정 제안 (LLM)
│   ├── tree/                # 접근성 트리 검사
│   ├── viewport/            # 다중 뷰포트 렌더링
│   ├── config/              # 설정 관리
│   ├── types/               # 공통 타입 정의
│   ├── utils/               # 유틸리티
│   └── ui/                  # React UI 컴포넌트
│       ├── components/      # 재사용 컴포넌트
│       ├── pages/           # 페이지 컴포넌트
│       ├── hooks/           # 커스텀 훅
│       └── layouts/         # 레이아웃
├── src-tauri/               # Tauri 데스크톱 앱 (Rust)
│   ├── src/
│   └── tauri.conf.json
├── tests/
│   ├── unit/                # 단위 테스트
│   ├── integration/         # 통합 테스트
│   └── e2e/                 # E2E 테스트 (Playwright)
├── public/                  # 정적 에셋
├── docs/                    # 프로젝트 문서
└── .gido/
    └── specs/wcag-inspector/
        ├── requirements.md
        ├── design.md
        ├── tasks.md
        ├── acceptance.md
        └── steering.md      # 이 문서
```

> 새 기능 추가 시: 해당 도메인 디렉토리(`src/engines/`, `src/analyzers/` 등)에 추가

### C-2. 모듈 경계 / 의존 방향 규칙

```mermaid
graph TD
    UI["UI 계층\n(React 컴포넌트)"]
    Engines["엔진 계층\n(axe-core/Pa11y)"]
    Analyzers["분석 계층\n(WCAG/KWCAG 평가)"]
    Scoring["점수 계층\n(Score Calculator)"]
    Reports["보고서 계층\n(Report Generator)"]
    Types["공통 타입\n(Types)"]

    UI --> Analyzers
    UI --> Reports
    Analyzers --> Engines
    Analyzers --> Scoring
    Reports --> Scoring
    Engines --> Types
    Analyzers --> Types
    Scoring --> Types

    style Types fill:#4CAF50,color:#fff
    style Engines fill:#2196F3,color:#fff
    style Analyzers fill:#9C27B0,color:#fff
    style Scoring fill:#FF9800,color:#fff
    style Reports fill:#00BCD4,color:#fff
    style UI fill:#E91E63,color:#fff
```

**의존 방향 규칙**:

| 계층 | 의존 가능 | 의존 금지 |
|--------|----------|----------|
| Types (공통 타입) | 없음 (순수 타입) | 모든 다른 계층 |
| Engines (검사 엔진) | Types | Analyzers, UI, Reports |
| Scoring (점수 계산) | Types | Engines, UI |
| Analyzers (분석) | Engines, Scoring, Types | UI, Reports |
| Reports (보고서) | Scoring, Types | Engines, UI |
| UI (사용자 인터페이스) | Analyzers, Reports | Engines (직접 접근) |

### C-3. 네이밍 규칙

| 대상 | 규칙 | 예시 | 금지 |
|------|------|------|------|
| 파일명 (컴포넌트) | 파스칼케이스 | `UrlInput.tsx`, `ScoreCard.tsx` | 스네이크, 케밥 |
| 파일명 (유틸/훅) | 카멜케이스 | `useAnalysis.ts`, `urlValidator.ts` | 스네이크 |
| 컴포넌트 | 파스칼케이스 | `AnalysisReport`, `ScoreChart` | 카멜, 스네이크 |
| 함수/메서드 | 카멜케이스 | `analyzeUrl()`, `calculateScore()` | 스네이크 |
| 타입/인터페이스 | 파스칼케이스 | `AnalysisResult`, `CriterionResult` | I- 접두사 |
| 상수 | 스크리밍_스네이크 | `MAX_RETRY_COUNT`, `DEFAULT_TIMEOUT` | 카멜 |
| 환경변수 | 스크리밍_스네이크 | `VITE_API_KEY`, `OPENAI_API_KEY` | 소문자 |
| CSS 클래스 | Tailwind 유틸리티 | `flex items-center gap-2` | BEM, 커스텀 클래스 |
| 브랜치 | `[타입]/wcag-inspector-[작업]` | `feat/wcag-inspector-url-validator` | 공백, 대문자 |
| 커밋 | 컨벤셔널 커밋 | `feat: add URL validation` | 자유 형식 |

### C-4. 코드 오너십 규칙

| 컴포넌트 | 소유자 | 리뷰 책임 | 필수 승인자 수 | 승인 기준 |
|----------|--------|----------|--------------|----------|
| 엔진 통합 (engines/) | Dev Lead | Dev Team | 1명 | 엔진 API 호환성 |
| KWCAG 분석 (analyzers/) | Dev Lead | Dev + QA | 2명 | KWCAG 기준 정확성 |
| UI 컴포넌트 (ui/) | Frontend Dev | Dev Team | 1명 | 접근성 준수 |
| 보안 관련 (URL 검증, AI API) | Security Lead | 전체 | 2명 | 보안 검토 필수 |
| Tauri 설정 (src-tauri/) | Dev Lead | Dev Team | 1명 | 권한/보안 검토 |

### C-5. 문서 배치 규칙

| 문서 유형 | 위치 | 형식 | 업데이트 주기 |
|----------|------|------|-------------|
| 스펙 (요구사항) | `.gido/specs/wcag-inspector/requirements.md` | 마크다운(EARS) | 기능 변경 시 |
| 설계 문서 | `.gido/specs/wcag-inspector/design.md` | 마크다운(Mermaid) | 아키텍처 변경 시 |
| 작업 목록 | `.gido/specs/wcag-inspector/tasks.md` | 마크다운 | 작업 상태 변경 시 |
| 인수 기준 | `.gido/specs/wcag-inspector/acceptance.md` | 마크다운(Gherkin) | 기준 변경 시 |
| 조종 문서 | `.gido/specs/wcag-inspector/steering.md` | 이 형식 | 방향 전환 시 |
| 변경로그 | `CHANGELOG.md` | Keep a Changelog | 릴리즈 시 |

### C-6. 변경 정책

**대규모 리팩토링 절차**:

1. **제안**: steering.md에 변경 배경/범위/리스크 기록
2. **팀 리뷰**: 관련 코드 소유자 승인
3. **단계적 실행**: 기능 단위로 분리하여 점진적 머지
4. **검증**: 각 단계 후 전체 테스트 스위트 통과 확인

**API 변경 정책** (CI/CD 출력 형식):

| 변경 유형 | 버전 범프 | 공지 방법 |
|----------|----------|---------|
| 결과 필드 추가 | 마이너(Minor) | 변경로그 |
| 결과 형식 변경 (Breaking) | 메이저(Major) | Deprecation 경고 + 마이그레이션 가이드 |
| 보안 패치 | 패치(Patch) | 즉시 릴리스 |

---

## 조종(Steering) 승인 체크리스트

스펙 작성 전 아래 항목을 모두 확인하세요:

### 제품(Product) 축
- [x] A-1. 제품 목적 (문제 → 결과) 작성 완료
- [x] A-2. 타깃 사용자/이해관계자 우선순위 확정
- [x] A-3. 핵심 사용자 여정 3개 작성
- [x] A-4. 제외 범위(Out-of-Scope) 7개 정의
- [x] A-5. KPI 3개 (측정방법 포함)
- [x] A-6. 핵심 비즈니스 규칙 초안 4개 작성
- [x] A-7. 외부 의존성 및 리스크 등록

### 기술(Tech) 축
- [x] B-1. 기술 스택 및 버전 확정
- [x] B-2. 금지/제한 사항 5개 정의
- [x] B-3. 품질 기준 수치화
- [x] B-4. 정적 분석 도구 선택 및 설정
- [x] B-5. 보안 원칙 4개 정의
- [x] B-6. CI/CD 파이프라인 6단계 정의
- [x] B-7. 관측성 표준 정의
- [x] B-8. SLO 목표값 5개 설정

### 구조(Structure) 축
- [x] C-1. 레포 폴더 구조 확정
- [x] C-2. 모듈 의존 방향 규칙 확정
- [x] C-3. 네이밍 규칙 최소 세트 확정
- [x] C-4. 코드 오너십 5개 정의
- [x] C-5. 문서 배치 규칙 확정
- [x] C-6. 변경 정책 정의

---

## 승인

| 역할 | 이름 | 승인 일자 | 상태 |
|------|------|---------|------|
| 제품 책임자(Product Owner) | | | ⏸️ 대기 |
| 기술 리드(Tech Lead) | | | ⏸️ 대기 |
| 아키텍처 리드(Architecture Lead) | | | ⏸️ 대기 |

---

## 수정 기록(Revision History)

| 버전 | 날짜 | 작성자 | 변경 내용 |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-25 | GIDO Axis | 초기 조종(Steering) 문서 |
