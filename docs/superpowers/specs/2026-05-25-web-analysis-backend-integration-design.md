# Web Analysis Backend Integration 설계

**날짜:** 2026-05-25
**상태:** Approved
**범위:** `/web-analysis` 페이지를 전용 `/api/web-analysis/*` 백엔드 계약에 연결
**목표:** 현재 `useQualityDashboard`/`useSpecs`/`useGap`/`useSync`에서 파생하는 임시 데이터 흐름을 제거하고, Web Analysis 전용 API 8개와 실행 mutation 1개를 실제 UI 패널에 연결한다.

---

## 1. 배경

`WebAnalysis.tsx`는 현재 전용 백엔드가 있음에도 다음 범용 데이터 소스에서 화면 분석 값을 파생한다.

| 현재 소스 | 문제 |
|-----------|------|
| `useQualityDashboard()` | 품질 대시보드 지표를 WCAG/사용성 점수처럼 재해석 |
| `useSpecs()` | 스펙 목록을 화면 목록으로 변환 |
| `useGap()` | 갭 분석 결과를 접근성 미준수 수로 재해석 |
| `useSync()` | orphan 수를 WCAG 해당 없음 항목으로 재해석 |

Rust 백엔드에는 이미 `/api/web-analysis/*` 엔드포인트가 존재한다. 이번 개편은 **백엔드 신설이 아니라 프론트엔드 계약 연결**이 핵심이다.

---

## 2. 구현 대상

### API 계약

| 프론트 훅 | HTTP | Rust 라우트 | 용도 |
|----------|------|-------------|------|
| `useWebAnalysisStatus()` | `GET /api/web-analysis/status` | `web_analysis_status_handler` | 현재 분석 상태, 선택 스펙, 단계 진행 |
| `useStartWebAnalysis()` | `POST /api/web-analysis/run` | `web_analysis_run_handler` | 새 분석 실행 요청 |
| `useWebAnalysisScreens()` | `GET /api/web-analysis/screens` | `web_analysis_screens_handler` | 화면 목록 |
| `useWebAnalysisWcag()` | `GET /api/web-analysis/wcag` | `web_analysis_wcg_handler` | WCAG 준수 요약 |
| `useWebAnalysisIa()` | `GET /api/web-analysis/ia` | `web_analysis_ia_handler` | 정보 구조 |
| `useWebAnalysisDesignSystem()` | `GET /api/web-analysis/design-system` | `web_analysis_design_system_handler` | 디자인 시스템 일관성 |
| `useWebAnalysisUsability()` | `GET /api/web-analysis/usability` | `web_analysis_usability_handler` | 사용성 점수 |
| `useWebAnalysisResponsive()` | `GET /api/web-analysis/responsive` | `web_analysis_responsive_handler` | 반응형 상태 |
| `useWebAnalysisIssues()` | `GET /api/web-analysis/issues` | `web_analysis_issues_handler` | 접근성 이슈 |

### 페이지 탭

기존 `/web-analysis` 라우트는 유지한다. 10개 탭은 전용 패널 컴포넌트로 분리한다.

| 탭 | 패널 | 데이터 |
|----|------|--------|
| 개요 | `OverviewPanel` | status |
| 정보 구조(IA) | `IaPanel` | ia |
| 화면 목록 | `ScreensPanel` | screens |
| WCAG 2.2 | `WcagPanel` | wcag |
| 디자인 시스템 | `DesignSystemPanel` | design-system |
| 사용성 평가 | `UsabilityPanel` | usability |
| 접근성 이슈 | `IssuesPanel` | issues |
| 컴포넌트 분석 | `ResponsivePanel` | responsive 재사용 |
| 프로토타입 | `PrototypesPanel` | FDE 링크 안내 |
| 리포트 | `ReportPanel` | status + wcag + usability 조합 |

---

## 3. 범위 외

- Rust 백엔드 신규 분석 알고리즘 작성
- `/api/web-analysis/*` 응답 shape 변경
- FDE 프로토타입 관리 화면 통합
- 컴포넌트 분석 전용 백엔드 엔드포인트 신설
- WebAnalysis 히스토리/템플릿 기능 구현
- Sponte/MUSE/Copula 엔진별 페이지 개편

---

## 4. 아키텍처

### 파일 구조

```
GIDO/web/src/
├── types/
│   └── web-analysis.ts
├── api/
│   └── web-analysis.ts
├── hooks/
│   └── useWebAnalysis.ts
├── components/web-analysis/
│   └── panels/
│       ├── OverviewPanel.tsx
│       ├── IaPanel.tsx
│       ├── ScreensPanel.tsx
│       ├── WcagPanel.tsx
│       ├── DesignSystemPanel.tsx
│       ├── UsabilityPanel.tsx
│       ├── IssuesPanel.tsx
│       ├── ResponsivePanel.tsx
│       ├── PrototypesPanel.tsx
│       └── ReportPanel.tsx
└── pages/
    └── WebAnalysis.tsx
```

### 데이터 흐름

```
WebAnalysis.tsx
  ├── useWebAnalysisStatus()       → context bar + selected_spec
  ├── useStartWebAnalysis()        → "+ 새 웹 분석"
  └── activeTab
       ├── OverviewPanel           → useWebAnalysisStatus()
       ├── IaPanel                 → useWebAnalysisIa()
       ├── ScreensPanel            → useWebAnalysisScreens()
       ├── WcagPanel               → useWebAnalysisWcag()
       ├── DesignSystemPanel       → useWebAnalysisDesignSystem()
       ├── UsabilityPanel          → useWebAnalysisUsability()
       ├── IssuesPanel             → useWebAnalysisIssues()
       ├── ResponsivePanel         → useWebAnalysisResponsive()
       ├── PrototypesPanel         → no query, /engines/fde link
       └── ReportPanel             → status + wcag + usability
```

