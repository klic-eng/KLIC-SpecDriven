---
spec_id: "gido-ux-refactor"
name: "GIDO Web UX Refactoring"
version: "0.2.0"
tier: "core"
status: "implemented"
created_at: "2026-05-23"
updated_at: "2026-05-29"
owner: "acc0mplish"
---

# GIDO Web UX Refactoring — Requirements

> EARS (Easy Approach to Requirements Syntax) + RFC 2119
> 본 문서는 [design.md](./design.md) 및 [ADR-2026-001](../../../docs/adr/2026-001-web-ux-refactor.md) 결정을 정식 요구사항으로 변환한다.

## Glossary

본 스펙은 `.gido/artifacts/glossary.md`의 다음 용어를 참조한다:
- Operator Mode / Developer Mode
- 9단계 표준 워크플로우 (9-Stage Workflow)
- 관제센터 (Operations Center) UX

## Context

### Current State
- GIDO 웹은 React 19 + Vite 8 + Tailwind v4 + TypeScript 6 스택으로 작성
- `GIDO/web/src/pages/`에 31개 페이지가 평탄(flat) 구조로 분산
- `GIDO/web/src/components/`는 도메인별(specs/, muse/, quality/, copula/, mapping/)로 분리
- 컴포넌트 라이브러리 미사용, 디자인 토큰 미정의

### Dependencies
- 신규: `shadcn/ui` (Radix 기반, 소스 복사 형태)
- 신규: `@radix-ui/*` (shadcn 내부 의존)
- 유지: React 19, Tailwind v4, react-router-dom v7, TanStack Query v5

### Related Files
- 설계: `.gido/specs/gido-ux-refactor/design.md`
- 결정: `docs/adr/2026-001-web-ux-refactor.md`
- 용어: `.gido/artifacts/glossary.md`
- 영향 코드 루트: `GIDO/web/src/`
- 라우트 매핑: `docs/route-migration.md` (작성 예정, G-SFR-IA-003)

## 1. 정보 아키텍처 (Information Architecture)

### 🟢 G-SFR-IA-001 — 5뷰 최상위 IA (MVP)

WHILE GIDO 웹 앱이 실행 중인 동안,
시스템은 최상위 사이드바에 정확히 **5개 뷰**(`Overview`, `Workflow`, `Quality & Compliance`, `AI Engines`, `Projects`)만을 **MUST** 노출한다.

**제외 조건**: 기존 31개 페이지의 직접 노출은 **MUST NOT** 허용된다. 단, 5뷰 내부 라우트(예: `/workflow/validate`)로 접근하는 것은 허용된다.

### 🟢 G-SFR-IA-002 — 5뷰 페이지 흡수 매핑 (MVP)

시스템은 기존 31개 페이지를 다음 매핑에 따라 흡수해야 **MUST** 한다:
- `Overview` ← Dashboard, Constitution, Phases
- `Workflow` ← SpecList, SpecDetail, Validation, AutoFix, HadaReview, Diff
- `Quality & Compliance` ← Quality, Compliance, GapAnalysis, Impact, SyncStatus
- `AI Engines` ← MuseDashboard, MuseInstincts, MuseMemory, MusePatterns, MuseSearch, CopulaPage, FdePage
- `Projects` ← ProjectContextPage, SteeringPage, MappingPage, Search, Guide

각 흡수된 경로는 **MUST** 새 라우트로의 308 리다이렉트를 갖는다 (북마크 호환).

### 🔵 G-SFR-IA-003 — 라우트 매핑 표 (Core)

시스템은 `docs/route-migration.md`에 구→신 라우트 매핑 표를 **MUST** 유지해야 하며, 31개 항목이 모두 매핑되어야 한다.

---

## 2. 9단계 워크플로우 위젯

### 🟢 G-UIR-WF-001 — 9단계 띠 영구 표시 (MVP)

WHEN 사용자가 `Overview` 뷰에 진입하면,
시스템은 화면 중앙 영역에 9단계(`Brainstorm` → `Spec New` → `Validate` → `Code Create` → `Analyze Gap` → `Code Review` → `Quality Check` → `Gate Check` → `Code Ship`) 진행 띠를 **MUST** 렌더링한다.

### 🟢 G-UIR-WF-002 — 현재 단계 강조 (MVP)

