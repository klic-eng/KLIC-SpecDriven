# GIDO Web UX Refactoring — Design

> Source: `/gido:brainstorm` 세션 (2026-05-23)
> Status: Brainstorm 완료 → spec:new 대기
> Spec ID: `gido-ux-refactor`

## Problem

현재 GIDO 웹 대시보드는 31개 페이지가 평탄(flat)하게 분산되어 있어, 플랫폼 운영자 시점의 통합 조망과 개발자 시점의 작업 동선이 모두 약화되어 있다. 첨부 이미지(Operations Center 패러다임)와 같은 단일 관제센터 수준의 정보 통합·시각 계층이 필요하다.

## Goals

1. **31개 페이지 → 5~7개 핵심 뷰로 통폐합** (플랫폼 정체성 강화)
2. **단일 관제센터 UX** — 이미지 수준의 정보 밀도를 Overview에 집약
3. **이중 모드** — 운영자(Operator) / 개발자(Developer) 토글로 동일 IA 위에서 위젯 밀도 적응
4. **9단계 표준 워크플로우의 영구 시각화** — GIDO 차별점

## Non-Goals

- 백엔드 API 변경
- 인증/권한 모델 변경
- 모바일 최적화 (데스크톱 우선)

## Tech Stack

- **Framework**: React 19 + Vite 8 + TypeScript 6 (기존 유지)
- **CSS Framework**: Tailwind CSS v4 (기존 유지)
- **Component Library**: shadcn/ui (Radix 기반, 신규 도입)
- **Design Token Strategy**: 5-tier (Primitive → Reference → System → Component → Variant)
- **Dark Mode**: yes (기본), Light Mode 후순위
- **Multi-brand**: yes (향후 OEM/화이트라벨/크로스플랫폼 대비)
- **State**: TanStack Query v5 (유지), URL state 우선
- **Routing**: react-router-dom v7 (유지)
- **Charts**: recharts (유지)

## Information Architecture

### 최상위 5뷰

| 뷰 | 역할 | 흡수하는 기존 페이지 |
|---|---|---|
| **Overview** | 관제센터 단일 화면 (이미지 수준) | Dashboard, Constitution, Phases |
| **Workflow** | 9단계 워크플로우 + 스펙/코드/리뷰 통합 | SpecList, SpecDetail, Validation, AutoFix, HadaReview, Diff |
| **Quality & Compliance** | 품질·보안·규제 통합 | Quality, Compliance, GapAnalysis, Impact, SyncStatus |
| **AI Engines** | Sponte / MUSE / Copula / FDE | Muse(5), CopulaPage, FdePage |
| **Projects** | 다중 프로젝트 목록 + 개별 진입 | ProjectContextPage, SteeringPage, Mapping, Search, Guide |

### 개별 프로젝트 뷰 (Projects → :id)

- **상단**: 9단계 진행 타임라인 (브레드크럼 역할)
- **하단**: 현재 단계 작업면 풀 폭
- KPI 위젯은 Overview에 한정. 프로젝트 뷰는 컨텍스트에만 집중

## Interaction Model

### 모드 토글

- 위치: 헤더 우측 (Operator / Developer)
- 즉시 전환, URL 동일
- 적응 규칙:
  - Operator: 집계 위주(파이/도넛/카운터/추세)
  - Developer: 디테일 위주(테이블/diff/코드/로그)

### 9단계 워크플로우 띠

- Overview 중앙 영역에 항상 표시
- 각 단계 카드 **클릭** → 해당 단계 뷰로 드릴다운 (`/workflow/{stage}`)
- 각 단계 카드 **호버** → 미니 카드(최근 활동·이슈·소요시간)
- 현재 실행 중인 단계는 시각적으로 강조

## Design Token (5-tier)

```
1. Primitive    : 원시 값. color.slate.900, color.blue.500, size.4, radius.md ...
                  (브랜드/테마와 무관한 절대값)
2. Reference    : 브랜드 팔레트 참조. brand.primary → primitive.blue.500
                  (브랜드 교체 시 이 레이어만 갱신)
3. System       : 의미 토큰. bg.surface, bg.elevated, text.primary, text.muted,
                  border.default, status.success/warning/danger
                  (다크/라이트 테마 교체 지점)
4. Component    : 컴포넌트 토큰. button.primary.bg, card.bg, kpi.card.border
                  (컴포넌트 내부에서만 참조)
5. Variant      : 변형 토큰. button.primary.bg.hover, kpi.card.border.danger
                  (상태·강조·크기 변형)
```

**구현**: CSS Variables 5계층. 다크는 기본, 라이트는 `[data-theme=light]`에서 System 레이어 재정의. 브랜드 교체는 Reference 레이어 교체. Native 포팅 시 Primitive·Reference·System은 JSON으로 export 가능.

**Trade-off**: 단일 브랜드 시점에서는 과잉이지만, 멀티브랜드/화이트라벨/크로스플랫폼 확장이 이후 발생할 때 마이그레이션 비용을 선불한다.

## Migration

