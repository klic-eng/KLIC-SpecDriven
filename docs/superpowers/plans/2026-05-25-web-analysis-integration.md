# Web Analysis Backend Integration Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Design:** `docs/superpowers/specs/2026-05-25-web-analysis-backend-integration-design.md`

**Goal:** Connect the 8 un-used `/api/web-analysis/*` endpoints to the WebAnalysis page. Currently the page derives data from `useSpecs`/`useGap`/`useSync`/`useQualityDashboard` (wrong source) instead of the dedicated web-analysis backend.

**Architecture:** Replace 10 inline tab contents with 10 panel components, each self-fetching from `/api/web-analysis/{endpoint}`. Add `useStartWebAnalysis` mutation for the "+ 새 웹 분석" button. Compose 컴포넌트 분석/프로토타입/리포트 tabs from existing endpoints (no new backend needed).

**Backend Contract:** Existing Rust handlers live in `GIDO/src/commands/web/handlers/dashboard_ext.rs` and are routed from `GIDO/src/commands/web/mod.rs`. This plan does not add backend endpoints; it connects the frontend to the existing 8 GET endpoints plus `POST /api/web-analysis/run`.

**Tech Stack:** React 19 + TanStack Query v5 + Vitest + Testing Library.

**Test wrapper pattern (reuse in all panel tests):**
```tsx
function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}
```

---

## File Map

| File | Action |
|------|--------|
| `GIDO/web/src/types/web-analysis.ts` | Create — 8 response types |
| `GIDO/web/src/api/web-analysis.ts` | Create — 8 fetch functions + 1 mutation |
| `GIDO/web/src/hooks/useWebAnalysis.ts` | Create — 8 query hooks + 1 mutation hook |
| `GIDO/web/src/components/web-analysis/panels/OverviewPanel.tsx` | Create + test |
| `GIDO/web/src/components/web-analysis/panels/IaPanel.tsx` | Create + test |
| `GIDO/web/src/components/web-analysis/panels/ScreensPanel.tsx` | Create + test |
| `GIDO/web/src/components/web-analysis/panels/WcagPanel.tsx` | Create + test |
| `GIDO/web/src/components/web-analysis/panels/DesignSystemPanel.tsx` | Create + test |
| `GIDO/web/src/components/web-analysis/panels/UsabilityPanel.tsx` | Create + test |
| `GIDO/web/src/components/web-analysis/panels/IssuesPanel.tsx` | Create + test |
| `GIDO/web/src/components/web-analysis/panels/ResponsivePanel.tsx` | Create + test (컴포넌트 분석 탭 = responsive 재사용) |
| `GIDO/web/src/components/web-analysis/panels/PrototypesPanel.tsx` | Create — FDE 페이지 링크 안내만 |
| `GIDO/web/src/components/web-analysis/panels/ReportPanel.tsx` | Create — status + wcag + usability 종합 |
| `GIDO/web/src/pages/WebAnalysis.tsx` | Modify — 탭 → panel mounts, mutation 연결 |

---

## Task 1: Types + API Clients

**Files:** Create `types/web-analysis.ts`, `api/web-analysis.ts`.

- [ ] **Step 1: Define response types**

Create `GIDO/web/src/types/web-analysis.ts`:

```ts
export interface WebAnalysisStep {
  id: string;
  label: string;
  status: 'done' | 'active' | 'pending';
}
export interface WebAnalysisStatus {
  selected_spec: string;
  version: string;
  stage: string;
  steps: WebAnalysisStep[];
}
export interface WebAnalysisRunResponse {
  ok: boolean;
  analysis_id: string;
  status: 'queued' | 'running' | 'done' | 'failed';
}
export interface WebAnalysisScreen {
  id: string;
  name: string;
  type: string;
  priority: string;
  wcag_score: number;
  status: 'good' | 'warning' | 'danger';
}
export interface WebAnalysisScreensResponse { screens: WebAnalysisScreen[]; }
export interface WebAnalysisWcag {
  total: number;
  passed: number;
  partial: number;
  failed: number;
  levels: { A: number; AA: number; AAA: number };
}
export interface WebAnalysisIa {
  tree: { name: string; children: string[] };
  depth: number;
  page_count: number;
}
export interface WebAnalysisDesignSystem {
  consistency_score: number;
  checks: Array<{ name: string; score: number }>;
}
export interface WebAnalysisUsability {
  scores: Record<string, number>;
}
export interface WebAnalysisResponsive {
  desktop: { width: number; status: 'pass' | 'warning' | 'fail' };
  tablet: { width: number; status: 'pass' | 'warning' | 'fail' };
  mobile: { width: number; status: 'pass' | 'warning' | 'fail' };
}
export interface WebAnalysisIssue {
  id: string;
  severity: 'critical' | 'warning' | 'info';
  title: string;
  count: number;
}
export interface WebAnalysisIssuesResponse { issues: WebAnalysisIssue[]; }
```

