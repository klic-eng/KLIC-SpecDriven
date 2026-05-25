# Quality & Compliance Panels Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Refactor `QualityCompliance.tsx` (346 LOC, 3 FALLBACK dummies, stub Compliance tab, hardcoded ReactFlow nodes) into a slot-based architecture with 6 focused panel components, connect the un-used `useCompliance`/`useImpact` hooks, add 3 sidebar menu items, and delete the orphan `Quality.tsx` (544 LOC).

**Architecture:** `QualityCompliance.tsx` becomes a thin tab container (≤100 LOC). Each tab is a separate panel under `components/quality/panels/`. Panels self-fetch data — no props drilling. FALLBACK dummies replaced with explicit Empty States. Sidebar gets 3 new query-param menu items.

**Tech Stack:** React 19 + TanStack Query v5 + react-router-dom v6 + Vitest + Testing Library + Tailwind 4 + lucide-react + reactflow.

---

## File Map

| File | Action |
|------|--------|
| `GIDO/web/src/components/quality/panels/QualityOverviewPanel.tsx` | Create |
| `GIDO/web/src/components/quality/panels/QualityOverviewPanel.test.tsx` | Create |
| `GIDO/web/src/components/quality/panels/CompliancePanel.tsx` | Create |
| `GIDO/web/src/components/quality/panels/CompliancePanel.test.tsx` | Create |
| `GIDO/web/src/components/quality/panels/SecurityPanel.tsx` | Create |
| `GIDO/web/src/components/quality/panels/SecurityPanel.test.tsx` | Create |
| `GIDO/web/src/components/quality/panels/GapAnalysisPanel.tsx` | Create |
| `GIDO/web/src/components/quality/panels/GapAnalysisPanel.test.tsx` | Create |
| `GIDO/web/src/components/quality/panels/ImpactPanel.tsx` | Create |
| `GIDO/web/src/components/quality/panels/ImpactPanel.test.tsx` | Create |
| `GIDO/web/src/components/quality/panels/SyncStatusPanel.tsx` | Create |
| `GIDO/web/src/components/quality/panels/SyncStatusPanel.test.tsx` | Create |
| `GIDO/web/src/pages/QualityCompliance.tsx` | Modify — strip to tab container, remove FALLBACKs, mount panels |
| `GIDO/web/src/components/layout/Sidebar.tsx` | Modify — add Gap/Impact/Sync nav items |
| `GIDO/web/src/components/layout/Sidebar.test.tsx` | Modify — assert new nav items |
| `GIDO/web/src/pages/Quality.tsx` | Delete — orphan (544 LOC) |

---

## Test Setup Pattern (referenced by all panel tests)

All panel tests use this wrapper pattern. **Repeat in each test file** (engineers may read tasks out of order):

```tsx
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}
```

Test runner: `cd GIDO/web && bun run test:run <path>`

---

## Task 1: SyncStatusPanel (단순 이전 — 가장 안전한 첫 단계)

**Files:**
- Create: `GIDO/web/src/components/quality/panels/SyncStatusPanel.tsx`
- Create: `GIDO/web/src/components/quality/panels/SyncStatusPanel.test.tsx`

- [ ] **Step 1: Create directory**

```bash
mkdir -p GIDO/web/src/components/quality/panels
```

- [ ] **Step 2: Write the failing test**

Create `GIDO/web/src/components/quality/panels/SyncStatusPanel.test.tsx`:

```tsx
import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { SyncStatusPanel } from './SyncStatusPanel';

vi.mock('@/hooks/useSync', () => ({
  useSync: vi.fn(() => ({
    data: {
      implemented: [{ id: 'r1' }, { id: 'r2' }],
      missing: [{ id: 'r3' }],
      orphans: [],
      status: { rate: 67 },
    },
    isLoading: false,
  })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('SyncStatusPanel', () => {
  it('renders 4 KPI cards: 동기화율/구현됨/미구현/orphan', () => {
    render(React.createElement(SyncStatusPanel), { wrapper });
    expect(screen.getByText('동기화율')).toBeInTheDocument();
    expect(screen.getByText('구현됨')).toBeInTheDocument();
    expect(screen.getByText('미구현')).toBeInTheDocument();
    expect(screen.getByText('Orphan')).toBeInTheDocument();
  });

  it('renders SyncStatusTree when data is present', () => {
    render(React.createElement(SyncStatusPanel), { wrapper });
    expect(screen.getByText(/동기화 \(67%\)/)).toBeInTheDocument();
  });

  it('renders empty state when syncResponse is undefined', async () => {
    const { useSync } = await import('@/hooks/useSync');
    vi.mocked(useSync).mockReturnValueOnce({ data: undefined, isLoading: false } as never);
    render(React.createElement(SyncStatusPanel), { wrapper });
    expect(screen.getByText(/동기화 상태 데이터 없음/)).toBeInTheDocument();
  });
});
```

- [ ] **Step 3: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/SyncStatusPanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — module not found.

- [ ] **Step 4: Implement SyncStatusPanel**

Create `GIDO/web/src/components/quality/panels/SyncStatusPanel.tsx`:

```tsx
import { useMemo } from 'react';
import { useSync } from '@/hooks/useSync';
import { KpiCard } from '@/components/dashboard/KpiCard';
import { SyncStatusTree, type SyncNode } from '@/components/charts/SyncStatusTree';

export function SyncStatusPanel() {
  const { data: syncResponse, isLoading } = useSync();

  const syncItems: SyncNode[] = useMemo(() => {
    if (!syncResponse) return [];
    const children: SyncNode[] = [];
    if (syncResponse.implemented.length > 0) {
      children.push({
        id: 'sync-implemented',
        label: `구현됨 (${syncResponse.implemented.length})`,
        status: 'synced' as const,
      });
    }
    if (syncResponse.missing.length > 0) {
      children.push({
        id: 'sync-missing',
        label: `미구현 (${syncResponse.missing.length})`,
        status: 'error' as const,
      });
    }
    if (syncResponse.orphans.length > 0) {
      children.push({
        id: 'sync-orphans',
        label: `고아 코드 (${syncResponse.orphans.length})`,
        status: 'pending' as const,
      });
    }
    if (children.length === 0) return [];
    const rate = syncResponse.status.rate;
    return [{
      id: 'sync-root',
      label: `동기화 (${Math.round(rate)}%)`,
      status: rate >= 90 ? 'synced' as const : rate >= 70 ? 'pending' as const : 'error' as const,
      children,
    }];
  }, [syncResponse]);

  if (isLoading) {
    return <div className="p-6 text-sm mt-4" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  if (!syncResponse) {
    return (
      <section className="rounded-lg border p-8 text-center mt-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--text-muted)' }}>동기화 상태 데이터 없음</p>
      </section>
    );
  }

  return (
    <section className="space-y-4 mt-4">
      <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
        <KpiCard label="동기화율" value={`${Math.round(syncResponse.status.rate)}%`} delta="" icon="RefreshCw" />
        <KpiCard label="구현됨" value={String(syncResponse.implemented.length)} delta="" icon="CheckCircle" />
        <KpiCard label="미구현" value={String(syncResponse.missing.length)} delta="" icon="AlertTriangle" />
        <KpiCard label="Orphan" value={String(syncResponse.orphans.length)} delta="" icon="GitCommit" />
      </div>
      <SyncStatusTree items={syncItems} title="동기화 상태" />
    </section>
  );
}
```

