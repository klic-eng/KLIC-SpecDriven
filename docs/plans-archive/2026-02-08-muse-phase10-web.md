# MUSE Phase 10: GIDO 웹에 MUSE 페이지 추가

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 기존 GIDO 웹 대시보드에 MUSE 관리 페이지 추가

**중요:** 이 Phase는 새로운 웹 애플리케이션을 만드는 것이 **아닙니다**. 기존 GIDO 웹 (`GIDO/web/`)에 MUSE 페이지를 **추가**하는 작업입니다.

**기존 GIDO 웹 구조:**
```
GIDO/web/
├── src/
│   ├── pages/           # 이미 20+ 페이지 존재
│   ├── components/      # 이미 재사용 가능한 컴포넌트 다수
│   ├── api/             # fetchApi 패턴, React Query 사용
│   ├── contexts/        # AuthContext 등 이미 구현됨
│   └── App.tsx          # 라우팅 구조 이미 있음
```

**작업 방식:**
1. 기존 App.tsx에 MUSE 라우트 추가
2. 기존 Sidebar.tsx에 MUSE 메뉴 추가
3. 기존 컴포넌트 스타일 따르기 (StatCard, Badge 등)
4. 기존 API 패턴 따르기 (api/client.ts, fetchApi)

**Tech Stack:** (기존과 동일)
- React 19 + TypeScript + Vite 7
- Tailwind CSS 4 + Lucide Icons
- React Query (TanStack Query)
- Axum REST API (이미 구현됨)

**PREREQUISITE:** Phase 5 완료 권장 (Feedback API 필요)

**CAN START:** Phase 8, 9와 병렬 가능

---

## 기존 GIDO 웹 구조 분석

### 현재 GIDO 웹 상태

GIDO는 이미 완전한 웹 대시보드를 운영 중입니다:

```
GIDO/web/
├── src/
│   ├── pages/           # 16개 페이지 이미 존재
│   │   ├── Dashboard.tsx
│   │   ├── SpecList.tsx
│   │   ├── Quality.tsx
│   │   ├── Amen.tsx
│   │   ├── GidoAssistant.tsx
│   │   └── ...
│   ├── components/
│   │   ├── layout/
│   │   │   ├── Layout.tsx       # 이미 있음
│   │   │   ├── Sidebar.tsx      # 이미 있음
│   │   │   └── Header.tsx       # 이미 있음
│   │   ├── dashboard/
│   │   │   └── StatCard.tsx     # ✅ 재사용 가능
│   │   ├── specs/
│   │   │   ├── SpecTable.tsx    # 참고 가능
│   │   │   └── TierBadge.tsx    # ✅ 재사용 가능
│   │   └── common/
│   │       ├── MarkdownRenderer.tsx  # ✅ 재사용
│   │       └── ExportButton.tsx      # ✅ 재사용
│   ├── api/
│   │   ├── client.ts        # fetchApi 패턴
│   │   ├── specs.ts         # API 예시
│   │   └── ...
│   ├── contexts/
│   │   └── AuthContext.tsx  # 인증 구조
│   └── App.tsx            # 라우팅 구조
```

### 재사용 가능한 컴포넌트

| 컴포넌트 | 위치 | MUSE 활용 |
|---------|------|-----------|
| `StatCard` | `dashboard/StatCard.tsx` | MuseStatCard 기반으로 수정 |
| `TierBadge` | `specs/TierBadge.tsx` | 신뢰도 배지로 활용 |
| `MarkdownRenderer` | `common/MarkdownRenderer.tsx` | SOUL.md/MEMORY.md 표시 |
| `ExportButton` | `common/ExportButton.tsx` | 본능 export에 활용 |
| `Collapsible` | `common/Collapsible.tsx` | 패턴/본능 접기 |

### API 패턴 (기존 방식 따르기)

```typescript
// 기존 GIDO API 패턴
import { fetchApi } from './api/client';

export async function getSpecs(): Promise<Spec[]> {
  return fetchApi<Spec[]>('/specs');
}
```

### 라우팅 패턴 (기존 방식 따르기)

```typescript
// 기존 GIDO 라우팅 패턴
<Route element={<ProtectedLayout />}>
  <Route path="/specs" element={<SpecList />} />
  <Route path="/quality" element={<Quality />} />
</Route>
```

---

## Task 1: MUSE API 클라이언트 추가 (기존 api/ 폴더에)

**기존 GIDO API 패턴 따르기:**

```typescript
// 기존: web/src/api/specs.ts
import { fetchApi } from './client';

export async function getSpecs(): Promise<Spec[]> {
  return fetchApi<Spec[]>('/specs');
}
```

**Files:**
- Create: `GIDO/web/src/api/muse.ts` (기존 api/ 폴더에 추가)
- Update: `GIDO/src/commands/web.rs` (기존 Axum 라우터에 MUSE 엔드포인트 추가)

**Step 1: TypeScript API 클라이언트**