- [ ] **Step 2: Create API clients**

Create `GIDO/web/src/api/web-analysis.ts`:

```ts
import { fetchApi } from './client';
import type {
  WebAnalysisStatus, WebAnalysisRunResponse, WebAnalysisScreensResponse,
  WebAnalysisWcag, WebAnalysisIa, WebAnalysisDesignSystem,
  WebAnalysisUsability, WebAnalysisResponsive, WebAnalysisIssuesResponse,
} from '../types/web-analysis';

export const fetchWebAnalysisStatus       = () => fetchApi<WebAnalysisStatus>('/web-analysis/status');
export const fetchWebAnalysisScreens      = () => fetchApi<WebAnalysisScreensResponse>('/web-analysis/screens');
export const fetchWebAnalysisWcag         = () => fetchApi<WebAnalysisWcag>('/web-analysis/wcag');
export const fetchWebAnalysisIa           = () => fetchApi<WebAnalysisIa>('/web-analysis/ia');
export const fetchWebAnalysisDesignSystem = () => fetchApi<WebAnalysisDesignSystem>('/web-analysis/design-system');
export const fetchWebAnalysisUsability    = () => fetchApi<WebAnalysisUsability>('/web-analysis/usability');
export const fetchWebAnalysisResponsive   = () => fetchApi<WebAnalysisResponsive>('/web-analysis/responsive');
export const fetchWebAnalysisIssues       = () => fetchApi<WebAnalysisIssuesResponse>('/web-analysis/issues');

export const startWebAnalysis = (specId: string) =>
  fetchApi<WebAnalysisRunResponse>('/web-analysis/run', {
    method: 'POST',
    body: JSON.stringify({ spec_id: specId }),
  });
```

- [ ] **Step 3: Verify build**

```bash
cd GIDO/web && bun run build 2>&1 | tail -3
```
Expected: build succeeds.

- [ ] **Step 4: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/types/web-analysis.ts GIDO/web/src/api/web-analysis.ts
git commit -m "feat: add web-analysis types and API clients (8 endpoints + start mutation)

Confidence: high
Scope-risk: low"
```

---

## Task 2: Hooks

**Files:** Create `hooks/useWebAnalysis.ts`.

- [ ] **Step 1: Implement 8 query hooks + 1 mutation**

Create `GIDO/web/src/hooks/useWebAnalysis.ts`:

```ts
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  fetchWebAnalysisStatus, fetchWebAnalysisScreens, fetchWebAnalysisWcag,
  fetchWebAnalysisIa, fetchWebAnalysisDesignSystem, fetchWebAnalysisUsability,
  fetchWebAnalysisResponsive, fetchWebAnalysisIssues, startWebAnalysis,
} from '../api/web-analysis';

const KEY = (suffix: string) => ['web-analysis', suffix];

export const useWebAnalysisStatus       = () => useQuery({ queryKey: KEY('status'),        queryFn: fetchWebAnalysisStatus });
export const useWebAnalysisScreens      = () => useQuery({ queryKey: KEY('screens'),       queryFn: fetchWebAnalysisScreens });
export const useWebAnalysisWcag         = () => useQuery({ queryKey: KEY('wcag'),          queryFn: fetchWebAnalysisWcag });
export const useWebAnalysisIa           = () => useQuery({ queryKey: KEY('ia'),            queryFn: fetchWebAnalysisIa });
export const useWebAnalysisDesignSystem = () => useQuery({ queryKey: KEY('design-system'), queryFn: fetchWebAnalysisDesignSystem });
export const useWebAnalysisUsability    = () => useQuery({ queryKey: KEY('usability'),     queryFn: fetchWebAnalysisUsability });
export const useWebAnalysisResponsive   = () => useQuery({ queryKey: KEY('responsive'),    queryFn: fetchWebAnalysisResponsive });
export const useWebAnalysisIssues       = () => useQuery({ queryKey: KEY('issues'),        queryFn: fetchWebAnalysisIssues });