- [ ] **Step 5: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/SyncStatusPanel.test.tsx 2>&1 | tail -10
```
Expected: 3 tests pass.

- [ ] **Step 6: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/components/quality/panels/SyncStatusPanel.tsx \
        GIDO/web/src/components/quality/panels/SyncStatusPanel.test.tsx
git commit -m "feat: add SyncStatusPanel with KPIs and empty state

Confidence: high
Scope-risk: low"
```

---

## Task 2: GapAnalysisPanel

**Files:**
- Create: `GIDO/web/src/components/quality/panels/GapAnalysisPanel.tsx`
- Create: `GIDO/web/src/components/quality/panels/GapAnalysisPanel.test.tsx`

**Reference types** — `GapAnalysisResponse` from `@/types/gap`:
```ts
interface GapAnalysisResponse {
  overall_rate: number;
  status: { complete: number; partial: number; needs_work: number };
  specs: Array<{
    id: string; title: string;
    match_rate: number; implemented: number; total: number;
    missing_requirements: string[];
  }>;
}
```

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/quality/panels/GapAnalysisPanel.test.tsx`:

```tsx
import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { GapAnalysisPanel } from './GapAnalysisPanel';

const mockGap = {
  overall_rate: 75,
  status: { complete: 1, partial: 2, needs_work: 1 },
  specs: [
    { id: 'auth', title: 'Auth', match_rate: 80, implemented: 4, total: 5,
      missing_requirements: ['REQ-001', 'REQ-002'] },
    { id: 'pay', title: 'Pay', match_rate: 50, implemented: 1, total: 2,
      missing_requirements: ['REQ-003'] },
  ],
};