```typescript
// web/src/api/muse.ts

import { fetchApi } from './client';

// ==================== Types ====================

export interface MuseStatus {
  total_observations: number;
  total_patterns: number;
  total_instincts: number;
  total_suggestions: number;
  acceptance_rate: number;
  active_domains: string[];
  last_analysis: string;
}

export interface Pattern {
  id: string;
  pattern: string;
  confidence: number;
  count: number;
  domain: string;
  created_at: string;
}

export interface Instinct {
  id: string;
  trigger: string;
  confidence: number;
  domain: string;
  action: string;
  evidence: string;
  created_at: string;
  source: 'manual' | 'auto_discovered';
}

export interface Suggestion {
  id: string;
  type: 'skill' | 'rule' | 'hook';
  title: string;
  description: string;
  confidence: number;
  created_at: string;
}

export interface Rule {
  id: string;
  rule: string;
  event: string;
  matcher: string;
  action: string;
  enabled: boolean;
}

export interface ErrorEntry {
  id: string;
  pattern: string;
  count: number;
  resolution: string;
  hook_generated: boolean;
}

export interface MemorySummary {
  total_sessions: number;
  recent_sessions: SessionSummary[];
  memory_size: number;
}

export interface SessionSummary {
  date: string;
  tasks: string[];
  problems_solved: string[];
  learnings: string[];
}

export interface ContextSearchResult {
  items: ContextItem[];
  total_found: number;
  search_time_ms: number;
  layers_queried: string[];
}

export interface ContextItem {
  id: string;
  layer: string;
  content: string;
  source: string;
  confidence: number;
  tags: string[];
  metadata: {
    itemType: 'Knowledge' | 'Learning' | 'Observation';
    validated: boolean;
    domain?: string;
  };
}

// ==================== Status & Dashboard ====================

export async function getMuseStatus(): Promise<MuseStatus> {
  return fetchApi<MuseStatus>('/muse/status');
}

// ==================== Patterns ====================

export async function getPatterns(filters?: {
  domain?: string;
  min_confidence?: number;
  limit?: number;
}): Promise<Pattern[]> {
  const params = new URLSearchParams();
  if (filters?.domain) params.set('domain', filters.domain);
  if (filters?.min_confidence) params.set('min_confidence', filters.min_confidence.toString());
  if (filters?.limit) params.set('limit', filters.limit.toString());

  return fetchApi<Pattern[]>(`/muse/patterns?${params}`);
}

export async function getPattern(id: string): Promise<Pattern> {
  return fetchApi<Pattern>(`/muse/patterns/${id}`);
}

// ==================== Instincts ====================

export async function getInstincts(filters?: {
  domain?: string;
  min_confidence?: number;
}): Promise<Instinct[]> {
  const params = new URLSearchParams();
  if (filters?.domain) params.set('domain', filters.domain);
  if (filters?.min_confidence) params.set('min_confidence', filters.min_confidence.toString());

  return fetchApi<Instinct[]>(`/muse/instincts?${params}`);
}

export async function getInstinct(id: string): Promise<Instinct> {
  return fetchApi<Instinct>(`/muse/instincts/${id}`);
}

export async function exportInstincts(options?: {
  domains?: string[];
  format?: 'json' | 'tar.gz';
}): Promise<Blob> {
  const params = new URLSearchParams();
  if (options?.domains) params.set('domains', options.domains.join(','));
  if (options?.format) params.set('format', options.format);

  const response = await fetch(`/api/muse/instincts/export?${params}`);
  if (!response.ok) throw new Error('Export failed');
  return response.blob();
}

export async function importInstincts(file: File): Promise<{ imported: number }> {
  const formData = new FormData();
  formData.append('file', file);

  const response = await fetch('/api/muse/instincts/import', {
    method: 'POST',
    body: formData,
  });

  if (!response.ok) throw new Error('Import failed');
  return response.json();
}

// ==================== Suggestions ====================

export async function getSuggestions(limit?: number): Promise<Suggestion[]> {
  return fetchApi<Suggestion[]>(`/muse/suggestions?limit=${limit || 20}`);
}

export async function acceptSuggestion(id: string): Promise<void> {
  await fetchApi<void>(`/muse/suggestions/${id}/accept`, {
    method: 'POST',
  });
}

export async function rejectSuggestion(id: string): Promise<void> {
  await fetchApi<void>(`/muse/suggestions/${id}/reject`, {
    method: 'POST',
  });
}

// ==================== Rules ====================

export async function getRules(): Promise<Rule[]> {
  return fetchApi<Rule[]>('/muse/rules');
}

export async function addRule(rule: string): Promise<Rule> {
  return fetchApi<Rule>('/muse/rules', {
    method: 'POST',
    body: JSON.stringify({ rule }),
  });
}

export async function removeRule(id: string): Promise<void> {
  await fetchApi<void>(`/muse/rules/${id}`, {
    method: 'DELETE',
  });
}

export async function enableRule(id: string): Promise<void> {
  await fetchApi<void>(`/muse/rules/${id}/enable`, {
    method: 'POST',
  });
}

export async function disableRule(id: string): Promise<void> {
  await fetchApi<void>(`/muse/rules/${id}/disable`, {
    method: 'POST',
  });
}

// ==================== Errors ====================

export async function getErrors(): Promise<ErrorEntry[]> {
  return fetchApi<ErrorEntry[]>('/muse/errors');
}

export async function getError(id: string): Promise<ErrorEntry> {
  return fetchApi<ErrorEntry>(`/muse/errors/${id}`);
}

export async function generateErrorHook(id: string): Promise<Rule> {
  return fetchApi<Rule>(`/muse/errors/${id}/generate-hook`, {
    method: 'POST',
  });
}

// ==================== Memory ====================

export async function getMemorySummary(): Promise<MemorySummary> {
  return fetchApi<MemorySummary>('/muse/memory');
}

export async function getMemoryContent(type: 'soul' | 'memory' | 'heartbeat'): Promise<string> {
  const response = await fetch(`/api/muse/markdown/${type}`);
  if (!response.ok) throw new Error('Failed to fetch memory');
  return response.text();
}

export async function updateMemoryContent(type: 'soul' | 'memory', content: string): Promise<void> {
  await fetchApi<void>(`/muse/markdown/${type}`, {
    method: 'PUT',
    body: JSON.stringify({ content }),
  });
}

export async function searchMemory(query: string): Promise<ContextSearchResult> {
  return fetchApi<ContextSearchResult>(`/muse/memory/search?q=${encodeURIComponent(query)}`);
}

// ==================== Context Search ====================

export async function searchContext(query: string, options?: {
  layers?: string[];
  limit?: number;
}): Promise<ContextSearchResult> {
  const params = new URLSearchParams();
  params.set('query', query);
  if (options?.layers) params.set('layers', options.layers.join(','));
  if (options?.limit) params.set('limit', options.limit.toString());

  return fetchApi<ContextSearchResult>(`/muse/context/search?${params}`);
}

// ==================== Evolution ====================

export async function getDomains(): Promise<{ name: string; count: number }[]> {
  return fetchApi<{ name: string; count: number }[]>('/muse/domains');
}

export async function evolveDomain(domain: string): Promise<Suggestion> {
  return fetchApi<Suggestion>(`/muse/evolve/${domain}`, {
    method: 'POST',
  });
}

// ==================== React Query Keys ====================

export const museKeys = {
  status: ['muse', 'status'] as const,
  patterns: (filters?: { domain?: string; min_confidence?: number }) =>
    ['muse', 'patterns', filters] as const,
  pattern: (id: string) => ['muse', 'patterns', id] as const,
  instincts: (filters?: { domain?: string; min_confidence?: number }) =>
    ['muse', 'instincts', filters] as const,
  instinct: (id: string) => ['muse', 'instincts', id] as const,
  suggestions: (limit?: number) => ['muse', 'suggestions', limit] as const,
  rules: ['muse', 'rules'] as const,
  errors: ['muse', 'errors'] as const,
  memory: ['muse', 'memory'] as const,
  domains: ['muse', 'domains'] as const,
  context: (query: string, options?: { layers?: string[]; limit?: number }) =>
    ['muse', 'context', query, options] as const,
};
```

**Step 2: Rust REST API 엔드포인트**