export function useStartWebAnalysis() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (specId: string) => startWebAnalysis(specId),
    onSettled: () => qc.invalidateQueries({ queryKey: ['web-analysis'] }),
  });
}
```

- [ ] **Step 2: Commit**

```bash
git add GIDO/web/src/hooks/useWebAnalysis.ts
git commit -m "feat: add useWebAnalysis hooks (8 queries + start mutation)

Confidence: high
Scope-risk: low"
```

---

## Task 3-10: 8 Panel Components (TDD per panel)

**Common pattern for each panel:**

1. Write failing test mocking the corresponding hook
2. Run test (expect FAIL)
3. Implement panel using KpiCard/standard layouts + Empty State on undefined data
4. Run test (expect PASS)
5. Commit

**Files (one panel per directory):** `GIDO/web/src/components/web-analysis/panels/{Name}Panel.tsx` + `.test.tsx`

### Task 3: OverviewPanel (status)

- [ ] **Test (sketch):**
```tsx
vi.mock('@/hooks/useWebAnalysis', () => ({
  useWebAnalysisStatus: vi.fn(() => ({ data: {
    selected_spec: 'auth', version: 'v1', stage: 'screens',
    steps: [{ id: 's1', label: '스펙 선택', status: 'done' }, { id: 's2', label: '매핑', status: 'active' }],
  }, isLoading: false })),
}));
// expects: renders 2 step pills with 'done'/'active' styling
```

- [ ] **Implementation (sketch):**
```tsx
export function OverviewPanel() {
  const { data } = useWebAnalysisStatus();
  if (!data) return <EmptyState>분석 상태 데이터 없음</EmptyState>;
  return (
    <section className="mt-4 space-y-3">
      <p className="text-xs">선택된 스펙: <strong>{data.selected_spec}</strong> · 버전 <strong>{data.version}</strong></p>
      <ol className="grid grid-cols-3 md:grid-cols-6 gap-2">
        {data.steps.map((s, i) => (
          <li key={s.id} data-status={s.status} className="flex items-center gap-2">
            <span /* numbered pill colored by status */>{i + 1}</span>
            <span className="text-xs">{s.label}</span>
          </li>
        ))}
      </ol>
    </section>
  );
}
```

- [ ] **Commit:** `feat: add OverviewPanel`

### Task 4: IaPanel (ia)

- [ ] **Test:** renders tree root name, depth, page_count KPIs
- [ ] **Implement:** 3 KPI cards (depth/page_count/child count) + tree children list
- [ ] **Commit:** `feat: add IaPanel`

### Task 5: ScreensPanel (screens)

- [ ] **Test:** renders screens table with status badges
- [ ] **Implement:** DataTable with columns (id/name/type/priority/wcag_score/status)
- [ ] **Commit:** `feat: add ScreensPanel`

### Task 6: WcagPanel (wcag)

- [ ] **Test:** 4 KPI cards (total/passed/partial/failed) + level bar (A/AA/AAA)
- [ ] **Implement:** KpiCards + horizontal bar chart for level distribution
- [ ] **Commit:** `feat: add WcagPanel`

### Task 7: DesignSystemPanel (design-system)

- [ ] **Test:** consistency_score KPI + checks list with score bars
- [ ] **Implement:** Big score (CircularProgress) + list of 5 checks with progress bars
- [ ] **Commit:** `feat: add DesignSystemPanel`

### Task 8: UsabilityPanel (usability)

- [ ] **Test:** renders 8 score entries from `scores` map
- [ ] **Implement:** Object.entries(scores).map(...) → 8 KPI/bar items in grid
- [ ] **Commit:** `feat: add UsabilityPanel`

### Task 9: IssuesPanel (issues) — also serves 접근성 이슈 tab

- [ ] **Test:** renders issues sorted by severity (critical > warning > info)
- [ ] **Implement:** Table with severity badges + count column
- [ ] **Commit:** `feat: add IssuesPanel`

### Task 10: ResponsivePanel (responsive) — also serves 컴포넌트 분석 tab

- [ ] **Test:** 3 device cards (desktop/tablet/mobile) with width + status
- [ ] **Implement:** Grid of 3 cards with breakpoint icon + status badge
- [ ] **Commit:** `feat: add ResponsivePanel`

### Task 11: PrototypesPanel (no backend)

- [ ] **Implementation only (no API call):** Static panel with link to `/engines/fde` and message "프로토타입은 FDE 엔진에서 관리됩니다 → [FDE 열기]"
- [ ] **Commit:** `feat: add PrototypesPanel with FDE link`

### Task 12: ReportPanel (compose existing)

- [ ] **Test:** Uses useWebAnalysisStatus + useWebAnalysisWcag + useWebAnalysisUsability to compose summary
- [ ] **Implementation:** Aggregates overall_score = avg(wcag pass rate, design consistency, usability avg). Shows compact summary.
- [ ] **Commit:** `feat: add ReportPanel composing status/wcag/usability`

---

## Task 13: Refactor WebAnalysis.tsx

**Files:** Modify `pages/WebAnalysis.tsx`.

- [ ] **Step 1: Replace inline content with panel mounts**

Replace the body of `WebAnalysis.tsx` so that:
- Header keeps 4 action buttons (already wired in 1차 고도화)
- `useWebAnalysisStatus()` provides selected_spec for the context bar
- Tabs use `activeTab` state to mount one of 10 panels:

```tsx
const PANEL_MAP = [
  OverviewPanel, IaPanel, ScreensPanel, WcagPanel, DesignSystemPanel,
  UsabilityPanel, IssuesPanel, ResponsivePanel, PrototypesPanel, ReportPanel,
];