vi.mock('@/hooks/useGap', () => ({
  useGap: vi.fn(() => ({ data: mockGap, isLoading: false })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('GapAnalysisPanel', () => {
  it('renders 3 KPI cards', () => {
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText('전체 갭')).toBeInTheDocument();
    expect(screen.getByText('커버리지율')).toBeInTheDocument();
    expect(screen.getByText('미구현 수')).toBeInTheDocument();
  });

  it('renders missing requirements table with all rows', () => {
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText('REQ-001')).toBeInTheDocument();
    expect(screen.getByText('REQ-002')).toBeInTheDocument();
    expect(screen.getByText('REQ-003')).toBeInTheDocument();
  });

  it('renders all-pass state when overall_rate is 100', async () => {
    const { useGap } = await import('@/hooks/useGap');
    vi.mocked(useGap).mockReturnValueOnce(
      { data: { ...mockGap, overall_rate: 100, specs: [] }, isLoading: false } as never
    );
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText(/모든 요구사항이 커버되었습니다/)).toBeInTheDocument();
  });

  it('renders error state when data is undefined', async () => {
    const { useGap } = await import('@/hooks/useGap');
    vi.mocked(useGap).mockReturnValueOnce({ data: undefined, isLoading: false } as never);
    render(React.createElement(GapAnalysisPanel), { wrapper });
    expect(screen.getByText(/갭 분석 데이터를 가져올 수 없습니다/)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/GapAnalysisPanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — module not found.

- [ ] **Step 3: Implement GapAnalysisPanel**

Create `GIDO/web/src/components/quality/panels/GapAnalysisPanel.tsx`:

```tsx
import { useMemo } from 'react';
import { useGap } from '@/hooks/useGap';
import { KpiCard } from '@/components/dashboard/KpiCard';
import { HeatmapGrid } from '@/components/charts/HeatmapGrid';

interface MissingRow extends Record<string, unknown> {
  spec: string;
  req: string;
}

export function GapAnalysisPanel() {
  const { data: gapResponse, isLoading } = useGap();

  const heatmapData = useMemo(() => {
    if (!gapResponse?.specs?.length) return [];
    const cols = ['Match Rate', 'Implemented', 'Missing'];
    const cells: { row: string; col: string; value: number }[] = [];
    for (const spec of gapResponse.specs) {
      cells.push({ row: spec.id, col: cols[0], value: spec.match_rate / 100 });
      cells.push({ row: spec.id, col: cols[1], value: spec.total > 0 ? spec.implemented / spec.total : 0 });
      cells.push({ row: spec.id, col: cols[2], value: spec.total > 0 ? (spec.total - spec.implemented) / spec.total : 0 });
    }
    return cells;
  }, [gapResponse]);

  const missingRows: MissingRow[] = useMemo(() => {
    if (!gapResponse?.specs) return [];
    return gapResponse.specs.flatMap((s) =>
      s.missing_requirements.map((r) => ({ spec: s.id, req: r }))
    );
  }, [gapResponse]);

  if (isLoading) {
    return <div className="p-6 text-sm mt-4" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  if (!gapResponse) {
    return (
      <section className="rounded-lg border p-8 text-center mt-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--text-muted)' }}>갭 분석 데이터를 가져올 수 없습니다</p>
      </section>
    );
  }

  if (gapResponse.overall_rate >= 100) {
    return (
      <section className="rounded-lg border p-8 text-center mt-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--status-success)' }}>모든 요구사항이 커버되었습니다 ✓</p>
      </section>
    );
  }

  const totalGap = gapResponse.specs.reduce((sum, s) => sum + (s.total - s.implemented), 0);
  const totalMissing = missingRows.length;

  return (
    <section className="space-y-4 mt-4">
      <div className="grid grid-cols-2 md:grid-cols-3 gap-3">
        <KpiCard label="전체 갭" value={String(totalGap)} delta="" icon="AlertTriangle" />
        <KpiCard label="커버리지율" value={`${Math.round(gapResponse.overall_rate)}%`} delta="" icon="BarChart3" />
        <KpiCard label="미구현 수" value={String(totalMissing)} delta="" icon="FileX" />
      </div>

      {heatmapData.length > 0 && <HeatmapGrid data={heatmapData} title="갭 분석 히트맵" />}

      <div className="rounded-lg border overflow-hidden"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b text-left"
              style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-elevated)' }}>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>스펙</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>미커버 요구사항</th>
            </tr>
          </thead>
          <tbody>
            {missingRows.map((row, idx) => (
              <tr key={`${row.spec}-${row.req}-${idx}`} className="border-b" style={{ borderColor: 'var(--border-default)' }}>
                <td className="px-4 py-2 font-mono text-xs" style={{ color: 'var(--text-primary)' }}>{row.spec}</td>
                <td className="px-4 py-2 font-mono text-xs" style={{ color: 'var(--text-muted)' }}>{row.req}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/GapAnalysisPanel.test.tsx 2>&1 | tail -10
```
Expected: 4 tests pass.

- [ ] **Step 5: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/components/quality/panels/GapAnalysisPanel.tsx \
        GIDO/web/src/components/quality/panels/GapAnalysisPanel.test.tsx
git commit -m "feat: add GapAnalysisPanel with heatmap and missing requirements table

Confidence: high
Scope-risk: low"
```

---

## Task 3: QualityOverviewPanel (page-level KPI + 도넛 3 + 스펙 테이블 흡수)

**Files:**
- Create: `GIDO/web/src/components/quality/panels/QualityOverviewPanel.tsx`
- Create: `GIDO/web/src/components/quality/panels/QualityOverviewPanel.test.tsx`

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/quality/panels/QualityOverviewPanel.test.tsx`:

```tsx
import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { QualityOverviewPanel } from './QualityOverviewPanel';

vi.mock('@/hooks/useQualityDashboard', () => ({
  useQualityDashboard: vi.fn(() => ({
    data: {
      total_requirements: 50, covered_requirements: 40,
      pass_rate: 85, compliance_rate: 90,
      quality_score: 82, defect_rate: 3,
    },
  })),
}));
vi.mock('@/hooks/useQualityByCategory', () => ({
  useQualityByCategory: vi.fn(() => ({
    data: { categories: [{ name: 'Auth', spec_count: 5, violation_count: 1 }] },
  })),
}));
vi.mock('@/hooks/useSpecMetrics', () => ({
  useSpecMetrics: vi.fn(() => ({
    data: {
      approved: 10, in_review: 3, draft: 2, closed: 5,
      tier_distribution: { mvp: 5, core: 4, product: 2, rfp: 1 },
    },
  })),
}));
vi.mock('@/hooks/useSpecs', () => ({
  useSpecs: vi.fn(() => ({
    data: { specs: [
      { id: 'auth', title: 'Auth', tier: 'mvp', status: 'approved', priority: 'high',
        tags: ['security'], quality_score: 92, requirement_count: 5,
        created_at: '', updated_at: '2h ago' },
    ], total: 1 }, isLoading: false,
  })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('QualityOverviewPanel', () => {
  it('renders 6 KPI cards', () => {
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText('전체 요구사항')).toBeInTheDocument();
    expect(screen.getByText('커버됨')).toBeInTheDocument();
    expect(screen.getByText('테스트 통과율')).toBeInTheDocument();
    expect(screen.getByText('컴플라이언스')).toBeInTheDocument();
    expect(screen.getByText('품질 게이트')).toBeInTheDocument();
    expect(screen.getByText('드리프트 점수')).toBeInTheDocument();
  });

  it('shows 통과 when quality_score >= 80', () => {
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText('통과')).toBeInTheDocument();
  });

  it('renders spec table row from API data', () => {
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText('auth')).toBeInTheDocument();
    expect(screen.getByText('Auth')).toBeInTheDocument();
  });

  it('renders empty state when specs are empty', async () => {
    const { useSpecs } = await import('@/hooks/useSpecs');
    vi.mocked(useSpecs).mockReturnValueOnce({ data: { specs: [], total: 0 }, isLoading: false } as never);
    render(React.createElement(QualityOverviewPanel), { wrapper });
    expect(screen.getByText(/표시할 스펙이 없습니다/)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/QualityOverviewPanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — module not found.

- [ ] **Step 3: Implement QualityOverviewPanel**

Create `GIDO/web/src/components/quality/panels/QualityOverviewPanel.tsx`:

```tsx
import { useMemo } from 'react';
import { Link } from 'react-router-dom';
import { useQualityDashboard } from '@/hooks/useQualityDashboard';
import { useQualityByCategory } from '@/hooks/useQualityByCategory';
import { useSpecMetrics } from '@/hooks/useSpecMetrics';
import { useSpecs } from '@/hooks/useSpecs';
import { KpiCard } from '@/components/dashboard/KpiCard';
import { DonutChart } from '@/components/charts/DonutChart';
import { DataTable, type Column } from '@/components/data-table/DataTable';

interface SpecRow extends Record<string, unknown> {
  id: string;
  name: string;
  category: string;
  status: string;
  coverage: number;
  updated: string;
}

const SPEC_COLUMNS: Column<SpecRow>[] = [
  { key: 'id', label: 'ID', sortable: true },
  { key: 'name', label: '이름', sortable: true },
  { key: 'category', label: '카테고리', sortable: true },
  { key: 'status', label: '상태' },
  { key: 'coverage', label: '커버리지', sortable: true },
  { key: 'updated', label: '수정일', sortable: true },
];

export function QualityOverviewPanel() {
  const { data: qd } = useQualityDashboard();
  const { data: catData } = useQualityByCategory();
  const { data: metrics } = useSpecMetrics();
  const { data: specsResponse, isLoading } = useSpecs();

  const specTableData: SpecRow[] = useMemo(() => {
    if (!specsResponse?.specs?.length) return [];
    return specsResponse.specs.map((s) => ({
      id: s.id,
      name: s.title,
      category: s.tags.length > 0 ? s.tags[0] : s.tier,
      status: s.status === 'approved' ? 'active'
        : s.status === 'review' ? 'review'
        : s.status === 'implemented' ? 'closed' : 'draft',
      coverage: Math.round(s.quality_score),
      updated: s.updated_at,
    }));
  }, [specsResponse]);

  const quickStats = [
    { label: '전체 요구사항', value: String(qd.total_requirements), icon: 'FileText' },
    { label: '커버됨', value: String(qd.covered_requirements), icon: 'CheckCircle' },
    { label: '테스트 통과율', value: `${qd.pass_rate}%`, icon: 'FlaskConical' },
    { label: '컴플라이언스', value: `${qd.compliance_rate}%`, icon: 'Shield' },
    { label: '품질 게이트', value: qd.quality_score >= 80 ? '통과' : '실패', icon: 'ShieldCheck' },
    { label: '드리프트 점수', value: String(qd.defect_rate), icon: 'TrendingUp' },
  ];

  const statusData = [
    { name: '활성', value: metrics.approved, color: 'var(--status-success)' },
    { name: '검토', value: metrics.in_review, color: 'var(--status-warning)' },
    { name: '초안', value: metrics.draft, color: 'var(--status-info)' },
    { name: '종료', value: metrics.closed, color: 'var(--text-muted)' },
  ];

  const priorityData = [
    { name: 'MVP', value: metrics.tier_distribution.mvp, color: 'var(--gido-green)' },
    { name: 'Core', value: metrics.tier_distribution.core, color: 'var(--gido-blue)' },
    { name: 'Product', value: metrics.tier_distribution.product, color: 'var(--gido-yellow)' },
    { name: 'RFP', value: metrics.tier_distribution.rfp, color: 'var(--gido-red)' },
  ];

  const categoryDonut = catData.categories.map((c) => ({
    name: c.name,
    value: c.spec_count,
    color: 'var(--brand-primary)',
  }));

  if (isLoading) {
    return <div className="p-6 text-sm mt-4" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  return (
    <section className="space-y-4 mt-4">
      <div className="grid grid-cols-2 md:grid-cols-6 gap-3">
        {quickStats.map((s) => (
          <KpiCard key={s.label} label={s.label} value={s.value} icon={s.icon} />
        ))}
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <DonutChart data={statusData} title="상태별" />
        <DonutChart data={priorityData} title="우선순위별" />
        <DonutChart data={categoryDonut} title="카테고리별" />
      </div>

      {specTableData.length > 0 ? (
        <DataTable columns={SPEC_COLUMNS} data={specTableData} searchable pageSize={5} />
      ) : (
        <section className="rounded-lg border p-8 text-center"
          style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
          <p className="text-sm" style={{ color: 'var(--text-muted)' }}>표시할 스펙이 없습니다</p>
          <Link to="/specs" className="text-xs underline mt-2 inline-block"
            style={{ color: 'var(--brand-primary)' }}>스펙 목록 →</Link>
        </section>
      )}
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/QualityOverviewPanel.test.tsx 2>&1 | tail -10
```
Expected: 4 tests pass.

- [ ] **Step 5: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/components/quality/panels/QualityOverviewPanel.tsx \
        GIDO/web/src/components/quality/panels/QualityOverviewPanel.test.tsx
git commit -m "feat: add QualityOverviewPanel absorbing page-level KPIs and spec table

Confidence: high
Scope-risk: low"
```

---

## Task 4: SecurityPanel (PII findings top 5 + 링크)

**Files:**
- Create: `GIDO/web/src/components/quality/panels/SecurityPanel.tsx`
- Create: `GIDO/web/src/components/quality/panels/SecurityPanel.test.tsx`

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/quality/panels/SecurityPanel.test.tsx`:

```tsx
import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { SecurityPanel } from './SecurityPanel';

vi.mock('@/hooks/useQualityDashboard', () => ({
  useQualityDashboard: vi.fn(() => ({
    data: { defect_rate: 3, quality_score: 82, total_requirements: 0, covered_requirements: 0, pass_rate: 0, compliance_rate: 0 },
  })),
}));
vi.mock('@/hooks/useQualityByCategory', () => ({
  useQualityByCategory: vi.fn(() => ({
    data: { categories: [{ name: 'Auth', spec_count: 5, violation_count: 2 }, { name: 'API', spec_count: 3, violation_count: 1 }] },
  })),
}));
vi.mock('@/hooks/useCompliance', () => ({
  useCompliance: vi.fn(() => ({
    data: {
      overall_score: 85,
      checks: [],
      pii_findings: Array.from({ length: 7 }, (_, i) => ({
        file: `file${i}.ts`, line: i + 1, type: 'email', severity: 'medium' as const,
      })),
      deepfake_risk: { level: 'low' as const, score: 0, factors: [] },
    },
  })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('SecurityPanel', () => {
  it('renders 3 KPI cards', () => {
    render(React.createElement(SecurityPanel), { wrapper });
    expect(screen.getByText('결함률')).toBeInTheDocument();
    expect(screen.getByText('위반 항목')).toBeInTheDocument();
    expect(screen.getByText('품질 점수')).toBeInTheDocument();
  });

  it('aggregates violation count from categories', () => {
    render(React.createElement(SecurityPanel), { wrapper });
    // 2 + 1 = 3
    expect(screen.getByText('3')).toBeInTheDocument();
  });

  it('shows top 5 PII findings only', () => {
    render(React.createElement(SecurityPanel), { wrapper });
    expect(screen.getByText('file0.ts')).toBeInTheDocument();
    expect(screen.getByText('file4.ts')).toBeInTheDocument();
    expect(screen.queryByText('file5.ts')).not.toBeInTheDocument();
    expect(screen.queryByText('file6.ts')).not.toBeInTheDocument();
  });

  it('renders 전체 보기 link to /quality?tab=compliance', () => {
    render(React.createElement(SecurityPanel), { wrapper });
    const link = screen.getByRole('link', { name: /전체 보기/ });
    expect(link).toHaveAttribute('href', '/quality?tab=compliance');
  });

  it('renders empty state when no findings', async () => {
    const { useCompliance } = await import('@/hooks/useCompliance');
    vi.mocked(useCompliance).mockReturnValueOnce({
      data: {
        overall_score: 100, checks: [], pii_findings: [],
        deepfake_risk: { level: 'low' as const, score: 0, factors: [] },
      },
    } as never);
    render(React.createElement(SecurityPanel), { wrapper });
    expect(screen.getByText(/보안 이슈가 없습니다/)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/SecurityPanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL.

- [ ] **Step 3: Implement SecurityPanel**

Create `GIDO/web/src/components/quality/panels/SecurityPanel.tsx`:

```tsx
import { Link } from 'react-router-dom';
import { useQualityDashboard } from '@/hooks/useQualityDashboard';
import { useQualityByCategory } from '@/hooks/useQualityByCategory';
import { useCompliance } from '@/hooks/useCompliance';
import { KpiCard } from '@/components/dashboard/KpiCard';

const SEVERITY_COLOR: Record<string, string> = {
  high: 'var(--status-danger)',
  medium: 'var(--status-warning)',
  low: 'var(--text-muted)',
};

export function SecurityPanel() {
  const { data: qd } = useQualityDashboard();
  const { data: catData } = useQualityByCategory();
  const { data: compliance } = useCompliance();

  const violationCount = catData.categories.reduce((sum, c) => sum + c.violation_count, 0);
  const piiFindings = compliance?.pii_findings ?? [];
  const topFindings = piiFindings.slice(0, 5);

  const noIssues = piiFindings.length === 0 && violationCount === 0;

  if (noIssues) {
    return (
      <section className="rounded-lg border p-8 text-center mt-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--status-success)' }}>보안 이슈가 없습니다 ✓</p>
      </section>
    );
  }

  return (
    <section className="space-y-4 mt-4">
      <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
        <KpiCard label="결함률" value={String(qd.defect_rate)} delta="" icon="AlertTriangle" />
        <KpiCard label="위반 항목" value={String(violationCount)} delta="" icon="ShieldAlert" />
        <KpiCard label="품질 점수" value={`${qd.quality_score}%`} delta="" icon="ShieldCheck" />
      </div>

      {piiFindings.length > 0 && (
        <div className="rounded-lg border p-4"
          style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold" style={{ color: 'var(--text-primary)' }}>
              PII 발견 항목 (상위 5개)
            </h3>
            <Link to="/quality?tab=compliance" className="text-xs underline"
              style={{ color: 'var(--brand-primary)' }}>전체 보기 →</Link>
          </div>
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b text-left" style={{ borderColor: 'var(--border-default)' }}>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>파일</th>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>라인</th>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>유형</th>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>심각도</th>
              </tr>
            </thead>
            <tbody>
              {topFindings.map((f, idx) => (
                <tr key={`${f.file}-${f.line}-${idx}`} className="border-b" style={{ borderColor: 'var(--border-default)' }}>
                  <td className="px-2 py-1 font-mono text-xs" style={{ color: 'var(--text-primary)' }}>{f.file}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: 'var(--text-muted)' }}>{f.line}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: 'var(--text-muted)' }}>{f.type}</td>
                  <td className="px-2 py-1 text-xs font-semibold" style={{ color: SEVERITY_COLOR[f.severity] }}>
                    {f.severity}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <div className="rounded-lg border p-4 text-xs"
        style={{ borderColor: 'var(--brand-primary)', backgroundColor: 'var(--bg-inset)', color: 'var(--text-muted)' }}>
        OWASP Top 10 검토 · K-SEC-001 시크릿 금지
      </div>
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/SecurityPanel.test.tsx 2>&1 | tail -10
```
Expected: 5 tests pass.

- [ ] **Step 5: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/components/quality/panels/SecurityPanel.tsx \
        GIDO/web/src/components/quality/panels/SecurityPanel.test.tsx
git commit -m "feat: add SecurityPanel with PII findings preview and compliance link

Confidence: high
Scope-risk: low"
```

---

## Task 5: CompliancePanel (신규 — 가장 큰 갭)

**Files:**
- Create: `GIDO/web/src/components/quality/panels/CompliancePanel.tsx`
- Create: `GIDO/web/src/components/quality/panels/CompliancePanel.test.tsx`

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/quality/panels/CompliancePanel.test.tsx`:

```tsx
import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { CompliancePanel } from './CompliancePanel';

const mockCompliance = {
  overall_score: 85,
  checks: [
    { id: 'K-LAW-024', name: 'PII 금지', status: 'pass' as const, description: '주민번호 미입력' },
    { id: 'K-LAW-020', name: '딥페이크 표시', status: 'warning' as const, description: '표시 누락' },
    { id: 'K-LAW-001', name: '고영향 AI', status: 'fail' as const, description: '평가 미수행' },
  ],
  pii_findings: [
    { file: 'user.ts', line: 12, type: 'email', severity: 'medium' as const },
  ],
  deepfake_risk: { level: 'low' as const, score: 0.2, factors: ['no audio synthesis'] },
};

vi.mock('@/hooks/useCompliance', () => ({
  useCompliance: vi.fn(() => ({ data: mockCompliance, isLoading: false })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('CompliancePanel', () => {
  it('renders overall_score with color tier >= 80 (green)', () => {
    render(React.createElement(CompliancePanel), { wrapper });
    const score = screen.getByTestId('compliance-overall-score');
    expect(score).toHaveTextContent('85');
    expect(score).toHaveAttribute('data-tier', 'good');
  });

  it('renders all check items with status badges', () => {
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByText('PII 금지')).toBeInTheDocument();
    expect(screen.getByText('딥페이크 표시')).toBeInTheDocument();
    expect(screen.getByText('고영향 AI')).toBeInTheDocument();
  });

  it('renders PII findings table', () => {
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByText('user.ts')).toBeInTheDocument();
  });

  it('renders deepfake risk card', () => {
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByText(/딥페이크 리스크/)).toBeInTheDocument();
    expect(screen.getByText(/no audio synthesis/)).toBeInTheDocument();
  });

  it('renders empty state when data is undefined', async () => {
    const { useCompliance } = await import('@/hooks/useCompliance');
    vi.mocked(useCompliance).mockReturnValueOnce({ data: undefined, isLoading: false } as never);
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByText(/컴플라이언스 데이터를 가져올 수 없습니다/)).toBeInTheDocument();
  });

  it('renders tier=warning for overall_score 60-79', async () => {
    const { useCompliance } = await import('@/hooks/useCompliance');
    vi.mocked(useCompliance).mockReturnValueOnce({
      data: { ...mockCompliance, overall_score: 65 }, isLoading: false,
    } as never);
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByTestId('compliance-overall-score')).toHaveAttribute('data-tier', 'warning');
  });

  it('renders tier=danger for overall_score < 60', async () => {
    const { useCompliance } = await import('@/hooks/useCompliance');
    vi.mocked(useCompliance).mockReturnValueOnce({
      data: { ...mockCompliance, overall_score: 40 }, isLoading: false,
    } as never);
    render(React.createElement(CompliancePanel), { wrapper });
    expect(screen.getByTestId('compliance-overall-score')).toHaveAttribute('data-tier', 'danger');
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/CompliancePanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — module not found.

- [ ] **Step 3: Implement CompliancePanel**

Create `GIDO/web/src/components/quality/panels/CompliancePanel.tsx`:

```tsx
import { useCompliance } from '@/hooks/useCompliance';

const STATUS_COLOR: Record<string, string> = {
  pass: 'var(--status-success)',
  warning: 'var(--status-warning)',
  fail: 'var(--status-danger)',
};

const SEVERITY_COLOR: Record<string, string> = {
  high: 'var(--status-danger)',
  medium: 'var(--status-warning)',
  low: 'var(--text-muted)',
};

const RISK_LEVEL_COLOR: Record<string, string> = {
  high: 'var(--status-danger)',
  medium: 'var(--status-warning)',
  low: 'var(--status-success)',
};

function scoreTier(score: number): 'good' | 'warning' | 'danger' {
  if (score >= 80) return 'good';
  if (score >= 60) return 'warning';
  return 'danger';
}

const TIER_COLOR: Record<string, string> = {
  good: 'var(--status-success)',
  warning: 'var(--status-warning)',
  danger: 'var(--status-danger)',
};

export function CompliancePanel() {
  const { data: compliance, isLoading } = useCompliance();

  if (isLoading) {
    return <div className="p-6 text-sm mt-4" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  if (!compliance) {
    return (
      <section className="rounded-lg border p-8 text-center mt-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--text-muted)' }}>컴플라이언스 데이터를 가져올 수 없습니다</p>
      </section>
    );
  }

  const hasData = compliance.checks.length > 0 || compliance.pii_findings.length > 0;
  if (!hasData && compliance.overall_score === 0) {
    return (
      <section className="rounded-lg border p-8 text-center mt-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--text-muted)' }}>
          K-LAW 컴플라이언스 데이터가 없습니다 · 백엔드에서 자동 수집됩니다
        </p>
      </section>
    );
  }

  const tier = scoreTier(compliance.overall_score);

  return (
    <section className="space-y-4 mt-4">
      {/* Overall score */}
      <div className="rounded-lg border p-6 flex items-center justify-between"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
        <div>
          <p className="text-xs" style={{ color: 'var(--text-muted)' }}>전체 컴플라이언스 점수</p>
          <p data-testid="compliance-overall-score" data-tier={tier}
            className="text-4xl font-bold" style={{ color: TIER_COLOR[tier] }}>
            {compliance.overall_score}
          </p>
        </div>
        <div className="text-right">
          <p className="text-xs" style={{ color: 'var(--text-muted)' }}>K-LAW 검사 항목</p>
          <p className="text-2xl font-semibold" style={{ color: 'var(--text-primary)' }}>
            {compliance.checks.length}
          </p>
        </div>
      </div>

      {/* Check list */}
      {compliance.checks.length > 0 && (
        <div className="rounded-lg border p-4"
          style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
          <h3 className="text-sm font-semibold mb-3" style={{ color: 'var(--text-primary)' }}>검사 항목</h3>
          <ul className="space-y-2">
            {compliance.checks.map((check) => (
              <li key={check.id} className="flex items-start gap-3 p-2 rounded"
                style={{ backgroundColor: 'var(--bg-inset)' }}>
                <span className="text-xs px-2 py-0.5 rounded font-semibold"
                  style={{ backgroundColor: STATUS_COLOR[check.status], color: 'var(--bg-base)' }}>
                  {check.status.toUpperCase()}
                </span>
                <div className="flex-1">
                  <p className="text-sm font-medium" style={{ color: 'var(--text-primary)' }}>{check.name}</p>
                  <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>{check.description}</p>
                </div>
              </li>
            ))}
          </ul>
        </div>
      )}

      {/* PII findings */}
      {compliance.pii_findings.length > 0 && (
        <div className="rounded-lg border p-4"
          style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
          <h3 className="text-sm font-semibold mb-3" style={{ color: 'var(--text-primary)' }}>
            PII 발견 항목 ({compliance.pii_findings.length})
          </h3>
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b text-left" style={{ borderColor: 'var(--border-default)' }}>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>파일</th>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>라인</th>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>유형</th>
                <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>심각도</th>
              </tr>
            </thead>
            <tbody>
              {compliance.pii_findings.map((f, idx) => (
                <tr key={`${f.file}-${f.line}-${idx}`} className="border-b" style={{ borderColor: 'var(--border-default)' }}>
                  <td className="px-2 py-1 font-mono text-xs" style={{ color: 'var(--text-primary)' }}>{f.file}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: 'var(--text-muted)' }}>{f.line}</td>
                  <td className="px-2 py-1 text-xs" style={{ color: 'var(--text-muted)' }}>{f.type}</td>
                  <td className="px-2 py-1 text-xs font-semibold" style={{ color: SEVERITY_COLOR[f.severity] }}>
                    {f.severity}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {/* Deepfake risk */}
      <div className="rounded-lg border p-4"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
        <h3 className="text-sm font-semibold mb-3" style={{ color: 'var(--text-primary)' }}>딥페이크 리스크</h3>
        <div className="flex items-center gap-4 mb-2">
          <span className="text-xs px-2 py-0.5 rounded font-semibold uppercase"
            style={{ backgroundColor: RISK_LEVEL_COLOR[compliance.deepfake_risk.level], color: 'var(--bg-base)' }}>
            {compliance.deepfake_risk.level}
          </span>
          <span className="text-sm" style={{ color: 'var(--text-muted)' }}>
            score: {compliance.deepfake_risk.score}
          </span>
        </div>
        {compliance.deepfake_risk.factors.length > 0 && (
          <ul className="text-xs space-y-1" style={{ color: 'var(--text-muted)' }}>
            {compliance.deepfake_risk.factors.map((f, i) => (
              <li key={i}>· {f}</li>
            ))}
          </ul>
        )}
      </div>

      <div className="rounded-lg border p-4 text-xs"
        style={{ borderColor: 'var(--brand-primary)', backgroundColor: 'var(--bg-inset)', color: 'var(--text-muted)' }}>
        K-LAW_024 (PII 금지) · K-LAW_020 (딥페이크 표시)
      </div>
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/CompliancePanel.test.tsx 2>&1 | tail -10
```
Expected: 7 tests pass.

- [ ] **Step 5: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/components/quality/panels/CompliancePanel.tsx \
        GIDO/web/src/components/quality/panels/CompliancePanel.test.tsx
git commit -m "feat: add CompliancePanel with K-LAW checks, PII findings, and deepfake risk

Confidence: high
Scope-risk: low"
```

---

## Task 6: ImpactPanel (드롭다운 + dependent query + Mermaid 방어)

**Files:**
- Create: `GIDO/web/src/components/quality/panels/ImpactPanel.tsx`
- Create: `GIDO/web/src/components/quality/panels/ImpactPanel.test.tsx`

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/quality/panels/ImpactPanel.test.tsx`:

```tsx
import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { ImpactPanel } from './ImpactPanel';

const mockSpecs = [
  { id: 'auth', title: 'Auth', tier: 'mvp', status: 'approved', priority: 'high',
    tags: [], quality_score: 90, requirement_count: 5, created_at: '', updated_at: '' },
  { id: 'pay', title: 'Pay', tier: 'mvp', status: 'approved', priority: 'high',
    tags: [], quality_score: 85, requirement_count: 3, created_at: '', updated_at: '' },
];

const mockImpact = {
  spec_id: 'auth',
  affected_files: [{ path: 'src/auth.ts', change_type: 'modified' as const, lines_changed: 42 }],
  dependencies: [{ from: 'auth', to: 'api', type: 'imports' as const }],
  mermaid_diagram: 'graph TD\n  auth --> api',
};

vi.mock('@/hooks/useSpecs', () => ({
  useSpecs: vi.fn(() => ({ data: { specs: mockSpecs, total: 2 }, isLoading: false })),
}));

vi.mock('@/hooks/useImpact', () => ({
  useImpact: vi.fn((specId: string) => ({
    data: specId ? mockImpact : undefined,
    isLoading: false,
  })),
}));

vi.mock('@/components/common/MermaidDiagram', () => ({
  MermaidDiagram: ({ chart }: { chart: string }) =>
    React.createElement('div', { 'data-testid': 'mermaid', 'data-chart': chart }),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('ImpactPanel', () => {
  it('renders dropdown with default = first approved spec', () => {
    render(React.createElement(ImpactPanel), { wrapper });
    const select = screen.getByLabelText(/spec 선택/i) as HTMLSelectElement;
    expect(select.value).toBe('auth');
  });

  it('changes useImpact target on dropdown change', async () => {
    const { useImpact } = await import('@/hooks/useImpact');
    render(React.createElement(ImpactPanel), { wrapper });
    const select = screen.getByLabelText(/spec 선택/i);
    fireEvent.change(select, { target: { value: 'pay' } });
    expect(vi.mocked(useImpact).mock.calls.at(-1)?.[0]).toBe('pay');
  });

  it('renders affected files table', () => {
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByText('src/auth.ts')).toBeInTheDocument();
    expect(screen.getByText('42')).toBeInTheDocument();
  });

  it('renders dependencies list', () => {
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByText(/auth → api/)).toBeInTheDocument();
  });

  it('renders MermaidDiagram when mermaid_diagram is non-empty', () => {
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByTestId('mermaid')).toBeInTheDocument();
  });

  it('renders empty state when mermaid_diagram is blank', async () => {
    const { useImpact } = await import('@/hooks/useImpact');
    vi.mocked(useImpact).mockReturnValueOnce(
      { data: { ...mockImpact, mermaid_diagram: '   ' }, isLoading: false } as never
    );
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByText(/의존성 다이어그램 미생성/)).toBeInTheDocument();
  });

  it('renders empty state when no approved specs', async () => {
    const { useSpecs } = await import('@/hooks/useSpecs');
    vi.mocked(useSpecs).mockReturnValueOnce({ data: { specs: [], total: 0 }, isLoading: false } as never);
    render(React.createElement(ImpactPanel), { wrapper });
    expect(screen.getByText(/approved 스펙이 없습니다/)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/ImpactPanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — module not found.

- [ ] **Step 3: Implement ImpactPanel**

Create `GIDO/web/src/components/quality/panels/ImpactPanel.tsx`:

```tsx
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useSpecs } from '@/hooks/useSpecs';
import { useImpact } from '@/hooks/useImpact';
import { MermaidDiagram } from '@/components/common/MermaidDiagram';

const CHANGE_TYPE_COLOR: Record<string, string> = {
  added: 'var(--status-success)',
  modified: 'var(--status-warning)',
  deleted: 'var(--status-danger)',
};

export function ImpactPanel() {
  const [userPicked, setUserPicked] = useState<string | null>(null);
  const { data: specsData, isLoading: specsLoading } = useSpecs({ status: 'approved' });
  const approvedSpecs = specsData?.specs ?? [];
  const selectedSpecId = userPicked ?? approvedSpecs[0]?.id ?? '';
  const { data: impact, isLoading: impactLoading } = useImpact(selectedSpecId);

  if (specsLoading) {
    return <div className="p-6 text-sm mt-4" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  if (approvedSpecs.length === 0) {
    return (
      <section className="rounded-lg border p-8 text-center mt-4 space-y-3"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--text-muted)' }}>approved 스펙이 없습니다</p>
        <Link to="/specs" className="text-xs underline" style={{ color: 'var(--brand-primary)' }}>
          스펙 목록 →
        </Link>
      </section>
    );
  }

  return (
    <section className="space-y-4 mt-4">
      <div className="rounded-lg border p-4"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
        <label htmlFor="impact-spec-select" className="text-xs block mb-2"
          style={{ color: 'var(--text-muted)' }}>Spec 선택</label>
        <select
          id="impact-spec-select"
          value={selectedSpecId}
          onChange={(e) => setUserPicked(e.target.value)}
          className="w-full px-3 py-2 text-sm rounded border"
          style={{
            borderColor: 'var(--border-default)',
            backgroundColor: 'var(--bg-base)',
            color: 'var(--text-primary)',
          }}
        >
          {approvedSpecs.map((s) => (
            <option key={s.id} value={s.id}>{s.id} — {s.title}</option>
          ))}
        </select>
      </div>

      {impactLoading && (
        <div className="p-4 text-sm" style={{ color: 'var(--text-muted)' }}>영향 분석 중...</div>
      )}

      {!impactLoading && !impact && (
        <section className="rounded-lg border p-8 text-center"
          style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
          <p className="text-sm" style={{ color: 'var(--text-muted)' }}>영향 분석 데이터 없음</p>
        </section>
      )}

      {impact && (
        <>
          {/* Affected files */}
          <div className="rounded-lg border p-4"
            style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
            <h3 className="text-sm font-semibold mb-3" style={{ color: 'var(--text-primary)' }}>
              영향 파일 ({impact.affected_files.length})
            </h3>
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b text-left" style={{ borderColor: 'var(--border-default)' }}>
                  <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>경로</th>
                  <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>변경</th>
                  <th className="px-2 py-1 font-medium" style={{ color: 'var(--text-muted)' }}>라인</th>
                </tr>
              </thead>
              <tbody>
                {impact.affected_files.map((f, idx) => (
                  <tr key={`${f.path}-${idx}`} className="border-b" style={{ borderColor: 'var(--border-default)' }}>
                    <td className="px-2 py-1 font-mono text-xs" style={{ color: 'var(--text-primary)' }}>{f.path}</td>
                    <td className="px-2 py-1">
                      <span className="text-xs px-2 py-0.5 rounded font-semibold"
                        style={{ backgroundColor: CHANGE_TYPE_COLOR[f.change_type], color: 'var(--bg-base)' }}>
                        {f.change_type}
                      </span>
                    </td>
                    <td className="px-2 py-1 text-xs" style={{ color: 'var(--text-muted)' }}>{f.lines_changed}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {/* Dependencies */}
          {impact.dependencies.length > 0 && (
            <div className="rounded-lg border p-4"
              style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
              <h3 className="text-sm font-semibold mb-3" style={{ color: 'var(--text-primary)' }}>
                의존성 ({impact.dependencies.length})
              </h3>
              <ul className="space-y-1 text-xs">
                {impact.dependencies.map((d, idx) => (
                  <li key={`${d.from}-${d.to}-${idx}`} style={{ color: 'var(--text-muted)' }}>
                    <span className="font-mono">{d.from} → {d.to}</span>{' '}
                    <span className="text-[10px] uppercase">({d.type})</span>
                  </li>
                ))}
              </ul>
            </div>
          )}

          {/* Mermaid diagram with blank-string guard */}
          <div className="rounded-lg border p-4"
            style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
            <h3 className="text-sm font-semibold mb-3" style={{ color: 'var(--text-primary)' }}>의존성 다이어그램</h3>
            {impact.mermaid_diagram?.trim() ? (
              <MermaidDiagram chart={impact.mermaid_diagram} />
            ) : (
              <p className="text-sm text-center py-6" style={{ color: 'var(--text-muted)' }}>
                의존성 다이어그램 미생성
              </p>
            )}
          </div>

          <div className="rounded-lg border p-4 text-xs"
            style={{ borderColor: 'var(--brand-primary)', backgroundColor: 'var(--bg-inset)', color: 'var(--text-muted)' }}>
            변경 전 의존성 검토 권장
          </div>
        </>
      )}
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/quality/panels/ImpactPanel.test.tsx 2>&1 | tail -10
```
Expected: 7 tests pass.

- [ ] **Step 5: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/components/quality/panels/ImpactPanel.tsx \
        GIDO/web/src/components/quality/panels/ImpactPanel.test.tsx
git commit -m "feat: add ImpactPanel with spec dropdown and mermaid diagram

Confidence: high
Scope-risk: low"
```

---

## Task 7: Refactor QualityCompliance.tsx (탭 컨테이너만 유지)

**Files:**
- Modify: `GIDO/web/src/pages/QualityCompliance.tsx` (346 → ~90 LOC)

- [ ] **Step 1: Replace the entire file**

Replace `GIDO/web/src/pages/QualityCompliance.tsx` with:

```tsx
import { useSearchParams } from 'react-router-dom';
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs';
import {
  ShieldCheck, Scale, BarChart3, GitBranch, RefreshCw, Shield,
} from 'lucide-react';
import { QualityOverviewPanel } from '@/components/quality/panels/QualityOverviewPanel';
import { CompliancePanel } from '@/components/quality/panels/CompliancePanel';
import { SecurityPanel } from '@/components/quality/panels/SecurityPanel';
import { GapAnalysisPanel } from '@/components/quality/panels/GapAnalysisPanel';
import { ImpactPanel } from '@/components/quality/panels/ImpactPanel';
import { SyncStatusPanel } from '@/components/quality/panels/SyncStatusPanel';

const TAB_ITEMS = [
  { id: 'quality',      label: '품질',       icon: ShieldCheck },
  { id: 'security',     label: '보안',       icon: Shield },
  { id: 'compliance',   label: '컴플라이언스', icon: Scale },
  { id: 'gap-analysis', label: '갭 분석',     icon: BarChart3 },
  { id: 'impact',       label: '영향 분석',   icon: GitBranch },
  { id: 'sync-status',  label: '동기화',      icon: RefreshCw },
] as const;

export default function QualityCompliance() {
  const [searchParams, setSearchParams] = useSearchParams();
  const requestedTab = searchParams.get('tab') ?? 'quality';
  const activeTab = TAB_ITEMS.some((t) => t.id === requestedTab) ? requestedTab : 'quality';

  return (
    <div data-testid="view-root" data-view="quality" className="p-6 space-y-4">
      <h1 className="text-2xl font-semibold" style={{ color: 'var(--text-primary)' }}>
        품질 및 컴플라이언스
      </h1>

      <Tabs
        value={activeTab}
        onValueChange={(value) => {
          setSearchParams(value === 'quality' ? {} : { tab: value });
        }}
      >
        <TabsList role="tablist" className="w-full justify-start"
          style={{ backgroundColor: 'var(--bg-elevated)' }}>
          {TAB_ITEMS.map((tab) => (
            <TabsTrigger key={tab.id} value={tab.id} role="tab"
              className="flex items-center gap-1.5 text-xs">
              <tab.icon className="w-3.5 h-3.5" />
              {tab.label}
            </TabsTrigger>
          ))}
        </TabsList>

        <TabsContent value="quality">      <QualityOverviewPanel /></TabsContent>
        <TabsContent value="security">     <SecurityPanel /></TabsContent>
        <TabsContent value="compliance">   <CompliancePanel /></TabsContent>
        <TabsContent value="gap-analysis"> <GapAnalysisPanel /></TabsContent>
        <TabsContent value="impact">       <ImpactPanel /></TabsContent>
        <TabsContent value="sync-status">  <SyncStatusPanel /></TabsContent>
      </Tabs>
    </div>
  );
}
```

- [ ] **Step 2: Verify lint and type checks**

```bash
cd GIDO/web && bun run lint 2>&1 | grep -E "error TS|QualityCompliance" | head -20
```
Expected: no errors in QualityCompliance.tsx. (Existing project-wide lint warnings unrelated to this file are OK.)

- [ ] **Step 3: Run full test suite to catch regressions**

```bash
cd GIDO/web && bun run test:run 2>&1 | tail -15
```
Expected: all tests pass. If `QualityCompliance.test.tsx` exists and tests deprecated FALLBACK rendering, update those assertions.

- [ ] **Step 4: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/pages/QualityCompliance.tsx
git commit -m "refactor: strip QualityCompliance to thin tab container

Remove FALLBACK dummies (SPEC/HEATMAP/SYNC), hardcoded ReactFlow nodes,
and inline data fetching. Each tab now self-fetches via dedicated panel.

Confidence: high
Scope-risk: medium — page LOC 346 → ~70, 3 dummy datasets removed"
```

---

## Task 8: Add Gap/Impact/Sync menu items to Sidebar

**Files:**
- Modify: `GIDO/web/src/components/layout/Sidebar.tsx`
- Modify: `GIDO/web/src/components/layout/Sidebar.test.tsx`

- [ ] **Step 1: Update the failing sidebar test**

Open `GIDO/web/src/components/layout/Sidebar.test.tsx` and locate the `Analysis & Check` nav-item assertions. Add the 3 new items.

The existing test (line 36 region) checks:
```ts
{ path: "/web-analysis", label: "Web" },
// ... existing items
{ path: "/workflow/gate-check", label: "Gate" },
```

Add (preserve existing order — insert before Gate):

```ts
{ path: "/quality?tab=gap-analysis", label: "Gap" },
{ path: "/quality?tab=impact", label: "Impact" },
{ path: "/quality?tab=sync-status", label: "Sync" },
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/layout/Sidebar.test.tsx 2>&1 | tail -15
```
Expected: FAIL — new labels not in DOM.

- [ ] **Step 3: Update Sidebar.tsx NAV_GROUPS**

In `GIDO/web/src/components/layout/Sidebar.tsx`, locate the `Analysis & Check` group (around line 72-81). Add the 3 items before `Gate`:

```tsx
{
  title: "Analysis & Check",
  items: [
    { to: "/web-analysis", icon: BarChart3, label: "Web" },
    { to: "/quality", icon: ShieldCheck, label: "Quality", end: true },
    { to: "/quality?tab=security", icon: ShieldCheck, label: "Security" },
    { to: "/quality?tab=compliance", icon: Scale, label: "Compliance" },
    { to: "/quality?tab=gap-analysis", icon: GitCompare, label: "Gap" },          // 🆕
    { to: "/quality?tab=impact", icon: Network, label: "Impact" },                // 🆕
    { to: "/quality?tab=sync-status", icon: RefreshCw, label: "Sync" },           // 🆕
    { to: "/workflow/gate-check", icon: Gauge, label: "Gate" },
  ],
},
```

Add `GitCompare` and `Network` to the lucide-react imports at the top of the file. `RefreshCw` is likely already imported elsewhere — verify before adding duplicates.

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/layout/Sidebar.test.tsx 2>&1 | tail -10
```
Expected: tests pass.

- [ ] **Step 5: Verify build**

```bash
cd GIDO/web && bun run lint 2>&1 | grep -E "error TS|Sidebar" | head -10
```
Expected: no errors.

- [ ] **Step 6: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add GIDO/web/src/components/layout/Sidebar.tsx \
        GIDO/web/src/components/layout/Sidebar.test.tsx
git commit -m "feat: add Gap/Impact/Sync menu items to Analysis & Check sidebar

Confidence: high
Scope-risk: low"
```

---

## Task 9: Delete Quality.tsx (orphan)

**Files:**
- Delete: `GIDO/web/src/pages/Quality.tsx` (544 LOC, unused)

- [ ] **Step 1: Verify Quality.tsx has no importers**

```bash
cd GIDO/web && grep -rn "from.*pages/Quality['\"]" src/ 2>/dev/null
```
Expected: empty output (no importers).

- [ ] **Step 2: Delete the file**

```bash
rm GIDO/web/src/pages/Quality.tsx
```

- [ ] **Step 3: Verify build**

```bash
cd GIDO/web && bun run lint 2>&1 | grep -E "error TS|Quality" | head -10
cd GIDO/web && bun run test:run 2>&1 | tail -5
```
Expected: no compile errors, all tests pass.

- [ ] **Step 4: Commit**

```bash
cd /Volumes/data/DEV/KLIC-SpecDriven
git add -A GIDO/web/src/pages/Quality.tsx
git commit -m "chore: remove orphan Quality.tsx (544 LOC unused since QualityCompliance took over)

Confidence: high
Scope-risk: low"
```

---

## Task 10: E2E Verification

**Files:** No code changes — verification only.

- [ ] **Step 1: Start dev server**

```bash
cd GIDO/web && bun run dev
# Open http://localhost:5173
```

- [ ] **Step 2: Verify each tab URL**

Navigate sequentially:

| URL | Expected |
|-----|----------|
| `/quality` | QualityOverviewPanel — 6 KPI cards + 3 donuts + spec table (or empty state if no specs) |
| `/quality?tab=security` | SecurityPanel — 3 KPI cards + PII findings table (top 5) + "전체 보기 →" link |
| `/quality?tab=compliance` | CompliancePanel — overall score + check list + PII findings + deepfake risk |
| `/quality?tab=gap-analysis` | GapAnalysisPanel — 3 KPI cards + heatmap + missing requirements table |
| `/quality?tab=impact` | ImpactPanel — spec dropdown + affected files table + dependencies + mermaid diagram |
| `/quality?tab=sync-status` | SyncStatusPanel — 4 KPI cards + sync tree |

For each tab, verify:
- No FALLBACK dummy data ("REQ-001 User Authentication", "Auth-Coverage", etc.) — confirms removal
- Empty state renders gracefully when backend returns empty

- [ ] **Step 3: Verify sidebar active state**

- Click each new sidebar item (Gap, Impact, Sync) — active highlight should follow.
- Click Security/Compliance — Quality (parent `/quality`) and child should both show appropriate highlight per existing `isNavItemActive` logic.

- [ ] **Step 4: Verify SecurityPanel → CompliancePanel link**

- Open `/quality?tab=security`
- Click "전체 보기 →" link
- Expect navigation to `/quality?tab=compliance`

- [ ] **Step 5: Verify ImpactPanel dropdown behavior**

- Open `/quality?tab=impact`
- Verify default selection is first approved spec
- Change dropdown → URL stays same but content updates (different `affected_files`)

- [ ] **Step 6: Production build**

```bash
cd GIDO/web && bun run build 2>&1 | tail -5
```
Expected: build succeeds.

---

## Self-Review

**Spec coverage check:**

| Spec section | Plan task |
|---|---|
| QualityOverviewPanel | Task 3 |
| CompliancePanel (largest gap) | Task 5 |
| SecurityPanel (PII top 5 + link) | Task 4 |
| GapAnalysisPanel | Task 2 |
| ImpactPanel (dropdown + dependent query + mermaid guard) | Task 6 |
| SyncStatusPanel | Task 1 |
| QualityCompliance.tsx refactor (FALLBACK removal) | Task 7 |
| Sidebar 3 new menu items | Task 8 |
| Quality.tsx orphan removal | Task 9 |
| E2E verification | Task 10 |

**Logical issues addressed from design self-review:**

| Issue | Plan location |
|-------|---------------|
| `selectedSpecId` 폴백 패턴 (no `useEffect`) | Task 6 Step 3 — `userPicked ?? approvedSpecs[0]?.id ?? ''` |
| CompliancePanel Empty State (no scan button) | Task 5 Step 3 — static message only |
| PII findings 위계 분리 (Security top 5 + Compliance full) | Tasks 4 & 5 |
| GapAnalysis missing requirements table data source | Task 2 Step 3 — `specs.flatMap(s => s.missing_requirements.map(...))` |
| Mermaid blank-string guard | Task 6 Step 3 — `mermaid_diagram?.trim()` check |

**Placeholder scan:** No TBD/TODO. All code blocks complete. All bash commands have expected output.

**Type consistency:**
- All panels are zero-prop components (no `onTrigger` like Workflow panels — Quality has no mutations)
- All tests use the same `QueryClient` + `MemoryRouter` wrapper pattern
- `SpecSummary` field names match (`id`, `title`, `tier`, `status`, `priority`, `tags`, `quality_score`, `requirement_count`, `created_at`, `updated_at`) consistent with backend
- `ComplianceResponse` field names (`overall_score`, `checks`, `pii_findings`, `deepfake_risk`) consistent with `types/compliance.ts`
- `ImpactResponse` field names (`spec_id`, `affected_files`, `dependencies`, `mermaid_diagram`) consistent with `types/impact.ts`
- `GapAnalysisResponse` field names (`overall_rate`, `status`, `specs[].match_rate/implemented/total/missing_requirements`) consistent with `types/gap.ts`