```rust
// src/commands/web.rs (MUSE API 추가)

use axum::{
    routing::{get, post, delete, put},
    Json, Router,
};
use serde_json::Value;

// MUSE 상태
pub async fn get_muse_status() -> Result<Json<MuseStatus>, AppError> {
    // 구현...
}

// Patterns
pub async fn get_patterns(Query(params): Query<PatternFilter>) -> Result<Json<Vec<Pattern>>, AppError> {
    // 구현...
}

// Instincts
pub async fn get_instincts(Query(params): Query<InstinctFilter>) -> Result<Json<Vec<Instinct>>, AppError> {
    // 구현...
}

pub async fn export_instincts(Query(params): Query<ExportOptions>) -> Result<impl IntoResponse, AppError> {
    // 구현...
}

pub async fn import_instincts(mut multipart: Multipart) -> Result<Json<ImportResult>, AppError> {
    // 구현...
}

// Suggestions
pub async fn get_suggestions(Query(params): Query<SuggestionFilter>) -> Result<Json<Vec<Suggestion>>, AppError> {
    // 구현...
}

pub async fn accept_suggestion(Path(id): Path<String>) -> Result<StatusCode, AppError> {
    // 구현...
}

pub async fn reject_suggestion(Path(id): Path<String>) -> Result<StatusCode, AppError> {
    // 구현...
}

// 라우터 설정
pub fn muse_router() -> Router<AppState> {
    Router::new()
        .route("/status", get(get_muse_status))
        .route("/patterns", get(get_patterns))
        .route("/patterns/:id", get(get_pattern))
        .route("/instincts", get(get_instincts))
        .route("/instincts/:id", get(get_instinct))
        .route("/instincts/export", get(export_instincts))
        .route("/instincts/import", post(import_instincts))
        .route("/suggestions", get(get_suggestions))
        .route("/suggestions/:id/accept", post(accept_suggestion))
        .route("/suggestions/:id/reject", post(reject_suggestion))
        .route("/rules", get(get_rules).post(add_rule))
        .route("/rules/:id", delete(remove_rule))
        .route("/rules/:id/enable", post(enable_rule))
        .route("/rules/:id/disable", post(disable_rule))
        .route("/errors", get(get_errors))
        .route("/errors/:id", get(get_error))
        .route("/errors/:id/generate-hook", post(generate_error_hook))
        .route("/memory", get(get_memory_summary))
        .route("/markdown/:type", get(get_markdown).put(update_markdown))
        .route("/memory/search", get(search_memory))
        .route("/context/search", post(search_context))
        .route("/domains", get(get_domains))
        .route("/evolve/:domain", post(evolve_domain))
}
```

**Step 3: 커밋**

```bash
git add GIDO/web/src/api/muse.ts
git add GIDO/src/commands/web.rs
git commit -m "feat(muse): add MUSE API client and REST endpoints

- TypeScript API client with full type definitions
- React Query keys for caching
- Rust Axum REST API endpoints
- Support for patterns, instincts, suggestions, rules, errors, memory, context"
```

---

## Task 2: MUSE 대시보드 페이지

**Files:**
- Create: `GIDO/web/src/pages/MuseDashboard.tsx`
- Create: `GIDO/web/src/components/muse/MuseStatCard.tsx`
- Create: `GIDO/web/src/components/muse/AcceptanceRateChart.tsx`

**Step 1: StatCard 컴포넌트**

```typescript
// web/src/components/muse/MuseStatCard.tsx

import { LucideIcon } from 'lucide-react';

interface MuseStatCardProps {
  icon: LucideIcon;
  label: string;
  value: number | string;
  change?: number;
  color: 'blue' | 'green' | 'purple' | 'orange' | 'red';
}

const colorClasses = {
  blue: 'bg-blue-500 text-blue-500 dark:bg-blue-600 dark:text-blue-400',
  green: 'bg-green-500 text-green-500 dark:bg-green-600 dark:text-green-400',
  purple: 'bg-purple-500 text-purple-500 dark:bg-purple-600 dark:text-purple-400',
  orange: 'bg-orange-500 text-orange-500 dark:bg-orange-600 dark:text-orange-400',
  red: 'bg-red-500 text-red-500 dark:bg-red-600 dark:text-red-400',
};

export function MuseStatCard({ icon: Icon, label, value, change, color }: MuseStatCardProps) {
  const colors = colorClasses[color];

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <p className="text-sm text-gray-500 dark:text-gray-400">{label}</p>
          <p className="text-2xl font-bold text-gray-900 dark:text-gray-100 mt-1">
            {typeof value === 'number' ? value.toLocaleString() : value}
          </p>
          {change !== undefined && (
            <p className={`text-sm mt-1 ${change >= 0 ? 'text-green-600' : 'text-red-600'}`}>
              {change >= 0 ? '+' : ''}{change}%
            </p>
          )}
        </div>
        <div className={`p-2 rounded-lg ${colors} bg-opacity-10`}>
          <Icon className="w-5 h-5" />
        </div>
      </div>
    </div>
  );
}
```

**Step 2: AcceptanceRateChart 컴포넌트**

```typescript
// web/src/components/muse/AcceptanceRateChart.tsx

import { PieChart, Pie, Cell, ResponsiveContainer, Legend, Tooltip } from 'recharts';

interface AcceptanceRateChartProps {
  acceptanceRate: number;
  totalSuggestions: number;
}

const COLORS = {
  accepted: '#10b981',
  rejected: '#ef4444',
  pending: '#f59e0b',
};

export function AcceptanceRateChart({ acceptanceRate, totalSuggestions }: AcceptanceRateChartProps) {
  const accepted = Math.round(totalSuggestions * (acceptanceRate / 100));
  const rejected = Math.round(totalSuggestions * ((100 - acceptanceRate) / 100 * 0.5));
  const pending = totalSuggestions - accepted - rejected;

  const data = [
    { name: 'Accepted', value: accepted, color: COLORS.accepted },
    { name: 'Rejected', value: rejected, color: COLORS.rejected },
    { name: 'Pending', value: pending, color: COLORS.pending },
  ];

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        Suggestion Acceptance Rate
      </h3>
      <ResponsiveContainer width="100%" height={200}>
        <PieChart>
          <Pie
            data={data}
            cx="50%"
            cy="50%"
            innerRadius={40}
            outerRadius={70}
            paddingAngle={5}
            dataKey="value"
          >
            {data.map((entry, index) => (
              <Cell key={`cell-${index}`} fill={entry.color} />
            ))}
          </Pie>
          <Tooltip />
          <Legend />
        </PieChart>
      </ResponsiveContainer>
      <div className="mt-4 text-center">
        <p className="text-3xl font-bold text-green-600">{acceptanceRate.toFixed(1)}%</p>
        <p className="text-sm text-gray-500 dark:text-gray-400">Acceptance Rate</p>
      </div>
    </div>
  );
}
```

**Step 3: MuseDashboard 페이지**