- **빅뱅 전환** (사용자 결정)
- 권장 실행 절차: `feature/ux-v2` 브랜치에서 완전 격리 → 일괄 PR
- 31개 페이지의 라우트·테스트·내부 링크·문서 동시 갱신
- pre-flight: `grep -r "from.*pages/" GIDO/web/src` 로 전체 임포트 영향 면적 확인

## Risks & Mitigations

| 위험 | 영향 | 완화책 |
|---|---|---|
| 빅뱅 회귀 폭 | 라우팅·북마크·테스트 동시 파손 | 격리 브랜치 + 라우트 매핑 표 사전 작성 |
| shadcn 학습 곡선 | 초기 1~2일 비용 | 핵심 컴포넌트(Card, Tabs, Table, Dialog)부터 단계 도입 |
| 정보 밀도 vs 가독성 | 이미지처럼 빽빽하면 신규 사용자 부담 | Operator 모드 기본, Developer 모드에서는 단일 컨텍스트 집중 |
| 5뷰 통폐합 시 일부 페이지 누락 | 기능 손실 | 본 문서의 매핑 표를 spec의 requirements 추적성으로 사용 |

## Decisions Log

- 2026-05-23: IA = 워크플로우 기반 + 역할 토글 (도메인 기반·완전 분리 기각)
- 2026-05-23: 컴포넌트 = shadcn/ui (자체 구현·현 상태 기각)
- 2026-05-23: 토큰 = 5-tier (멀티브랜드·화이트라벨·크로스플랫폼 확장 대비, basic·3-tier 기각)
- 2026-05-23: 마이그레이션 = 빅뱅 (점진·병존 기각 — 사용자 결정)
- 2026-05-23: 모드 전환 = 상단 토글 (별도 URL·계정고정 기각)
- 2026-05-23: 지식그래프 = ReactFlow 재사용 (D3 force-direct 기각 — 번들 추가 없음, 기존 diagram/과 일관성)
- 2026-05-23: 5탭 전원 풀샷(B) 구현 (경량(A) 기각 — 디자인 목표 대비 기능 누락)

## Phase 5 — 탭별 풀샷 구현 계획

### Phase 5A: 공유 차트/테이블 컴포넌트

| 컴포넌트 | 기술 | 사용 탭 |
|----------|------|---------|
| `KpiCard` (트렌드 화살표 포함) | 기존 확장 | 전 5탭 |
| `DataTable` (정렬/필터/페이지네이션) | shadcn Table 기반 | 대시, 워크플로우, 분석체크, 관리 |
| `LineChart` | recharts `LineChart` | 대시, 워크플로우, 관리 |
| `BarChart` | recharts `BarChart` | 워크플로우, 관리 |
| `DonutChart` | recharts `PieChart` (donut) | 대시, 워크플로우, 분석체크 |
| `CircularProgress` | SVG 반원 게이지 | 대시, AI엔진, 관리 |
| `RightSidebar` | shadcn Card + ScrollArea | 대시, 워크플로우 |
| `QuickStats` | KpiCard 변형 | 분석체크 |

### Phase 5B: 대시보드 풀샷

- 3-column 레이아웃 (좌 메인 / 우 사이드바)
- KpiCard 트렌드 화살표 + 스파크라인
- LineChart (Performance Over Time)
- 3도넛 (Status/Priority/Category)
- CircularProgress 스피드미터
- DataTable (정렬/페이지네이션)
- RightSidebar (Activity + Quick Stats + Actions)

### Phase 5C: 워크플로우 풀샷

- KPI 4종 카드
- LineChart + BarChart + DonutChart
- DataTable (상태배지/프로그레스바)
- RightSidebar
- 워크플로우 특화 필터 (단계/상태)

### Phase 5D: 분석체크 풀샷

- QuickStats 6종 메트릭
- DataTable (검색/필터/정렬/상태배지/프로그레스바)
- 3도넛
- HeatmapGrid (CSS grid 기반)
- DependencyGraph (ReactFlow)
- SyncStatusTree

### Phase 5E: AI엔진 풀샷

- 에이전트 메트릭 카드 (Tokens/Tasks/Inferences/Latency)
- KnowledgeGraph (ReactFlow force-directed)
- CircularProgress 3종 (Memory/CPU/Network)
- EngineConfigForm (모델/temperature/max tokens)
- AutonomousMode 토글
- ExecutionLog (타임스탬프/필터/스크롤)

### Phase 5F: 관리 풀샷

- KPI 4종 (Total/Active/Completed/Team)
- CircularProgress 2종 (Progress/Team Performance)
- BarChart (Weekly Progress)
- LineChart (Project Timeline)
- DataTable (프로젝트 리스트 + 프로그레스바 + 팀 아바타)
- TeamManagement (아바타/역할/상태/태스크)
- CreateProjectDialog (shadcn Dialog)

## Next Steps

1. Phase 5A부터 순차 구현 (`/gido:harness:ux` → `/gido:harness:build`)
2. 각 Phase 완료 시 `/gido:harness:verify` 품질 게이트
3. Phase 5F 완료 후 전체 통합 테스트