WHEN 활성 프로젝트가 특정 단계를 실행 중이면,
시스템은 해당 단계 카드에 시각적 강조(테두리·배경)를 **MUST** 적용한다.

### 🔵 G-UIR-WF-003 — 단계 드릴다운 (Core)

WHEN 사용자가 단계 카드를 클릭하면,
시스템은 `/workflow/{stage}` 경로로 **MUST** 이동한다.

### 🟡 G-UIR-WF-004 — 호버 미니맵 (Product)

WHEN 사용자가 단계 카드 위에 200ms 이상 마우스를 호버하면,
시스템은 해당 단계의 최근 활동·이슈·평균 소요시간을 담은 미니카드를 **SHOULD** 표시한다.

---

## 3. 이중 모드 (Operator / Developer)

### 🟢 G-UIR-MODE-001 — 헤더 모드 토글 (MVP)

시스템은 헤더 우측에 `Operator`/`Developer` 토글을 **MUST** 제공한다.

### 🟢 G-UIR-MODE-002 — 즉시 전환 (MVP)

WHEN 사용자가 모드 토글을 변경하면,
시스템은 페이지 리로드 없이 **MUST** 위젯 표현을 즉시 갱신한다.

### 🔵 G-UIR-MODE-003 — 모드별 위젯 적응 (Core)

WHILE `Operator` 모드인 동안, 동일 위젯은 집계 표현(파이/도넛/카운터/추세)을 **SHOULD** 우선한다.
WHILE `Developer` 모드인 동안, 동일 위젯은 디테일 표현(테이블/diff/코드/로그)을 **SHOULD** 우선한다.

### 🔵 G-UIR-MODE-004 — URL 동일성 (Core)

WHEN 모드가 전환되더라도,
시스템은 현재 URL 경로를 **MUST NOT** 변경한다 (북마크 호환).

### 🔵 G-UIR-MODE-005 — 모드 상태 영속화 (Core)

시스템은 사용자의 마지막 모드 선택을 `localStorage`에 **MUST** 저장하고, 다음 방문 시 복원해야 한다.

---

## 4. 컴포넌트 시스템

### 🟢 G-STR-COMP-001 — shadcn/ui 도입 (MVP)

시스템은 `shadcn/ui`(Radix 기반) 컴포넌트 라이브러리를 **MUST** 도입하며, 모든 신규 UI 요소는 shadcn 또는 그 위에 구축된 GIDO 래퍼 컴포넌트를 우선 사용해야 한다.

### 🟢 G-STR-COMP-002 — 코드 직접 소유 (MVP)

shadcn 컴포넌트는 `GIDO/web/src/components/ui/`에 소스 형태로 **MUST** 복사·관리되며, 외부 npm 패키지 의존성으로 두지 **MUST NOT** 한다.

### 🔵 G-STR-COMP-003 — 표준 컴포넌트 세트 (Core)

시스템은 최소 다음 shadcn 컴포넌트를 도입해야 **MUST** 한다: `Card`, `Tabs`, `Table`, `Dialog`, `DropdownMenu`, `Toast`, `Tooltip`, `Badge`, `Button`, `Input`.

---

## 5. 디자인 토큰 (5-tier)

### 🟢 G-DAR-TOKEN-001 — 5계층 토큰 구조 (MVP)

시스템은 디자인 토큰을 다음 5계층으로 **MUST** 구성한다:
1. **Primitive** — 절대값 (`color.slate.900`, `size.4`)
2. **Reference** — 브랜드 매핑 (`brand.primary` → Primitive)
3. **System** — 의미 (`bg.surface`, `text.primary`)
4. **Component** — 컴포넌트 토큰 (`button.primary.bg`)
5. **Variant** — 변형 (`button.primary.bg.hover`)

### 🟢 G-DAR-TOKEN-002 — CSS Variables 구현 (MVP)

토큰은 `GIDO/web/src/styles/tokens/{1-primitive,2-reference,3-system,4-component,5-variant}.css`에 CSS 변수로 **MUST** 구현된다.

### 🟢 G-DAR-TOKEN-003 — 다크 모드 기본 (MVP)

WHEN 사용자가 처음 GIDO 웹에 접속하면,
시스템은 다크 모드를 기본으로 **MUST** 적용한다.