```typescript
// web/src/pages/MuseDashboard.tsx

import { useQuery } from '@tanstack/react-query';
import { getMuseStatus, museKeys } from '../api/muse';
import { MuseStatCard } from '../components/muse/MuseStatCard';
import { AcceptanceRateChart } from '../components/muse/AcceptanceRateChart';
import {
  Database,
  Lightbulb,
  Brain,
  Bell,
  TrendingUp,
  Activity
} from 'lucide-react';

export function MuseDashboard() {
  const { data: status, isLoading, error } = useQuery({
    queryKey: museKeys.status,
    queryFn: getMuseStatus,
    refetchInterval: 30000, // 30초마다 갱신
  });

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg p-4">
        <p className="text-red-600 dark:text-red-400">Failed to load MUSE status</p>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          MUSE Dashboard
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Memory-Understanding-Skill-Evolution System
        </p>
      </div>

      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <MuseStatCard
          icon={Database}
          label="Total Observations"
          value={status?.total_observations || 0}
          color="blue"
        />
        <MuseStatCard
          icon={Lightbulb}
          label="Detected Patterns"
          value={status?.total_patterns || 0}
          color="green"
        />
        <MuseStatCard
          icon={Brain}
          label="Learned Instincts"
          value={status?.total_instincts || 0}
          color="purple"
        />
        <MuseStatCard
          icon={Bell}
          label="Pending Suggestions"
          value={status?.total_suggestions || 0}
          color="orange"
        />
      </div>

      {/* Charts Row */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <AcceptanceRateChart
          acceptanceRate={status?.acceptance_rate || 0}
          totalSuggestions={status?.total_suggestions || 0}
        />

        {/* Active Domains */}
        <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
            Active Domains
          </h3>
          <div className="space-y-2">
            {status?.active_domains.map((domain) => (
              <div
                key={domain}
                className="flex items-center gap-2 px-3 py-2 bg-gray-50 dark:bg-gray-700 rounded-lg"
              >
                <Activity className="w-4 h-4 text-green-500" />
                <span className="text-gray-900 dark:text-gray-100">{domain}</span>
              </div>
            ))}
          </div>
        </div>
      </div>

      {/* Quick Actions */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
          Quick Actions
        </h3>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          <a
            href="/muse/patterns"
            className="flex flex-col items-center gap-2 p-3 bg-blue-50 dark:bg-blue-900/20 rounded-lg hover:bg-blue-100 dark:hover:bg-blue-900/30 transition-colors"
          >
            <Lightbulb className="w-5 h-5 text-blue-600 dark:text-blue-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Patterns</span>
          </a>
          <a
            href="/muse/instincts"
            className="flex flex-col items-center gap-2 p-3 bg-purple-50 dark:bg-purple-900/20 rounded-lg hover:bg-purple-100 dark:hover:bg-purple-900/30 transition-colors"
          >
            <Brain className="w-5 h-5 text-purple-600 dark:text-purple-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Instincts</span>
          </a>
          <a
            href="/muse/suggestions"
            className="flex flex-col items-center gap-2 p-3 bg-orange-50 dark:bg-orange-900/20 rounded-lg hover:bg-orange-100 dark:hover:bg-orange-900/30 transition-colors"
          >
            <Bell className="w-5 h-5 text-orange-600 dark:text-orange-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Suggestions</span>
          </a>
          <a
            href="/muse/search"
            className="flex flex-col items-center gap-2 p-3 bg-green-50 dark:bg-green-900/20 rounded-lg hover:bg-green-100 dark:hover:bg-green-900/30 transition-colors"
          >
            <TrendingUp className="w-5 h-5 text-green-600 dark:text-green-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Search</span>
          </a>
        </div>
      </div>
    </div>
  );
}
```

**Step 4: 커밋**

```bash
git add GIDO/web/src/pages/MuseDashboard.tsx
git add GIDO/web/src/components/muse/
git commit -m "feat(muse): add MUSE dashboard page

- MuseStatCard component with icon, value, change
- AcceptanceRateChart with PieChart visualization
- Main dashboard with stats grid, charts, quick actions
- Auto-refresh every 30 seconds"
```

---

## Task 3: Patterns 페이지

**Files:**
- Create: `GIDO/web/src/pages/MusePatterns.tsx`
- Create: `GIDO/web/src/components/muse/PatternCard.tsx`

**Step 1: PatternCard 컴포넌트**

```typescript
// web/src/components/muse/PatternCard.tsx

import { Pattern } from '../../api/muse';
import { Lightbulb, TrendingUp } from 'lucide-react';

interface PatternCardProps {
  pattern: Pattern;
}

export function PatternCard({ pattern }: PatternCardProps) {
  const confidenceColor = pattern.confidence >= 0.8
    ? 'bg-green-500'
    : pattern.confidence >= 0.6
    ? 'bg-yellow-500'
    : 'bg-red-500';

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between mb-2">
        <div className="flex items-center gap-2">
          <Lightbulb className="w-5 h-5 text-yellow-500" />
          <span className="font-mono text-sm text-gray-500">{pattern.id}</span>
        </div>
        <div className="flex items-center gap-2">
          <span className={`px-2 py-1 rounded text-xs text-white ${confidenceColor}`}>
            {(pattern.confidence * 100).toFixed(0)}%
          </span>
        </div>
      </div>

      <p className="text-gray-900 dark:text-gray-100 mb-3">{pattern.pattern}</p>

      <div className="flex items-center justify-between text-sm">
        <div className="flex items-center gap-1 text-gray-500">
          <TrendingUp className="w-4 h-4" />
          <span>Seen {pattern.count} times</span>
        </div>
        <span className="px-2 py-1 bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded text-xs">
          {pattern.domain}
        </span>
      </div>

      <p className="text-xs text-gray-400 mt-2">
        {new Date(pattern.created_at).toLocaleDateString()}
      </p>
    </div>
  );
}
```

**Step 2: Patterns 페이지**

```typescript
// web/src/pages/MusePatterns.tsx

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { getPatterns, museKeys } from '../api/muse';
import { PatternCard } from '../components/muse/PatternCard';
import { Filter, Search } from 'lucide-react';

const DOMAINS = [
  'code-style', 'testing', 'git', 'debugging',
  'file-org', 'tooling', 'gido-rules'
];

export function MusePatterns() {
  const [selectedDomain, setSelectedDomain] = useState<string | undefined>();
  const [minConfidence, setMinConfidence] = useState(0);

  const { data: patterns, isLoading } = useQuery({
    queryKey: museKeys.patterns({ domain: selectedDomain, min_confidence: minConfidence }),
    queryFn: () => getPatterns({ domain: selectedDomain, min_confidence: minConfidence }),
  });

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          Detected Patterns
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Patterns automatically discovered from your coding behavior
        </p>
      </div>

      {/* Filters */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex flex-wrap items-center gap-4">
          <div className="flex items-center gap-2">
            <Filter className="w-4 h-4 text-gray-500" />
            <span className="text-sm font-medium text-gray-900 dark:text-gray-100">
              Filters:
            </span>
          </div>

          <select
            value={selectedDomain || ''}
            onChange={(e) => setSelectedDomain(e.target.value || undefined)}
            className="px-3 py-1.5 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 text-sm"
          >
            <option value="">All Domains</option>
            {DOMAINS.map((domain) => (
              <option key={domain} value={domain}>{domain}</option>
            ))}
          </select>

          <div className="flex items-center gap-2">
            <label className="text-sm text-gray-600 dark:text-gray-400">
              Min Confidence: {(minConfidence * 100).toFixed(0)}%
            </label>
            <input
              type="range"
              min="0"
              max="1"
              step="0.1"
              value={minConfidence}
              onChange={(e) => setMinConfidence(parseFloat(e.target.value))}
              className="w-24"
            />
          </div>
        </div>
      </div>

      {/* Patterns Grid */}
      {isLoading ? (
        <div className="flex justify-center py-8">
          <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {patterns?.map((pattern) => (
            <PatternCard key={pattern.id} pattern={pattern} />
          ))}
        </div>
      )}

      {!isLoading && patterns?.length === 0 && (
        <div className="text-center py-12">
          <Search className="w-12 h-12 text-gray-400 mx-auto mb-4" />
          <p className="text-gray-600 dark:text-gray-400">
            No patterns found matching your filters
          </p>
        </div>
      )}
    </div>
  );
}
```

**Step 3: 커밋**

```bash
git add GIDO/web/src/pages/MusePatterns.tsx
git add GIDO/web/src/components/muse/PatternCard.tsx
git commit -m "feat(muse): add patterns page

- PatternCard with confidence badge
- Domain and confidence filters
- Responsive grid layout
- Empty state with icon"
```

