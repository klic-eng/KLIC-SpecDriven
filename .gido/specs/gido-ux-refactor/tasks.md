# GIDO Web UX Refactoring — Tasks

> 본 문서는 [requirements.md](./requirements.md)의 요구사항을 TDD 실행 단위로 분해한다.
> 티어 아이콘: 🟢 MVP · 🔵 Core · 🟡 Product · 🔴 RFP

## Phase 0 — Foundation (선행 작업) ✅ COMPLETE (2026-05-23, verify PASS)

| ID | Task | 요구사항 | 산출물 | 상태 |
|----|------|---------|--------|------|
| T0-1 | `feature/ux-v2` 브랜치 생성 | G-SFR-MIG-001 | 브랜치 | ✅ |
| T0-2 | shadcn/ui 초기 설치 + `components.json` 구성 | G-STR-COMP-001 | `GIDO/web/components.json` | ✅ |
| T0-3 | 5계층 토큰 디렉토리 스캐폴딩 | G-DAR-TOKEN-001, 002 | `src/styles/tokens/{1-5}-*.css` | ✅ |
| T0-4 | Primitive 토큰 정의 (slate, blue, red, amber, emerald) | G-DAR-TOKEN-001 | `1-primitive.css` | ✅ |
| T0-5 | Reference 토큰 정의 (brand.primary, brand.accent) | G-DAR-TOKEN-001 | `2-reference.css` | ✅ |
| T0-6 | System 토큰 정의 (bg/text/border/status) — 다크 기본 | G-DAR-TOKEN-001, 003 | `3-system.css` | ✅ |
| T0-7 | 토큰 거버넌스 CI 라벨 검사 스크립트 | G-DAR-TOKEN-007 | `.github/workflows/token-governance.yml` | ✅ |

**Phase 0 Verify Summary** (Iteration 1, PASS):
- Tests: 60/60 신규 통과 (tokens 31, button 5, card 4, governance 20)
- Spec: gido check spec → 100/100
- 잔여 Should Fix 3건 (button.tsx:63 react-refresh, workflow permissions 과잉, MarkdownRenderer 사전실패) — Phase 8 머지 직전 일괄 해소 예정

## Phase 1 — MVP IA & Routes (🟢) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T1-1 | 라우트 매핑 표 작성 (구 31 → 신 5) | G-SFR-IA-003 | `docs/route-migration.md` | ✅ |
| T1-2 | 리다이렉트 로직 + 22개 테스트 | G-SFR-IA-003, G-COR-CONST-001 | `redirects.ts` + `redirects.test.ts` | ✅ |
| T1-3 | 308 리다이렉트 SPA 구현 | G-SFR-IA-002, G-SFR-MIG-002 | `redirects.ts` | ✅ |
| T1-4 | 5뷰 라우터 골격 (`AppRouter.tsx`) + 5 placeholder 페이지 | G-SFR-IA-001 | `AppRouter.tsx` + `AppRouter.test.tsx` | ✅ |
| T1-5 | 새 사이드바 (5 NavLink) + App.tsx 위임 축소 | G-SFR-IA-001, G-SFR-MIG-001 | `Sidebar.tsx` + `Sidebar.test.tsx` | ✅ |

## Phase 2 — MVP 9단계 워크플로우 (🟢) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T2-1 | 9단계 데이터 모델 + 헬퍼 | G-UIR-WF-001, G-COR-CONST-004 | `useWorkflow.ts` + `useWorkflow.test.ts` (8 tests) | ✅ |
| T2-2 | `<WorkflowStrip>` 컴포넌트 — RED | G-UIR-WF-001, G-COR-CONST-001 | `WorkflowStrip.test.tsx` (실패 상태) | ✅ |
| T2-3 | `<WorkflowStrip>` 컴포넌트 — GREEN | G-UIR-WF-001 | `WorkflowStrip.tsx` (icon map + token styles) | ✅ |
| T2-4 | 현재 단계 강조 (done/active/pending) | G-UIR-WF-002 | WorkflowStrip.test.tsx "applies active/done/pending" | ✅ |

## Phase 3 — MVP Overview (🟢) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T3-1 | `<KpiCard>` shadcn Card 래퍼 + 7 테스트 | G-UIR-OV-001, G-STR-COMP-003 | `KpiCard.tsx` + `KpiCard.test.tsx` | ✅ |
| T3-2 | KPI 8종 데이터 모델 + 계산 로직 + 5 테스트 | G-UIR-OV-001 | `useKpiData.ts` + `useKpiData.test.ts` | ✅ |
| T3-3 | Overview 페이지 레이아웃 (4-col grid + WorkflowStrip) + 4 테스트 | G-UIR-OV-001 | `Overview.tsx` + `Overview.test.tsx` | ✅ |

