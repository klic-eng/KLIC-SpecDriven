# MUSE Memory — GIDO-SpecDriven

> 마지막 업데이트: 2026-05-29
> 추출 세션: `feature/ux-v2` IA 드리프트 교정 + lint 해소

---

## Instincts (고신뢰 패턴)

### I-001 — 팬텀 목적지 감지 (confidence: 0.97)

**패턴**: 사이드바 항목이 `?stage=*` 또는 `?tab=*` 쿼리파라미터만 다른 동일 호스트 페이지를 가리킬 때, 해당 항목은 독립 목적지가 아닌 **팬텀 목적지**다.

**감지 조건**:
```
sidebar nav item to="/workflow/code-create"  → 호스트: /workflow
sidebar nav item to="/settings?panel=system" → 호스트: /settings
```

**교정 원칙**: stage/tab 딥링크는 호스트 페이지 내부 탭으로 강등. 사이드바 최상위는 독립 목적지만.

**출처**: `Sidebar.tsx` NAV_GROUPS, ADR-2026-001, G-SFR-IA-004

---

### I-002 — API URL 세그먼트 인코딩 누락 (confidence: 0.95)

**패턴**: `fetchApi(`/endpoint/${name}`)` 형태로 사용자 입력·한국어 문자열을 URL 세그먼트에 직접 삽입하면 서버 400/404 또는 테스트 불일치 발생.

**수정 원칙**: 모든 동적 URL 세그먼트는 `encodeURIComponent()` 적용.
```typescript
// ❌
fetchApi(`/fde/brief/${name}/${brief}`)
// ✅
fetchApi(`/fde/brief/${encodeURIComponent(name)}/${encodeURIComponent(brief)}`)
```

**영향 파일 패턴**: `src/api/*.ts` — 신규 엔드포인트 추가 시 반드시 적용.

**출처**: `api/fde.ts` 수정 (fde.test.ts 한국어 경로 실패 디버깅)

---

### I-003 — 훅/유틸 파일의 react-refresh 경고 (confidence: 0.92)

**패턴**: `hooks/*.tsx`, `contexts/*.tsx`, `i18n/*.tsx` 등 훅과 컴포넌트를 함께 export하는 파일에서 `react-refresh/only-export-components` 경고가 반복 발생.

**수정 원칙**: 파일 분리가 어려운 정당한 혼합 export의 경우 `// eslint-disable-next-line react-refresh/only-export-components` 사용. 단, 컴포넌트와 훅을 단순 공존시키는 새 파일 생성은 피한다.

**자동화 후보**: pre-lint hook — 신규 `hooks/*.tsx` 파일에 `// eslint-disable-next-line` 자동 제안.

**출처**: `useGidoMode.tsx`, `useTheme.tsx`, `I18nProvider.tsx` 등 14곳 일괄 수정

---

### I-004 — useEffect 내 setState 동기 호출 (confidence: 0.88)

**패턴**: 컬럼 변경 감지 후 상태 리셋, URL 파라미터 동기화 등 derived-state를 useEffect에서 동기 setState로 업데이트하는 패턴이 `react-hooks/set-state-in-effect` 오류를 발생시킴.

**판단 기준**:
- **유지 (eslint-disable)**: 외부 prop/URL이 바뀔 때 내부 상태를 동기화하는 목적 — useMemo로 대체 불가한 side-effect
- **리팩터 필요**: 단순 계산으로 대체 가능한 경우 (`useMemo` 또는 `useReducer`)

**출처**: `DataTable.tsx`, `SpecManagement.tsx`, `SpecFocusContext.tsx`

---

### I-005 — TDD 반전 패턴 (기능 제거 시) (confidence: 0.93)

**패턴**: 기능을 제거할 때, 기존 "존재 단언" 테스트를 "부재 단언"으로 반전하는 것이 정확한 TDD다. `queryBy*`를 사용해 `.toBeNull()` 또는 `.toHaveLength(0)` 단언.

```typescript
// 제거 전: 존재 단언
expect(screen.getByTestId("right-sidebar")).toBeTruthy();

// 제거 후: 부재 단언
expect(screen.queryByTestId("right-sidebar")).toBeNull();
```

**체크리스트**:
1. 제거 대상 기능의 기존 테스트를 먼저 반전 → RED 확인
2. 소스 수정 → GREEN
3. 관련 dead code(미사용 변수·import) 정리

**출처**: `Workflow.test.tsx`, `Overview.test.tsx`, `Sidebar.test.tsx` 수정 패턴

---

### I-006 — 컴포넌트 렌더 함수 내부 컴포넌트 정의 (confidence: 0.90)

**패턴**: 함수형 컴포넌트 내부에서 다른 컴포넌트를 정의하면 `react-hooks/static-components` 오류 발생. 매 렌더마다 새 컴포넌트가 생성되어 불필요한 리마운트 유발.

**수정 원칙**: 내부 컴포넌트는 모듈 최상위 레벨로 이동. 공유 타입도 함께 이동.
```typescript
// ❌ CompareTab 안에서
function CompareTab() {
  type Row = {...};
  function ComparisonTable(...) { ... }
}
// ✅ 모듈 레벨
type CompareRow = {...};
function ComparisonTable(...) { ... }
function CompareTab() { ... }
```

**출처**: `Guide.tsx:1316` — `ComparisonTable` 호이스팅

---

### I-007 — 기능 제거 후 dead code 계단식 정리 (confidence: 0.95)

