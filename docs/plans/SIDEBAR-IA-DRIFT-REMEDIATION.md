# 사이드바 IA 드리프트 교정 계획

- **날짜**: 2026-05-29
- **브랜치**: feature/ux-v2
- **근거 문서**: ADR 2026-001 (Web UX Refactor), `.gido/specs/gido-ux-refactor/`
- **출처**: `/gido:brainstorm` 진단 세션 (코드 근거 기반)

## 배경

현재 사이드바는 `Dashboard + 4그룹 × ~4항목 = 17개`로, 승인된 ADR 2026-001의 **5뷰 IA**(Overview / Workflow / Quality & Compliance / AI Engines / Projects)에서 드리프트했다. 사용자 지적("각 메뉴마다 워크플로우가 있는데 역할이 없음", "과도한 카드뷰")을 코드로 검증한 결과, 두 증상은 동일한 근본 원인 — **팬텀 목적지**(stage/tab 딥링크를 최상위 메뉴로 위장) — 에서 나온다.

## 결정 사항 (심층질의 확정)

| # | 결정 | 근거 |
|---|------|------|
| D1 | **Code/Review/Gate/System Status/Docs 5개 사이드바 항목 제거 → 호스트 페이지 내부 탭으로 강등.** 사이드바를 ADR 5뷰로 환원 | ADR 2026-001, `QualityCompliance`가 증명한 탭 패턴 |
| D2 | **Workflow 대시보드 모드 제거** (`WorkflowDashboard`의 KPI/Line/Bar/Donut). Workflow는 파이프라인 띠 + stage 작업큐만. 차트 대시보드는 Overview 독점 | 관제(Overview) vs 작업동선(Workflow) 역할 분리 |
| D3 | **Overview의 focused-spec 뷰 제거** → 스펙 상세는 `/specs/:id` 단일화. 헤더 스펙 드롭다운은 `/specs/:id`로 라우팅 | K-INV-001 정규소스 단일성 |
| D4 | **WorkflowStrip**: Workflow(주 네비게이터)+Overview(요약 띠) 유지, **Projects에서 제거** | ADR은 Overview 영구 위젯만 지정, Projects 띠는 미지정 드리프트 |
| D5 | **RightSidebar 제거**(액션 버튼은 본문 상단 액션바로 흡수). **StagePlaybook 3카드 → 1 안내 블록**으로 압축 | 빠른통계가 KPI와 중복, YAGNI |
| D6 | **AI Engines 현행 유지** (범위 제외) | 엔진별 도메인 특성이 강해 별도 설계 필요, 빅뱅 회귀폭 축소 |

## 영향 파일 (1차 추정)

- `GIDO/web/src/components/layout/Sidebar.tsx` — NAV_GROUPS 5뷰로 환원 (D1, D4)
- `GIDO/web/src/AppRouter.tsx` — `/workflow/:stage` 등 stage 라우트 → 내부 탭 처리, 리다이렉트 정비 (D1)
- `GIDO/web/src/pages/Workflow.tsx` — `WorkflowDashboard` 제거, RightSidebar 제거, StagePlaybook 압축 (D2, D5)
- `GIDO/web/src/pages/Overview.tsx` — focused 뷰 분리/제거 (D3)
- `GIDO/web/src/pages/Projects.tsx` — WorkflowStrip 제거 (D4)
- `GIDO/web/src/components/layout/Layout.tsx` — 헤더 스펙 드롭다운 라우팅 변경 (D3)

## Tech Stack (잠금 — 재논의 없음)

ADR 2026-001 / design.md 기준: Tailwind v4 + shadcn/ui + 5-tier 토큰 + 다크모드 기본. 이번 작업은 IA 교정이며 스택 변경 없음.

## 비적용 (의도적 제외)

- 새 ADR 미작성: 본 계획은 승인된 ADR 2026-001로의 **복귀(드리프트 교정)**이며, 새로운 비가역·놀라운 트레이드오프 결정이 아니다. 기존 ADR + `gido-ux-refactor` 스펙 갱신으로 추적성 확보.
- AI Engines / CopulaGraph 리팩토링 — 별도 후속.

## 다음 단계

`/gido:spec edit gido-ux-refactor` 로 위 D1~D6를 EARS+RFC 2119 요구사항으로 반영하거나, IA 교정 전용 스펙을 신규 생성한다.