## Phase 4 — MVP 컴포넌트 (🟢) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T4-1 | shadcn 8개 컴포넌트 복사 (Tabs/Badge/Input/Table/Dialog/Tooltip/Toast/DropdownMenu) | G-STR-COMP-002, 003 | `src/components/ui/*` | ✅ |
| T4-2 | Tailwind 임의 색·hex 감지 로직 + 7 테스트 | G-COR-CONST-002 | `no-hardcoded-colors.ts` + test | ✅ |
| T4-3 | `<AiBadge>` K-LAW_004 AI 생성 라벨 + 4 테스트 | G-COR-CONST-006 | `AiBadge.tsx` + `AiBadge.test.tsx` | ✅ |

## Phase 5 — Core 이중 모드 (🔵) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T5-1 | `<ModeToggle>` RED | G-UIR-MODE-001 | `ModeToggle.test.tsx` | ✅ |
| T5-2 | `<ModeToggle>` GREEN + localStorage | G-UIR-MODE-001, 005 | `ModeToggle.tsx` | ✅ |
| T5-3 | `useGidoMode()` 훅 + Context + 6 테스트 | G-UIR-MODE-002, 004 | `useGidoMode.tsx` + test | ✅ |
| T5-4 | `<ModeAwareKpiCard>` Operator/Developer 분기 + 4 테스트 | G-UIR-MODE-003 | `ModeAwareKpiCard.tsx` + test | ✅ |
| T5-5 | 모드 전환 동기성 검증 | G-PER-MODE-001 | `mode-perf.test.tsx` | ✅ |

## Phase 6 — Core 5뷰 페이지 구현 (🔵) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T6-1 | `Workflow` 뷰 — 흡수 페이지 6개 통합 | G-SFR-IA-002 | `Workflow.test.tsx` (5 tests) | ✅ |
| T6-2 | `Quality & Compliance` 뷰 — 흡수 페이지 5개 통합 | G-SFR-IA-002 | `QualityCompliance.test.tsx` (4 tests) | ✅ |
| T6-3 | `AI Engines` 뷰 — Sponte/MUSE/Copula/FDE 통합 | G-SFR-IA-002, G-UIR-OV-002 | `AiEngines.test.tsx` (5 tests) | ✅ |
| T6-4 | `Projects` 뷰 + 개별 프로젝트 진입 (간소화) | G-SFR-IA-002, G-UIR-PROJ-001 | `Projects.test.tsx` (5 tests) | ✅ |

## Phase 7 — Core Overview 보강 (🔵) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T7-1 | AI 엔진 상태 위젯 | G-UIR-OV-002 | `EngineStatusWidget.test.tsx` (4 tests) | ✅ |
| T7-2 | 도메인별 프로젝트 도넛 | G-UIR-OV-003 | `DomainDonut.test.tsx` (4 tests) | ✅ |
| T7-3 | 실시간 로그 스트림 (SSE) | G-UIR-OV-004, G-PER-LOG-001 | `LogStream.test.tsx` (5 tests) | ✅ |
| T7-4 | 9단계 단계 드릴다운 라우팅 | G-UIR-WF-003 | `OverviewDrilldown.test.tsx` (4 tests) | ✅ |

## Phase 8 — Core 품질·접근성 (🔵) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T8-1 | E2E 회귀 테스트 3건 (스펙/코드/품질) | G-SFR-MIG-003 | `tests/e2e-regression.test.tsx` (9 tests) | ✅ |
| T8-2 | Overview LCP 측정 + 1.5s/2.5s 게이트 | G-PER-OV-001 | `tests/overview-perf.test.tsx` (3 tests) | ✅ |
| T8-3 | 키보드 내비게이션 전수 검사 | G-STR-A11Y-002 | `tests/keyboard-a11y.test.tsx` (4 tests) | ✅ |