---

## Task 4: Instincts 페이지

**Files:**
- Create: `GIDO/web/src/pages/MuseInstincts.tsx`
- Create: `GIDO/web/src/components/muse/InstinctCard.tsx`

**Step 1: InstinctCard 컴포넌트**

```typescript
// web/src/components/muse/InstinctCard.tsx

import { Instinct } from '../../api/muse';
import { Brain, Zap, UserCheck } from 'lucide-react';

interface InstinctCardProps {
  instinct: Instinct;
}

export function InstinctCard({ instinct }: InstinctCardProps) {
  const confidenceWidth = instinct.confidence * 100;

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between mb-3">
        <div className="flex items-center gap-2">
          <Brain className="w-5 h-5 text-purple-500" />
          <span className="font-mono text-sm text-gray-500">{instinct.id}</span>
        </div>
        <div className="flex items-center gap-1">
          {instinct.source === 'manual' ? (
            <UserCheck className="w-4 h-4 text-blue-500" title="Manual" />
          ) : (
            <Zap className="w-4 h-4 text-yellow-500" title="Auto-discovered" />
          )}
        </div>
      </div>

      <div className="mb-3">
        <p className="text-sm text-gray-500 mb-1">Trigger</p>
        <p className="text-gray-900 dark:text-gray-100">{instinct.trigger}</p>
      </div>

      <div className="mb-3">
        <p className="text-sm text-gray-500 mb-1">Action</p>
        <p className="text-gray-900 dark:text-gray-100">{instinct.action}</p>
      </div>

      {instinct.evidence && (
        <div className="mb-3 p-2 bg-gray-50 dark:bg-gray-700 rounded text-sm">
          <p className="text-gray-600 dark:text-gray-400">{instinct.evidence}</p>
        </div>
      )}

      <div className="space-y-2">
        <div className="flex items-center justify-between text-sm">
          <span className="text-gray-500">Confidence</span>
          <span className="font-medium">{(instinct.confidence * 100).toFixed(0)}%</span>
        </div>
        <div className="h-2 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden">
          <div
            className="h-full bg-purple-500 transition-all"
            style={{ width: `${confidenceWidth}%` }}
          />
        </div>
      </div>

      <div className="mt-3 flex items-center justify-between">
        <span className="px-2 py-1 bg-purple-100 dark:bg-purple-900/30 text-purple-700 dark:text-purple-300 rounded text-xs">
          {instinct.domain}
        </span>
        <span className="text-xs text-gray-400">
          {new Date(instinct.created_at).toLocaleDateString()}
        </span>
      </div>
    </div>
  );
}
```

**Step 2: Instincts 페이지 (export/import 포함)**