`WebAnalysis.tsx`는 탭 상태와 상단 액션만 관리한다. 각 패널은 자체 훅으로 데이터를 가져오며 `useSpecs`, `useGap`, `useSync`, `useQualityDashboard`는 더 이상 WebAnalysis 페이지에서 호출하지 않는다.

---

## 5. UI 상세

### OverviewPanel

- 현재 선택 스펙, 버전, stage 표시
- `steps[]`를 6단계 진행 pill로 렌더링
- status 값은 `done`, `active`, `pending`만 허용
- Empty State: `분석 상태 데이터 없음`

### IaPanel

- KPI: depth, page_count, child count
- tree root name과 children 목록 표시
- Empty State: `정보 구조 데이터 없음`

### ScreensPanel

- `DataTable` 사용
- 컬럼: ID, 화면명, 유형, 우선순위, WCAG 점수, 상태
- status는 `good`, `warning`, `danger` 뱃지로 표현
- Empty State: `화면 데이터 없음`

### WcagPanel

- KPI: total, passed, partial, failed
- A/AA/AAA 수준 분포 표시
- Empty State: `WCAG 데이터 없음`

### DesignSystemPanel

- `consistency_score` 큰 점수 또는 `CircularProgress`
- checks 리스트와 score bar
- Empty State: `디자인 시스템 데이터 없음`

### UsabilityPanel

- `scores` map 전체를 카드/바 형태로 렌더링
- 항목 수를 하드코딩하지 않고 `Object.entries(scores)` 사용
- Empty State: `사용성 데이터 없음`

### IssuesPanel

- severity 정렬: `critical > warning > info`
- title, count, severity badge 표시
- Empty State: `접근성 이슈가 없습니다`

### ResponsivePanel

- desktop/tablet/mobile 3개 device card
- width, status 표시
- 컴포넌트 분석 탭에서도 같은 패널을 재사용하되 문구는 "반응형/컴포넌트 상태"로 표현
- Empty State: `반응형 데이터 없음`

### PrototypesPanel

- 백엔드 호출 없음
- 메시지: `프로토타입은 FDE 엔진에서 관리됩니다`
- 링크: `/engines/fde`

### ReportPanel

- status, wcag, usability를 조합한 요약
- WCAG pass rate와 usability average 계산
- Empty State: 필요한 데이터 중 하나라도 없으면 `리포트 데이터 없음`

---

## 6. 에러 처리

| 상태 | 처리 |
|------|------|
| `isLoading` | 패널 내부 로딩 상태 표시 |
| `data === undefined` | 패널별 Empty State |
| query error | 패널별 "데이터를 가져올 수 없습니다" 메시지 |
| mutation error | `+ 새 웹 분석` 버튼에서 실패 alert 또는 toast |
| mutation pending | 버튼 disabled + 진행 문구 |

React Query 기본 retry 정책은 기존 프로젝트 기본값을 따른다. 테스트에서는 retry false wrapper를 사용한다.

---

## 7. 테스트 전략

### 단위 테스트

각 패널 테스트는 대응 hook을 mock한다.

| 테스트 파일 | 검증 |
|-------------|------|
| `OverviewPanel.test.tsx` | step status 렌더링 |
| `IaPanel.test.tsx` | depth/page_count/tree children |
| `ScreensPanel.test.tsx` | table row와 status badge |
| `WcagPanel.test.tsx` | 4 KPI + level 분포 |
| `DesignSystemPanel.test.tsx` | consistency_score + checks |
| `UsabilityPanel.test.tsx` | scores map 전체 렌더 |
| `IssuesPanel.test.tsx` | severity 정렬 |
| `ResponsivePanel.test.tsx` | 3 device card |
| `ReportPanel.test.tsx` | 조합 요약 계산 |
| `WebAnalysis.test.tsx` | 10개 탭 panel mount + mutation 연결 |

### 회귀 테스트

- `WebAnalysis.tsx`에서 legacy hooks import 제거를 `rg`로 확인
- `bun run test:run` 대상 테스트 통과
- `bun run build` 통과
- Rust 임베딩이 필요한 릴리스 빌드에서는 `cargo build`로 `web/dist` 포함 확인

---

## 8. 수용 기준

- `/web-analysis`가 전용 `useWebAnalysis*` 훅만 사용한다.
- 8개 GET 엔드포인트가 모두 API client와 query hook을 가진다.
- `POST /api/web-analysis/run`이 `useStartWebAnalysis` mutation으로 연결된다.
- 기존 `useQualityDashboard`/`useSpecs`/`useGap`/`useSync` 기반 파생 데이터가 WebAnalysis에서 제거된다.
- 10개 탭이 각각 별도 패널로 렌더링된다.
- dead alert 버튼은 제거되거나 명시적 준비 중 안내로 제한된다.
- FDE 프로토타입은 `/engines/fde` 링크로 안내한다.
- `bun run build`와 관련 테스트가 통과한다.

---

## 9. 리스크

| 리스크 | 대응 |
|--------|------|
| backend가 `serde_json::Value`로 응답해 타입 안정성이 낮음 | 프론트 타입을 Rust 응답 shape에 맞춰 고정하고 테스트로 보호 |
| 컴포넌트 분석 전용 endpoint 없음 | 1차에서는 ResponsivePanel 재사용, 별도 endpoint는 후속 spec |
| 프로토타입 관리가 FDE에 있음 | WebAnalysis 안에서는 링크 안내만 제공 |
| 전체 페이지 리팩터 범위가 큼 | Types/API/Hooks → 패널별 TDD → 페이지 연결 순서로 진행 |