### 🟡 G-DAR-TOKEN-004 — 라이트 모드 전환 (Product)

WHEN 사용자가 테마 토글을 변경하면,
시스템은 `[data-theme=light]` 속성을 `<html>`에 부여하고, System 레이어만 재정의하여 라이트 모드를 **SHOULD** 적용한다.

### 🔴 G-DAR-TOKEN-005 — 브랜드 교체 (RFP)

시스템은 Reference 레이어 단일 파일 교체만으로 브랜드 색·로고를 변경할 수 있는 구조를 **SHOULD** 갖춰야 한다.

### 🔴 G-DAR-TOKEN-006 — Native 포팅 export (RFP)

시스템은 Primitive·Reference·System 레이어를 JSON 형식으로 export하는 빌드 스크립트를 **SHOULD** 제공한다.

### 🔵 G-DAR-TOKEN-007 — 토큰 거버넌스 (Core)

WHEN 개발자가 토큰을 수정할 때,
시스템은 다음 거버넌스를 **MUST** 강제한다:
- Primitive 추가: 디자인 시스템 오너만
- Reference 수정: 브랜드 담당자
- System 수정: 디자인 시스템 오너 + PR 리뷰 1인
- Component/Variant 수정: 컴포넌트 작성자 자유

거버넌스 위반은 CI에서 PR 라벨 검사로 **SHOULD** 차단한다.

---

## 6. Overview 뷰 (관제센터)

### 🟢 G-UIR-OV-001 — KPI 카드 영역 (MVP)

시스템은 Overview 상단에 다음 KPI 카드를 **MUST** 표시한다: 스펙 커버리지, TDD 패스율, 컴플라이언스 점수, 품질 게이트, 진행 중 실험, 보안 이슈, 빌드 안정성, 요구사항 드리프트.

### 🔵 G-UIR-OV-002 — AI 엔진 상태 (Core)

시스템은 Overview에 Sponte·MUSE·Copula·FDE 4개 엔진의 실시간 상태(ACTIVE/RUNNING/LIMIT 등)를 **MUST** 표시한다.

### 🔵 G-UIR-OV-003 — 도메인별 프로젝트 분포 (Core)

시스템은 Overview에 전체 프로젝트의 도메인 분류(IT/공공/금융/의료/제조/건설) 도넛 차트를 **SHOULD** 표시한다.

### 🔵 G-UIR-OV-004 — 실시간 로그 스트림 (Core)

WHILE Overview가 활성 상태인 동안,
시스템은 최근 시스템 로그를 1초 이내 지연으로 스트리밍하여 **SHOULD** 표시한다.

### 🟡 G-UIR-OV-005 — 활동 스트림 (Product)

시스템은 Overview 우측에 시스템 활동(spec validate, code commit, test passed, quality check 등)을 시간순으로 **SHOULD** 표시한다.

---

## 7. 개별 프로젝트 뷰

### 🔵 G-UIR-PROJ-001 — 프로젝트 진입 시 간소화 (Core)

WHEN 사용자가 특정 프로젝트로 진입하면,
시스템은 KPI 위젯을 **MUST NOT** 표시하고, 다음 두 영역만 **MUST** 렌더링한다:
1. 상단: 해당 프로젝트의 9단계 진행 타임라인 (브레드크럼 역할)
2. 하단: 현재 단계의 작업면 전체 폭

---

## 8. 성능 (Performance)

### 🔵 G-PER-OV-001 — Overview 첫 페인트 (Core)

WHEN 사용자가 `Overview`에 진입하면,
시스템은 First Contentful Paint를 1.5초 이내, Largest Contentful Paint를 2.5초 이내에 **MUST** 완료한다 (목표: 일반 4G 네트워크, 평균 데스크톱).

### 🔵 G-PER-MODE-001 — 모드 전환 지연 (Core)

WHEN 사용자가 Operator/Developer 모드를 토글하면,
시스템은 100ms 이내에 모든 가시 위젯의 표현 갱신을 **MUST** 완료한다.

### 🟡 G-PER-LOG-001 — 로그 스트리밍 지연 (Product)

시스템은 서버 로그 발생 시점부터 클라이언트 표시까지 **SHOULD** 1초 이내 지연만을 허용한다.

---

## 9. 마이그레이션