```typescript
// web/src/pages/MuseInstincts.tsx

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getInstincts, exportInstincts, importInstincts, museKeys } from '../api/muse';
import { InstinctCard } from '../components/muse/InstinctCard';
import { Download, Upload, Brain, Sparkles } from 'lucide-react';

const DOMAINS = [
  'code-style', 'testing', 'git', 'debugging',
  'file-org', 'tooling', 'gido-rules'
];

export function MuseInstincts() {
  const [selectedDomain, setSelectedDomain] = useState<string | undefined>();
  const queryClient = useQueryClient();

  const { data: instincts, isLoading } = useQuery({
    queryKey: museKeys.instincts({ domain: selectedDomain }),
    queryFn: () => getInstincts({ domain: selectedDomain }),
  });

  const exportMutation = useMutation({
    mutationFn: exportInstincts,
    onSuccess: (blob) => {
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `instincts-${new Date().toISOString().split('T')[0]}.tar.gz`;
      a.click();
      URL.revokeObjectURL(url);
    },
  });

  const importMutation = useMutation({
    mutationFn: importInstincts,
    onSuccess: (data) => {
      alert(`Imported ${data.imported} instincts`);
      queryClient.invalidateQueries({ queryKey: museKeys.instincts() });
    },
  });

  const handleImport = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) {
      importMutation.mutate(file);
    }
  };

  const handleEvolve = (domain: string) => {
    // Evolution 기능은 별도 페이지로 구현
    alert(`Evolution for ${domain} - coming soon!`);
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
            Learned Instincts
          </h1>
          <p className="text-gray-600 dark:text-gray-400 mt-1">
            Automatic behaviors learned from your patterns
          </p>
        </div>

        <div className="flex items-center gap-2">
          <label className="flex items-center gap-2 px-4 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 transition-colors cursor-pointer">
            <Upload className="w-4 h-4" />
            <span>Import</span>
            <input
              type="file"
              accept=".tar.gz,.json"
              onChange={handleImport}
              className="hidden"
            />
          </label>

          <button
            onClick={() => exportMutation.mutate()}
            disabled={exportMutation.isPending}
            className="flex items-center gap-2 px-4 py-2 bg-gray-600 text-white rounded-lg hover:bg-gray-700 transition-colors disabled:opacity-50"
          >
            <Download className="w-4 h-4" />
            <span>Export</span>
          </button>
        </div>
      </div>

      {/* Domain Filter */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => setSelectedDomain(undefined)}
            className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${
              !selectedDomain
                ? 'bg-purple-600 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
            }`}
          >
            All Domains
          </button>
          {DOMAINS.map((domain) => (
            <button
              key={domain}
              onClick={() => setSelectedDomain(domain)}
              className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${
                selectedDomain === domain
                  ? 'bg-purple-600 text-white'
                  : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
              }`}
            >
              {domain}
            </button>
          ))}
        </div>
      </div>

      {/* Evolution Section */}
      {selectedDomain && (
        <div className="bg-gradient-to-r from-purple-50 to-blue-50 dark:from-purple-900/20 dark:to-blue-900/20 rounded-lg p-4 border border-purple-200 dark:border-purple-800">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <Sparkles className="w-5 h-5 text-purple-600" />
              <div>
                <p className="font-medium text-gray-900 dark:text-gray-100">
                  Evolve {selectedDomain} domain
                </p>
                <p className="text-sm text-gray-600 dark:text-gray-400">
                  Generate capabilities from {selectedDomain} instincts
                </p>
              </div>
            </div>
            <button
              onClick={() => handleEvolve(selectedDomain)}
              className="px-4 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 transition-colors"
            >
              Evolve
            </button>
          </div>
        </div>
      )}

      {/* Instincts Grid */}
      {isLoading ? (
        <div className="flex justify-center py-8">
          <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-purple-600"></div>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {instincts?.map((instinct) => (
            <InstinctCard key={instinct.id} instinct={instinct} />
          ))}
        </div>
      )}
    </div>
  );
}
```

**Step 3: 커밋**

```bash
git add GIDO/web/src/pages/MuseInstincts.tsx
git add GIDO/web/src/components/muse/InstinctCard.tsx
git commit -m "feat(muse): add instincts page

- InstinctCard with trigger/action display
- Domain filter with evolution button
- Export/Import functionality
- Confidence visualization"
```

---

## Task 5: Search 페이지

**Files:**
- Create: `GIDO/web/src/pages/MuseSearch.tsx`
- Create: `GIDO/web/src/components/muse/ContextItemCard.tsx`

**Step 1: ContextItemCard 컴포넌트**

```typescript
// web/src/components/muse/ContextItemCard.tsx

import { ContextItem } from '../../api/muse';
import { FileText, Tag, CheckCircle } from 'lucide-react';

interface ContextItemCardProps {
  item: ContextItem;
}

export function ContextItemCard({ item }: ContextItemCardProps) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between mb-2">
        <div className="flex items-center gap-2">
          <FileText className="w-4 h-4 text-gray-500" />
          <span className="font-mono text-sm text-gray-500">{item.id}</span>
        </div>
        <div className="flex items-center gap-2">
          {item.metadata.validated && (
            <CheckCircle className="w-4 h-4 text-green-500" title="Validated" />
          )}
          <span className="px-2 py-1 bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded text-xs">
            {item.layer}
          </span>
        </div>
      </div>

      <p className="text-gray-900 dark:text-gray-100 mb-3 line-clamp-3">
        {item.content}
      </p>

      <div className="flex items-center justify-between text-sm">
        <div className="flex items-center gap-1 text-gray-500">
          <span>Confidence:</span>
          <span className="font-medium">{(item.confidence * 100).toFixed(0)}%</span>
        </div>
        <span className="text-xs text-gray-400">
          {item.metadata.itemType}
        </span>
      </div>

      {item.tags.length > 0 && (
        <div className="mt-2 flex items-center gap-1 flex-wrap">
          <Tag className="w-3 h-3 text-gray-400" />
          {item.tags.slice(0, 3).map((tag) => (
            <span
              key={tag}
              className="px-2 py-0.5 bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400 rounded text-xs"
            >
              {tag}
            </span>
          ))}
        </div>
      )}

      <p className="text-xs text-gray-400 mt-2 truncate">
        {item.source}
      </p>
    </div>
  );
}
```

**Step 2: Search 페이지**

```typescript
// web/src/pages/MuseSearch.tsx

import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { searchContext, museKeys } from '../api/muse';
import { ContextItemCard } from '../components/muse/ContextItemCard';
import { Search as SearchIcon, Filter, Clock } from 'lucide-react';

const LAYERS = [
  'file_structure', 'code_patterns', 'project_rules',
  'test_patterns', 'error_learnings', 'runtime_context'
];

export function MuseSearch() {
  const [query, setQuery] = useState('');
  const [selectedLayers, setSelectedLayers] = useState<string[]>([]);
  const [searched, setSearched] = useState(false);

  const { data: results, isLoading, refetch } = useQuery({
    queryKey: museKeys.context(query, { layers: selectedLayers, limit: 20 }),
    queryFn: () => searchContext(query, { layers: selectedLayers, limit: 20 }),
    enabled: searched && query.length > 0,
  });

  const handleSearch = () => {
    setSearched(true);
    refetch();
  };

  const toggleLayer = (layer: string) => {
    setSelectedLayers(prev =>
      prev.includes(layer)
        ? prev.filter(l => l !== layer)
        : [...prev, layer]
    );
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          Context Search
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Search through MUSE's 6-layer context model
        </p>
      </div>

      {/* Search Input */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex gap-3">
          <div className="flex-1 relative">
            <SearchIcon className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && handleSearch()}
              placeholder="Search for patterns, rules, errors, memories..."
              className="w-full pl-10 pr-4 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
            />
          </div>
          <button
            onClick={handleSearch}
            disabled={query.length === 0}
            className="px-6 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            Search
          </button>
        </div>

        {/* Layer Filters */}
        <div className="mt-4">
          <div className="flex items-center gap-2 mb-2">
            <Filter className="w-4 h-4 text-gray-500" />
            <span className="text-sm font-medium text-gray-900 dark:text-gray-100">
              Filter by Layers:
            </span>
          </div>
          <div className="flex flex-wrap gap-2">
            {LAYERS.map((layer) => (
              <button
                key={layer}
                onClick={() => toggleLayer(layer)}
                className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${
                  selectedLayers.includes(layer)
                    ? 'bg-blue-600 text-white'
                    : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
                }`}
              >
                {layer.replace('_', ' ')}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* Results */}
      {searched && (
        <>
          {results && (
            <div className="flex items-center justify-between text-sm text-gray-600 dark:text-gray-400">
              <p>
                Found <span className="font-medium">{results.total_found}</span> results
                in <span className="font-medium">{results.search_time_ms}ms</span>
              </p>
              <div className="flex items-center gap-1">
                <Clock className="w-4 h-4" />
                <span>
                  Layers: {results.layers_queried.join(', ')}
                </span>
              </div>
            </div>
          )}

          {isLoading ? (
            <div className="flex justify-center py-8">
              <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
            </div>
          ) : (
            <div className="grid grid-cols-1 gap-4">
              {results?.items.map((item) => (
                <ContextItemCard key={item.id} item={item} />
              ))}
            </div>
          )}

          {!isLoading && results?.items.length === 0 && (
            <div className="text-center py-12">
              <SearchIcon className="w-12 h-12 text-gray-400 mx-auto mb-4" />
              <p className="text-gray-600 dark:text-gray-400">
                No results found for "{query}"
              </p>
            </div>
          )}
        </>
      )}
    </div>
  );
}
```

**Step 3: 커밋**

```bash
git add GIDO/web/src/pages/MuseSearch.tsx
git add GIDO/web/src/components/muse/ContextItemCard.tsx
git commit -m "feat(muse): add context search page

- ContextItemCard with layer badge and validation status
- Layer-based filtering (6 layers)
- Search timing display
- Empty state handling"
```

---

## Task 6: Memory 페이지

**Files:**
- Create: `GIDO/web/src/pages/MuseMemory.tsx`
- Create: `GIDO/web/src/components/muse/SessionCard.tsx`

**Step 1: SessionCard 컴포넌트**

```typescript
// web/src/components/muse/SessionCard.tsx

import { SessionSummary } from '../../api/muse';
import { Calendar, CheckCircle, BookOpen } from 'lucide-react';

interface SessionCardProps {
  session: SessionSummary;
}