**패턴**: 뷰/기능을 제거한 후 그 기능을 위한 변수·훅·import가 연쇄적으로 미사용 상태가 된다. 제거 순서:
1. 직접 참조 변수 (`pageTitle`, `focusedSidebarSections`)
2. 데이터 훅 (`useFocusedSpecData`, `useGap`)
3. import 선언

**단계를 건너뛰면** TSC/ESLint가 연쇄적으로 새 오류를 보고해 수정 횟수가 늘어남. 각 단계 후 lint 재실행으로 다음 제거 대상을 식별하는 것이 효율적.

**출처**: `Overview.tsx` T12-6 후처리 (isFocused → focusedSpecId → useFocusedSpecData → useGap 순 제거)

---

### I-008 — 훅 시그니처와 API 함수 시그니처 불일치 (confidence: 0.85)

**패턴**: `useEngineLogs(undefined, "fde", 20)` 처럼 훅을 3인자로 호출하는데 실제 훅 정의는 `(level?: string)` 1인자만 받는 경우, 추가 파라미터가 무시되어 쿼리 URL이 달라지고 테스트 mock이 매핑되지 않음.

**예방 원칙**: API 함수에 새 파라미터 추가 시 **훅도 반드시 함께** 업데이트. 훅은 API 함수의 얇은 래퍼로 시그니처를 거울처럼 유지.

**출처**: `useEngineLogs` + `fetchEngineLogs` 불일치 디버깅 (`FdeDashboard.test.tsx` 실패 원인)

---

## Rules (반복 적용 원칙)

### R-001 — 사이드바 IA 변경 시 4곳 동기화
사이드바 항목 추가/제거 시 반드시 함께 갱신:
1. `Sidebar.tsx` NAV_GROUPS
2. `Sidebar.test.tsx` V2_NAV / PHANTOM_ITEMS
3. `redirects.ts` V1_TO_V2 (정규 경로는 리다이렉트 제거)
4. `docs/route-migration.md` §2·§4

### R-002 — API 엔드포인트 추가 시 3계층 완성
1. `api/*.ts` — fetch 함수 (`encodeURIComponent` 필수)
2. `hooks/use*.ts` — TanStack Query 래퍼 훅
3. `*.test.ts` — vi.stubGlobal fetch mock 단위 테스트

### R-003 — 기능 제거 후 lint 게이트
기능 삭제 PR에서 `bun run lint`가 0 errors를 달성해야 머지 가능. warnings는 허용하되 기록.

---

## Hooks (자동화 후보)

### H-001 — API URL 인코딩 검사 (우선순위: HIGH)
```
트리거: src/api/*.ts 파일 변경 시
동작: backtick template에서 /${변수} 패턴 탐지 → encodeURIComponent 누락 경고
```

### H-002 — 훅-API 시그니처 동기화 검사 (우선순위: MEDIUM)
```
트리거: src/api/*.ts 함수 시그니처 변경 시
동작: 같은 함수를 사용하는 hooks/use*.ts 파일의 래퍼 시그니처와 비교
```

### H-003 — 사이드바 항목 팬텀 감지 (우선순위: MEDIUM)
```
트리거: Sidebar.tsx NAV_GROUPS 변경 시
동작: to 경로가 ?stage= 또는 ?tab= 포함 시 "팬텀 목적지 의심" 경고
```

---

### I-009 — 슬래시 커맨드 미동작 = commands/ 파일 누락 (confidence: 0.99)

**패턴**: `/gido:X:Y` 슬래시 커맨드가 작동하지 않을 때, 원인은 대부분 `skills/` 디렉토리에는 있지만 **`commands/` 디렉토리에 대응 파일이 없는** 경우다. 슬래시 커맨드는 `commands/` 기반으로 해석된다.

**진단 체크리스트**:
1. `GIDO/marketplace/plugins/gido/commands/<path>.md` 존재 확인
2. 없으면 형제 커맨드(`implement.md` 등)를 템플릿으로 생성
3. `bash GIDO/scripts/sync-plugin.sh` 실행 → 3위치 동기화

**출처**: `commands/project/plan.md` 누락 → `/gido:project:plan` 작동 안 함

---

### I-010 — 대시보드 중복 = 관제 vs 작업 역할 혼재 (confidence: 0.91)

**패턴**: Overview와 Workflow가 둘 다 KPI 카드 + 라인차트 + 도넛 차트를 렌더하면 "관제센터(Overview)"와 "작업 동선(Workflow)"의 역할이 희석된다. 사용자는 어느 화면에서 무엇을 해야 하는지 알 수 없다.

**분리 원칙**:
- **Overview** = 읽기 전용 관제 (KPI·추이·분포)
- **Workflow** = 단계 선택 → 작업 큐 → 액션 실행

**감지 신호**: 두 페이지에서 동일 `<LineChart>` / `<DonutChart>` 컴포넌트가 중복 렌더됨.

**출처**: `WorkflowDashboard` 제거 (G-UIR-WF-005)

---

## Stats

| 항목 | 값 |
|------|-----|
| 분석 세션 수 | 1 |
| 추출된 instinct | 10 |
| 추출된 rule | 3 |
| 자동화 후보 hook | 3 |
| 수정된 파일 수 | 27 |
| 해소된 lint 오류 | 43 (47→4 warnings) |
| 테스트 통과 | 533/533 |
| soul.md | ✅ 생성 |
| heartbeat.md | ✅ 생성 |