### 🟢 G-SFR-MIG-001 — 격리 브랜치 (MVP)

본 리팩토링의 모든 작업은 `feature/ux-v2` 브랜치에서 **MUST** 수행되며, `main`으로의 머지는 일괄 PR로 단 한 번 발생해야 한다.

### 🟢 G-SFR-MIG-002 — 라우트 리다이렉트 (MVP)

시스템 출시 시점에 기존 31개 라우트는 새 라우트로의 308 리다이렉트를 **MUST** 가져야 한다.

### 🔵 G-SFR-MIG-003 — 회귀 테스트 (Core)

머지 전, 시스템은 기존 31개 라우트의 핵심 사용자 동선(스펙 작성, 코드 생성, 품질 확인) 각 1개씩 최소 3개의 E2E 테스트를 **MUST** 통과해야 한다.

---

## 10. 접근성 / 표준

### 🟡 G-STR-A11Y-001 — WCAG AA (Product)

시스템은 WCAG 2.1 AA 수준을 **SHOULD** 충족해야 한다 (대비비 4.5:1, 키보드 내비게이션, ARIA 라벨).

### 🔵 G-STR-A11Y-002 — 키보드 내비게이션 (Core)

시스템의 모든 인터랙티브 요소는 키보드(Tab/Shift+Tab/Enter/Space/Esc)로 **MUST** 접근 가능해야 한다.

---

## 10b. 보안 요구사항 (G-SER)

### 🟢 G-SER-XSS-001 — XSS 방지 (MVP)

WHEN 사용자가 입력한 텍스트 또는 API 응답이 UI에 표시될 때,
시스템은 React의 기본 escaping을 **MUST** 사용하고, `dangerouslySetInnerHTML`은 마크다운 렌더러(`react-markdown`) 외에는 **MUST NOT** 사용한다.

### 🟢 G-SER-UX-AUTH-001 — 인증 토큰 보호 (MVP)

WHEN 인증 토큰을 클라이언트에 저장할 때,
시스템은 `httpOnly` 쿠키를 **MUST** 우선하고, `localStorage`에는 토큰을 **MUST NOT** 저장한다.
모드 토글(G-UIR-MODE-005)과 같은 비민감 상태만 `localStorage`에 저장 허용된다.

### 🔵 G-SER-CSP-001 — Content Security Policy (Core)

시스템은 production 빌드에 다음 CSP 헤더를 **MUST** 적용한다:
`default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'`

### 🔵 G-SER-DEP-001 — 의존성 취약점 (Core, K-SEC-003)

WHEN shadcn 또는 Radix 의존성을 추가할 때,
시스템은 `bun audit` 결과에서 HIGH 이상 취약점이 0개임을 **MUST** 확인해야 한다.

## 11. 헌법 준수 (G-COR-CONST)

### 🟢 G-COR-CONST-001 — TDD (MVP, K-TDD-001)

신규 컴포넌트는 테스트 파일(`*.test.tsx`)을 **MUST** 먼저 작성한 뒤 구현한다. 테스트 없는 머지는 **MUST NOT** 허용된다.

### 🟢 G-COR-CONST-002 — 정규소스 단일성 (MVP, K-INV-001)

디자인 토큰의 정규소스는 `GIDO/web/src/styles/tokens/`로 **MUST** 단일화한다. Tailwind 임의 색·하드코딩 hex 값은 **MUST NOT** 사용한다.

### 🟢 G-COR-CONST-003 — 책임분리 (MVP, K-INV-002)

각 뷰는 단일 책임만 가져야 하며, 페이지 컴포넌트의 메서드/훅 수는 **SHOULD** 15개를 초과하지 않는다.

### 🔵 G-COR-CONST-004 — 일관성 (Core, K-INV-003)

API 호출 훅은 `useGidoQuery*` 프리픽스, 변경 훅은 `useGidoMutate*` 프리픽스로 **MUST** 통일한다.

### 🟢 G-COR-CONST-005 — 설계우선 (MVP, K-INV-007)

본 스펙·design.md·ADR-2026-001이 사전 작성되었으며, 모든 PR 설명은 본 스펙의 요구사항 ID를 **MUST** 참조해야 한다.

### 🔵 G-COR-CONST-006 — AI 생성 콘텐츠 표시 (Core, K-LAW_004)