// in JSX:
{(() => { const P = PANEL_MAP[activeTab]; return <P />; })()}
```

Remove the legacy `useQualityDashboard`/`useSpecs`/`useGap`/`useSync` imports — Web Analysis page no longer derives from those.

- [ ] **Step 2: Wire "+ 새 웹 분석" button to mutation**

Replace the placeholder alert with `useStartWebAnalysis`:

```tsx
const startMutation = useStartWebAnalysis();
// ...
onClick={async () => {
  const specId = status?.selected_spec ?? prompt('분석할 spec ID:');
  if (!specId) return;
  try {
    const result = await startMutation.mutateAsync(specId);
    alert(`웹 분석이 시작되었습니다 (analysis_id: ${result.analysis_id}, status: ${result.status})`);
  } catch (e) {
    alert(`실패: ${e instanceof Error ? e.message : 'unknown'}`);
  }
}}
disabled={startMutation.isPending}
```

- [ ] **Step 3: Run all tests + build**

```bash
cd GIDO/web && bun run test:run 2>&1 | tail -5
cd GIDO/web && bun run build 2>&1 | tail -3
```
Expected: 471+ tests pass, build succeeds.

- [ ] **Step 4: Commit**

```bash
git add GIDO/web/src/pages/WebAnalysis.tsx \
        GIDO/web/src/components/web-analysis/
git commit -m "refactor: WebAnalysis uses dedicated /api/web-analysis/* via 10 panels

- 8 panels self-fetch from respective endpoints
- PrototypesPanel links to FDE; ReportPanel composes status+wcag+usability
- Removes legacy useSpecs/useGap/useSync/useQualityDashboard derivation
- 새 웹 분석 button calls POST /web-analysis/run

Confidence: high
Scope-risk: medium — page entirely rewired"
```

---

## Task 14: E2E Verification

- [ ] **Step 1:** `cd GIDO/web && bun run dev`, open `http://localhost:5173/web-analysis`
- [ ] **Step 2:** Click each of 10 tabs — verify panel mounts with API data (no FALLBACK fallback to specs/quality)
- [ ] **Step 3:** Click "+ 새 웹 분석" — verify POST `/api/web-analysis/run` fires (Network tab) and alert shows `analysis_id`
- [ ] **Step 4:** `bun run build` — final verification

---

## Self-Review

**Spec coverage:**
- 8 endpoints → 8 hooks + 8 panels ✓
- 10 tabs → 10 panels (2 shared: PrototypesPanel = FDE link, ReportPanel = compose) ✓
- POST /run mutation → "+ 새 웹 분석" button ✓
- Legacy data sources removed ✓

**Risks:**
- `컴포넌트 분석` 탭은 ResponsivePanel 재사용 — 의미 매칭 약함. 별도 backend endpoint 신설은 범위 외, 향후 작업.
- `프로토타입` 탭은 FDE 페이지 링크만 — 사용자가 FDE 와 Web Analysis 의 프로토타입 관계 이해 필요.

**Type consistency:** All response types match backend `Json<Value>` shape (validated against `dashboard_ext.rs:96-194`).

**Placeholder scan:** No TBD/TODO.