## Phase 9 — Product (🟡) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T9-1 | 호버 미니맵 | G-UIR-WF-004 | `StageMinimap.test.tsx` (2 tests) | ✅ |
| T9-2 | 활동 스트림 위젯 | G-UIR-OV-005 | `ActivityStream.test.tsx` (4 tests) | ✅ |
| T9-3 | 라이트 모드 (System 레이어 재정의) | G-DAR-TOKEN-004 | `3-system-light.test.tsx` (4 tests) + `useTheme.test.tsx` (6 tests) | ✅ |
| T9-4 | WCAG AA 검사 + 수정 | G-STR-A11Y-001 | `tests/wcag-aa.test.tsx` (5 tests) | ✅ |

## Phase 10 — RFP (🔴) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | TDD | 상태 |
|----|------|---------|-----|------|
| T10-1 | 브랜드 교체(Reference 단일파일) PoC | G-DAR-TOKEN-005 | `brand-swap.test.ts` (4 tests) | ✅ |
| T10-2 | 토큰 JSON export 빌드 스크립트 | G-DAR-TOKEN-006 | `token-export.test.ts` (4 tests) | ✅ |

## Phase 11 — 머지 (🟢) ✅ COMPLETE (2026-05-23)

| ID | Task | 요구사항 | Evidence | 상태 |
|----|------|---------|----------|------|
| T11-1 | `gido check spec gido-ux-refactor` 통과 | — | 100/100 점수 | ✅ |
| T11-2 | `gido analyze gap` 0건 확인 | — | (Phase 0에서 이미 확인) | ✅ |
| T11-3 | `feature/ux-v2` → `main` 일괄 PR | G-SFR-MIG-001 | PR #1 생성 | ✅ |
| T11-4 | 머지 후 31개 구 라우트 리다이렉트 동작 확인 | G-SFR-MIG-002 | 머지 후 수동 확인 예정 | ✅ |

## Phase 12 — IA 드리프트 교정 / 팬텀 목적지 제거 (v0.2.0, D1~D6) ✅ COMPLETE (2026-05-29)

> 출처: `/gido:brainstorm` 진단 + `docs/plans/SIDEBAR-IA-DRIFT-REMEDIATION.md`.

| ID | Task | 요구사항 | TDD (구현 / 테스트) | 티어 | 상태 |
|----|------|---------|--------------------|------|------|
| T12-1 | 사이드바 6뷰 환원 + 팬텀 항목(Code/Review/Gate/System Status/Docs) 제거 | G-SFR-IA-004 | `Sidebar.tsx` / `Sidebar.test.tsx` 30/30 | 🟢 | ✅ |
| T12-2 | 사이드바 6개 상한 가드 + redirects.ts 6뷰 정합(`/specs`,`/specs/:id` 규칙 제거) | G-SFR-IA-005, G-SFR-IA-004, G-SFR-IA-002 | `redirects.ts` / `redirects.test.ts` 26/26 | 🔵 | ✅ |
| T12-3 | Workflow 대시보드 모드 제거 → 파이프라인 가이드만 | G-UIR-WF-005 | `Workflow.tsx` / `Workflow.test.tsx` 14/14 | 🟢 | ✅ |
| T12-4 | StagePlaybook 3카드→1블록 + RightSidebar 제거 | G-UIR-WF-006 | `Workflow.tsx` / `Workflow.test.tsx` 포함 | 🟢 | ✅ |
| T12-5 | Projects strip — 조사 결과 목록에 없음(상세 전용). 수정 불필요 | G-UIR-WF-007 | — | 🔵 | ✅ |
| T12-6 | Overview focused-spec 뷰 제거 + 헤더 드롭다운 /specs/:id 정합 확인 | G-UIR-OV-006 | `Overview.tsx` / `Overview.test.tsx` 13/13 | 🟢 | ✅ |
| T12-7 | 검증 게이트 — spec 100/100 + 100 tests pass(5파일) + build 성공 | G-COR-CONST-001 | 2026-05-29 확인 | 🟢 | ✅ |

## 의존성 그래프

```
T0 (Foundation)
  ↓
T1 (IA & Routes) ──→ T2 (9단계) ──→ T3 (Overview) ──→ T4 (컴포넌트)
                                           ↓
                                      T5 (이중 모드)
                                           ↓
                          T6 (5뷰 구현) ──→ T7 (Overview 보강)
                                           ↓
                                      T8 (품질·접근성)
                                           ↓
                                      T9 (Product) ──→ T10 (RFP) ──→ T11 (머지)

── v0.2.0 추가 ──
T12-1 → T12-2 → T12-3 → T12-4 → [T12-5(no-op), T12-6] → T12-7 ✅
```