AI가 생성한 위젯·코드·문서가 UI에 노출되는 경우, 시스템은 "AI 생성" 라벨을 **MUST** 표시한다.

---

## 12. 비목표 (Non-Goals)

본 스펙은 다음을 **MUST NOT** 다룬다:
- 백엔드 REST API의 변경
- 인증·권한 모델의 변경
- 모바일 반응형 최적화 (데스크톱 우선)
- i18n 다국어 확장

## 13. 인수 시나리오 (Given-When-Then)

본 스펙의 핵심 요구사항은 [acceptance.md](./acceptance.md)에 GWT 형식으로 상세 기술되어 있다. 검증기 통과를 위해 대표 시나리오 3건을 본 문서에도 포함한다.

### GWT-1: 5뷰 IA 강제 (G-SFR-IA-001)

**GIVEN** GIDO 웹이 새 IA로 빌드된 상태에서
**WHEN** 사용자가 사이드바를 확인하면
**THEN** 정확히 5개 아이템(`Overview`, `Workflow`, `Quality & Compliance`, `AI Engines`, `Projects`)만 노출되어야 한다

### GWT-2: 이중 모드 즉시 전환 (G-UIR-MODE-002, G-PER-MODE-001)

**GIVEN** 사용자가 Operator 모드로 Overview를 보고 있을 때
**WHEN** 헤더 토글을 Developer로 변경하면
**THEN** 페이지 리로드 없이 위젯이 디테일 표현으로 100ms 이내에 갱신되어야 하며, URL 경로는 변경되지 않아야 한다

### GWT-3: 9단계 드릴다운 (G-UIR-WF-003)

**GIVEN** Overview 뷰에서 9단계 워크플로우 띠가 표시된 상태에서
**WHEN** 사용자가 `Validate` 단계 카드를 클릭하면
**THEN** URL은 `/workflow/validate`로 변경되어야 하고 해당 단계 페이지가 렌더링되어야 한다

## 14. 추적가능성 (RTM — Requirements Traceability Matrix)

| 요구사항 ID | 구현 경로 (예정) | 테스트 경로 (예정) | ADR |
|------------|----------------|------------------|-----|
| G-SFR-IA-001 | `GIDO/web/src/AppRouter.tsx`, `components/layout/Sidebar.tsx` | `Sidebar.test.tsx` | ADR-2026-001 #1 |
| G-SFR-IA-002 | `GIDO/web/src/redirects.ts` | `redirects.test.ts` | ADR-2026-001 #1 |
| G-SFR-IA-003 | `docs/route-migration.md` | `route-migration.test.ts` | — |
| G-UIR-WF-001~004 | `components/workflow/WorkflowStrip.tsx` | `WorkflowStrip.test.tsx` | ADR-2026-001 #3 |
| G-UIR-MODE-001~005 | `components/layout/ModeToggle.tsx`, `hooks/useGidoMode.ts` | `ModeToggle.test.tsx` | ADR-2026-001 #2 |
| G-STR-COMP-001~003 | `GIDO/web/components.json`, `src/components/ui/*` | shadcn 단위 테스트 | ADR-2026-001 #4 |
| G-DAR-TOKEN-001~007 | `GIDO/web/src/styles/tokens/{1-5}-*.css` | 토큰 거버넌스 CI | ADR-2026-001 #5 |
| G-UIR-OV-001~005 | `pages/Overview.tsx` | `Overview.test.tsx` | ADR-2026-001 #3 |
| G-UIR-PROJ-001 | `pages/ProjectDetail.tsx` | `ProjectDetail.test.tsx` | — |
| G-PER-OV-001 | Lighthouse CI | `lighthouse.config.js` | — |
| G-SFR-MIG-001~003 | git workflow + CI | E2E 3건 | ADR-2026-001 #6 |
| G-SER-XSS-001 | ESLint rule | lint job | — |
| G-SER-UX-AUTH-001 | auth 미들웨어 | auth 테스트 | — |
| G-COR-CONST-001~006 | TDD 강제, ESLint, AiBadge | 각 PR 검증 | — |

## 15. 검증 기준

본 스펙은 다음 명령으로 검증된다:
```bash
gido check spec gido-ux-refactor
gido analyze gap gido-ux-refactor
```