export function SessionCard({ session }: SessionCardProps) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-center gap-2 mb-3">
        <Calendar className="w-4 h-4 text-gray-500" />
        <span className="font-medium text-gray-900 dark:text-gray-100">
          {new Date(session.date).toLocaleDateString('ko-KR', {
            year: 'numeric',
            month: 'long',
            day: 'numeric',
          })}
        </span>
      </div>

      {session.tasks.length > 0 && (
        <div className="mb-2">
          <div className="flex items-center gap-1 text-sm text-gray-600 dark:text-gray-400 mb-1">
            <CheckCircle className="w-3 h-3" />
            <span>Tasks</span>
          </div>
          <ul className="text-sm text-gray-700 dark:text-gray-300 list-disc list-inside">
            {session.tasks.map((task, i) => (
              <li key={i}>{task}</li>
            ))}
          </ul>
        </div>
      )}

      {session.problems_solved.length > 0 && (
        <div className="mb-2">
          <div className="flex items-center gap-1 text-sm text-green-600 dark:text-green-400 mb-1">
            <CheckCircle className="w-3 h-3" />
            <span>Problems Solved</span>
          </div>
          <ul className="text-sm text-gray-700 dark:text-gray-300 list-disc list-inside">
            {session.problems_solved.map((problem, i) => (
              <li key={i}>{problem}</li>
            ))}
          </ul>
        </div>
      )}

      {session.learnings.length > 0 && (
        <div>
          <div className="flex items-center gap-1 text-sm text-blue-600 dark:text-blue-400 mb-1">
            <BookOpen className="w-3 h-3" />
            <span>Learnings</span>
          </div>
          <ul className="text-sm text-gray-700 dark:text-gray-300 list-disc list-inside">
            {session.learnings.map((learning, i) => (
              <li key={i}>{learning}</li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
```

**Step 2: Memory 페이지**

```typescript
// web/src/pages/MuseMemory.tsx

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getMemoryContent, updateMemoryContent, getMemorySummary, museKeys } from '../api/muse';
import { MarkdownRenderer } from '../components/common/MarkdownRenderer';
import { Brain, Save, FileText, Heartbeat } from 'lucide-react';

type MemoryType = 'soul' | 'memory' | 'heartbeat';

export function MuseMemory() {
  const [activeTab, setActiveTab] = useState<MemoryType>('memory');
  const [editing, setEditing] = useState(false);
  const [content, setContent] = useState('');
  const queryClient = useQueryClient();

  const { data: summary } = useQuery({
    queryKey: museKeys.memory,
    queryFn: getMemorySummary,
  });

  const { data: markdown, refetch } = useQuery({
    queryKey: ['muse', 'markdown', activeTab],
    queryFn: () => getMemoryContent(activeTab),
    onSuccess: (data) => setContent(data),
  });

  const updateMutation = useMutation({
    mutationFn: (newContent: string) => updateMemoryContent(activeTab, newContent),
    onSuccess: () => {
      setEditing(false);
      refetch();
    },
  });

  const handleSave = () => {
    updateMutation.mutate(content);
  };

  const tabs = [
    { id: 'memory' as const, label: 'Memory', icon: Brain },
    { id: 'soul' as const, label: 'Soul', icon: FileText },
    { id: 'heartbeat' as const, label: 'Heartbeat', icon: Heartbeat },
  ];

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          MUSE Memory
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Persistent memory across sessions
        </p>
      </div>

      {/* Stats */}
      {summary && (
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500">Total Sessions</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {summary.total_sessions}
            </p>
          </div>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500">Memory Size</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {(summary.memory_size / 1024).toFixed(1)} KB
            </p>
          </div>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500">Recent Sessions</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {summary.recent_sessions.length}
            </p>
          </div>
        </div>
      )}

      {/* Tabs */}
      <div className="bg-white dark:bg-gray-800 rounded-lg shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex border-b border-gray-200 dark:border-gray-700">
          {tabs.map((tab) => {
            const Icon = tab.icon;
            return (
              <button
                key={tab.id}
                onClick={() => {
                  setActiveTab(tab.id);
                  setEditing(false);
                }}
                className={`flex items-center gap-2 px-4 py-3 font-medium transition-colors ${
                  activeTab === tab.id
                    ? 'text-blue-600 border-b-2 border-blue-600'
                    : 'text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100'
                }`}
              >
                <Icon className="w-4 h-4" />
                {tab.label}
              </button>
            );
          })}
        </div>

        <div className="p-4">
          {activeTab === 'memory' && (
            <div>
              {editing ? (
                <div className="space-y-3">
                  <textarea
                    value={content}
                    onChange={(e) => setContent(e.target.value)}
                    className="w-full h-64 p-3 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 font-mono text-sm"
                  />
                  <div className="flex items-center gap-2">
                    <button
                      onClick={handleSave}
                      disabled={updateMutation.isPending}
                      className="flex items-center gap-2 px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-50"
                    >
                      <Save className="w-4 h-4" />
                      Save
                    </button>
                    <button
                      onClick={() => {
                        setEditing(false);
                        setContent(markdown || '');
                      }}
                      className="px-4 py-2 bg-gray-200 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-lg hover:bg-gray-300 dark:hover:bg-gray-600 transition-colors"
                    >
                      Cancel
                    </button>
                  </div>
                </div>
              ) : (
                <div>
                  <div className="flex justify-end mb-3">
                    <button
                      onClick={() => setEditing(true)}
                      className="px-3 py-1.5 text-sm bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-600 transition-colors"
                    >
                      Edit
                    </button>
                  </div>
                  <div className="prose dark:prose-invert max-w-none">
                    <MarkdownRenderer content={markdown || ''} />
                  </div>
                </div>
              )}
            </div>
          )}

          {activeTab === 'soul' && (
            <div className="prose dark:prose-invert max-w-none">
              <MarkdownRenderer content={markdown || ''} />
            </div>
          )}

          {activeTab === 'heartbeat' && (
            <div className="prose dark:prose-invert max-w-none">
              <MarkdownRenderer content={markdown || ''} />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
```

**Step 3: 커밋**

```bash
git add GIDO/web/src/pages/MuseMemory.tsx
git add GIDO/web/src/components/muse/SessionCard.tsx
git commit -m "feat(muse): add memory page

- SessionCard for session summaries
- Tabbed interface (Memory/Soul/Heartbeat)
- Edit functionality for MEMORY.md
- Session statistics display"
```

---

## Task 7: 기존 GIDO 웹에 라우팅 추가

**중요:** 이 Task는 새로운 파일을 만드는 것이 **아닙니다**. 기존 GIDO 웹의 `App.tsx`와 `Sidebar.tsx`에 MUSE 페이지를 **추가**하는 작업입니다.

### 기존 GIDO 웹 구조 확인

```typescript
// GIDO/web/src/App.tsx (기존 구조)
import { Dashboard, SpecList, SpecDetail, Constitution, /* ... */ } from './pages';

function AppRoutes() {
  return (
    <Routes>
      {/* 로그인 페이지 */}
      <Route path="/login" element={<Login />} />

      {/* 인증이 필요한 모든 페이지 */}
      <Route element={<ProtectedLayout />}>
        <Route path="/" element={<Dashboard />} />
        <Route path="/specs" element={<SpecList />} />
        {/* ... 기존 15개 페이지들 ... */}
        <Route path="/hada" element={<HadaReview />} />
      </Route>
    </Routes>
  );
}
```

```typescript
// GIDO/web/src/components/layout/Sidebar.tsx (기존 구조)
const navItems = [
  { to: '/', icon: LayoutDashboard, label: '대시보드' },
  { to: '/specs', icon: FileText, label: '스펙 목록' },
  { to: '/quality', icon: Wrench, label: '품질 도구' },
  // ... 기존 14개 메뉴 아이템들 ...
];
```

### Step 1: App.tsx에 MUSE 라우트 추가

```typescript
// GIDO/web/src/App.tsx (수정 - imports 추가)

// 기존 imports 유지
import { Dashboard } from './pages/Dashboard';
import { SpecList } from './pages/SpecList';
import { HadaReview } from './pages/HadaReview';
// ... 기존 imports ...

// ✅ MUSE 페이지 imports 추가 (기존 imports 다음에)
import { MuseDashboard } from './pages/MuseDashboard';
import { MusePatterns } from './pages/MusePatterns';
import { MuseInstincts } from './pages/MuseInstincts';
import { MuseSearch } from './pages/MuseSearch';
import { MuseMemory } from './pages/MuseMemory';

function AppRoutes() {
  return (
    <Routes>
      {/* 로그인 페이지 - 기존 그대로 */}
      <Route path="/login" element={<Login />} />

      {/* 인증이 필요한 모든 페이지 */}
      <Route element={<ProtectedLayout />}>
        {/* 기존 라우트들 - 그대로 유지 */}
        <Route path="/" element={<Dashboard />} />
        <Route path="/specs" element={<SpecList />} />
        {/* ... 기존 15개 페이지들 ... */}
        <Route path="/hada" element={<HadaReview />} />

        {/* ✅ MUSE 라우트 추가 (기존 라우트들 다음에) */}
        <Route path="/muse" element={<MuseDashboard />} />
        <Route path="/muse/patterns" element={<MusePatterns />} />
        <Route path="/muse/instincts" element={<MuseInstincts />} />
        <Route path="/muse/search" element={<MuseSearch />} />
        <Route path="/muse/memory" element={<MuseMemory />} />
      </Route>
    </Routes>
  );
}
```

### Step 2: Sidebar.tsx에 MUSE 메뉴 추가

```typescript
// GIDO/web/src/components/layout/Sidebar.tsx (수정)

// 기존 import 유지
import { LayoutDashboard, FileText, Scale, RefreshCw, /* ... */ } from 'lucide-react';

// ✅ MUSE 아이콘 import 추가
import { Brain, Lightbulb, Search, Database } from 'lucide-react';

const navItems = [
  // 기존 아이템들 - 그대로 유지
  { to: '/', icon: LayoutDashboard, label: '대시보드' },
  { to: '/specs', icon: FileText, label: '스펙 목록' },
  { to: '/quality', icon: Wrench, label: '품질 도구' },
  { to: '/hada', icon: Brain, label: 'HADA Review' },
  // ... 기존 아이템들 ...

  /* ✅ MUSE 메뉴 추가 (기존 navItems 배열 끝에 추가) */
  { to: '/muse', icon: Brain, label: 'MUSE' },
];
```

### Step 3: 커밋

```bash
git add GIDO/web/src/App.tsx
git add GIDO/web/src/components/layout/Sidebar.tsx
git commit -m "feat(web): add MUSE routes to existing GIDO web app

- Add MUSE page imports to App.tsx
- Add 5 MUSE routes to AppRoutes (within ProtectedLayout)
- Add MUSE menu item to Sidebar navItems
- Preserves all existing routes and menu items"
```

### 주의사항

1. **기존 routes 보존**: 기존 16개 페이지 라우트를 절대 삭제하거나 수정하지 마세요
2. **ProtectedLayout 사용**: MUSE 페이지도 인증이 필요하므로 ProtectedLayout 안에 추가
3. **메뉴 순서**: MUSE를 메뉴 마지막에 추가하거나, 테스트/품질 도구 근처에 배치
4. **스타일 일관성**: 기존 GIDO 페이지 스타일 (bg-white, border-gray-200 등) 유지

---

## Task 8: 테스트 및 빌드

**Files:**
- Create: `GIDO/web/src/components/muse/__tests__/`
- Update: `GIDO/web/package.json`

**Step 1: 컴포넌트 테스트**

```typescript
// web/src/components/muse/__tests__/MuseStatCard.test.tsx

import { describe, it, expect } from 'vitest';
import { render } from '@testing-library/react';
import { MuseStatCard } from '../MuseStatCard';
import { Database } from 'lucide-react';

describe('MuseStatCard', () => {
  it('renders stat card with value', () => {
    const { getByText } = render(
      <MuseStatCard
        icon={Database}
        label="Test Stat"
        value={123}
        color="blue"
      />
    );

    expect(getByText('Test Stat')).toBeInTheDocument();
    expect(getByText('123')).toBeInTheDocument();
  });

  it('displays change percentage', () => {
    const { getByText } = render(
      <MuseStatCard
        icon={Database}
        label="Test Stat"
        value={123}
        change={5.5}
        color="blue"
      />
    );

    expect(getByText('+5.5%')).toBeInTheDocument();
  });
});
```

**Step 2: 빌드 확인**

```bash
cd GIDO/web
npm run build
npm run lint
npm run type-check
```

**Step 3: 커밋**

```bash
git add GIDO/web/src/components/muse/__tests__/
git commit -m "test(muse): add component tests

- MuseStatCard unit tests
- Build verification
- Lint and type-check"
```

---

## 완료 체크리스트

- [x] Task 1: MUSE API 클라이언트 구현
- [x] Task 2: MUSE 대시보드 페이지
- [x] Task 3: Patterns 페이지
- [x] Task 4: Instincts 페이지
- [x] Task 5: Search 페이지
- [x] Task 6: Memory 페이지
- [x] Task 7: 라우팅 및 네비게이션
- [x] Task 8: 테스트 및 빌드

## 페이지 요약

| 페이지 | 경로 | 주요 기능 |
|-------|------|----------|
| **Dashboard** | `/muse` | 현황 통계, 수락률 차트, 빠른 작업 |
| **Patterns** | `/muse/patterns` | 패턴 목록, 도메인 필터, 신뢰도 필터 |
| **Instincts** | `/muse/patterns` | 본능 목록, Export/Import, 진화 |
| **Search** | `/muse/search` | 6계층 컨텍스트 검색, 레이어 필터 |
| **Memory** | `/muse/memory` | MEMORY.md 편집, 세션 요약 |

## REST API 엔드포인트

| Method | Endpoint | 설명 |
|--------|----------|------|
| GET | `/api/muse/status` | MUSE 상태 |
| GET | `/api/muse/patterns` | 패턴 목록 |
| GET | `/api/muse/instincts` | 본능 목록 |
| GET | `/api/muse/instincts/export` | 내보내기 |
| POST | `/api/muse/instincts/import` | 가져오기 |
| GET | `/api/muse/suggestions` | 제안 목록 |
| POST | `/api/muse/suggestions/:id/accept` | 제안 수락 |
| POST | `/api/muse/suggestions/:id/reject` | 제안 거부 |
| GET | `/api/muse/rules` | 규칙 목록 |
| POST | `/api/muse/rules` | 규칙 추가 |
| GET | `/api/muse/errors` | 에러 목록 |
| GET | `/api/muse/memory` | 메모리 요약 |
| GET | `/api/muse/markdown/:type` | Markdown 내용 |
| PUT | `/api/muse/markdown/:type` | Markdown 업데이트 |
| POST | `/api/muse/context/search` | 컨텍스트 검색 |
| GET | `/api/muse/domains` | 도메인 목록 |
| POST | `/api/muse/evolve/:domain` | 도메인 진화 |

## 다음 단계

**Phase 11: Claude Code 스킬 (2주)**
- Phase 8 완료 권장
- MCP + Context 시스템 활용

---

*Phase 10 Implementation Plan | Created: 2026-02-08 | Duration: 4 weeks*
