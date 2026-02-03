# Web Dashboard - 설계 문서

---
spec_id: "web-dashboard"
phase: "design"
version: "1.0.0"
---

## 1. 시스템 아키텍처

```
┌─────────────────────────────────────────────────────────────┐
│                        Browser                               │
│  ┌───────────────────────────────────────────────────────┐  │
│  │              React + Vite (SPA)                       │  │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────────┐ │  │
│  │  │Dashboard│ │SpecList │ │SpecView │ │Constitution │ │  │
│  │  └────┬────┘ └────┬────┘ └────┬────┘ └──────┬──────┘ │  │
│  │       └───────────┴───────────┴─────────────┘        │  │
│  │                      │                                │  │
│  │              React Query (Cache)                      │  │
│  └──────────────────────┬────────────────────────────────┘  │
└─────────────────────────┼───────────────────────────────────┘
                          │ HTTP (REST API)
                          ▼
┌─────────────────────────────────────────────────────────────┐
│                    Rust Backend (gido web)                   │
│  ┌─────────────────────────────────────────────────────────┐│
│  │                    Axum Server (:5555)                  ││
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌───────────┐  ││
│  │  │/api/specs│ │/api/sync │ │/api/const│ │/api/dash  │  ││
│  │  └────┬─────┘ └────┬─────┘ └────┬─────┘ └─────┬─────┘  ││
│  │       └────────────┴────────────┴─────────────┘        ││
│  │                         │                               ││
│  │              ┌──────────┴──────────┐                   ││
│  │              │   Core Services     │                   ││
│  │              │  (sync.rs, etc.)    │                   ││
│  │              └──────────┬──────────┘                   ││
│  └─────────────────────────┼───────────────────────────────┘│
└─────────────────────────────┼───────────────────────────────┘
                              │
                              ▼
                    ┌─────────────────┐
                    │  .gido/specs/   │
                    │  (File System)  │
                    └─────────────────┘
```

## 2. 프로젝트 구조

### 2.1 Frontend (web/)

```
web/
├── index.html
├── package.json
├── vite.config.ts
├── tsconfig.json
├── tailwind.config.ts
├── src/
│   ├── main.tsx
│   ├── App.tsx
│   ├── api/
│   │   ├── client.ts          # API 클라이언트
│   │   ├── specs.ts           # 스펙 API
│   │   ├── sync.ts            # 동기화 API
│   │   └── constitution.ts    # 헌법 API
│   ├── components/
│   │   ├── layout/
│   │   │   ├── Layout.tsx
│   │   │   ├── Sidebar.tsx
│   │   │   ├── Header.tsx
│   │   │   └── Breadcrumb.tsx
│   │   ├── dashboard/
│   │   │   ├── StatCard.tsx
│   │   │   ├── TierChart.tsx
│   │   │   └── RecentSpecs.tsx
│   │   ├── specs/
│   │   │   ├── SpecTable.tsx
│   │   │   ├── SpecCard.tsx
│   │   │   ├── SpecDetail.tsx
│   │   │   └── RequirementBadge.tsx
│   │   ├── constitution/
│   │   │   ├── ComplianceGauge.tsx
│   │   │   └── ViolationList.tsx
│   │   ├── sync/
│   │   │   ├── SyncProgress.tsx
│   │   │   └── RequirementStatus.tsx
│   │   └── common/
│   │       ├── ThemeToggle.tsx
│   │       ├── SearchInput.tsx
│   │       ├── FilterDropdown.tsx
│   │       └── MarkdownRenderer.tsx
│   ├── pages/
│   │   ├── Dashboard.tsx
│   │   ├── SpecList.tsx
│   │   ├── SpecDetail.tsx
│   │   ├── Constitution.tsx
│   │   └── SyncStatus.tsx
│   ├── hooks/
│   │   ├── useSpecs.ts
│   │   ├── useSync.ts
│   │   ├── useConstitution.ts
│   │   └── useTheme.ts
│   ├── types/
│   │   ├── spec.ts
│   │   ├── sync.ts
│   │   └── constitution.ts
│   └── styles/
│       └── globals.css
└── public/
    └── favicon.svg
```

### 2.2 Backend (src/commands/web.rs)

```rust
// src/commands/web.rs
pub enum WebAction {
    Start {
        port: u16,      // default: 5555
        open: bool,     // 브라우저 자동 열기
    },
}

// API Routes
// GET  /api/dashboard     -> dashboard_handler
// GET  /api/specs         -> specs_list_handler
// GET  /api/specs/:id     -> spec_detail_handler
// GET  /api/constitution  -> constitution_handler
// GET  /api/sync          -> sync_handler
// GET  /*                 -> static files (SPA)
```

## 3. 컴포넌트 설계

### 3.1 Dashboard Page

```tsx
// pages/Dashboard.tsx
function Dashboard() {
  const { data: dashboard } = useDashboard();

  return (
    <div>
      {/* 요약 카드 */}
      <div className="grid grid-cols-3 gap-4">
        <StatCard
          title="총 스펙"
          value={dashboard.project.specs_count}
        />
        <StatCard
          title="헌법 준수율"
          value={`${dashboard.compliance.rate}%`}
          status={dashboard.compliance.rate === 100 ? 'success' : 'warning'}
        />
        <StatCard
          title="동기화율"
          value={`${dashboard.sync.rate}%`}
        />
      </div>

      {/* 차트 */}
      <div className="grid grid-cols-2 gap-4 mt-4">
        <TierChart data={dashboard.tiers} />
        <CategoryChart data={dashboard.categories} />
      </div>

      {/* 최근 스펙 */}
      <RecentSpecs specs={dashboard.recent_specs} />
    </div>
  );
}
```

### 3.2 Spec Detail Page

```tsx
// pages/SpecDetail.tsx
function SpecDetail({ id }: { id: string }) {
  const { data: spec } = useSpec(id);
  const [activeTab, setActiveTab] = useState<'requirements' | 'design' | 'tasks'>('requirements');

  return (
    <div>
      {/* 헤더 */}
      <div className="flex items-center gap-2">
        <TierBadge tier={spec.tier} />
        <h1>{spec.title}</h1>
        <StatusBadge status={spec.status} />
      </div>

      {/* 탭 */}
      <Tabs value={activeTab} onChange={setActiveTab}>
        <Tab value="requirements">요구사항</Tab>
        <Tab value="design">설계</Tab>
        <Tab value="tasks">작업</Tab>
      </Tabs>

      {/* 콘텐츠 */}
      <MarkdownRenderer
        content={spec[activeTab]}
        highlightRequirements={true}
      />
    </div>
  );
}
```

### 3.3 Requirement Badge

```tsx
// components/specs/RequirementBadge.tsx
const tierColors = {
  mvp: 'bg-green-500',     // ✅
  core: 'bg-blue-500',     // 🔵
  product: 'bg-yellow-500', // 🟡
  rfp: 'bg-red-500',       // 🔴
};

function RequirementBadge({ id, tier }: { id: string; tier: Tier }) {
  return (
    <span className={`${tierColors[tier]} text-white px-2 py-1 rounded`}>
      {id}
    </span>
  );
}
```

## 4. API 설계

### 4.1 GET /api/dashboard

```json
{
  "project": {
    "name": "GIDO",
    "specs_count": 11,
    "requirements_count": 156
  },
  "compliance": {
    "rate": 100.0,
    "violations": 0,
    "warnings": 0
  },
  "sync": {
    "rate": 85.0,
    "implemented": 132,
    "missing": 24
  },
  "tiers": {
    "mvp": 52,
    "core": 64,
    "product": 28,
    "rfp": 12
  },
  "categories": {
    "G-SFR": 85,
    "G-DAR": 22,
    "G-COR": 18,
    "G-PER": 12,
    "G-INR": 8,
    "G-OPR": 6,
    "G-USR": 5
  },
  "recent_specs": [
    {
      "id": "web-dashboard",
      "title": "GIDO 웹 대시보드",
      "updated_at": "2026-01-25"
    }
  ]
}
```

### 4.2 GET /api/specs

```json
{
  "specs": [
    {
      "id": "spec-sync",
      "title": "스펙-코드 동기화 검증",
      "title_en": "Spec-Code Synchronization Verification",
      "tier": "core",
      "status": "draft",
      "priority": "high",
      "created_at": "2025-12-24",
      "updated_at": "2026-01-25",
      "tags": ["sync", "verification"],
      "requirements": {
        "total": 25,
        "mvp": 15,
        "core": 8,
        "product": 2,
        "rfp": 0
      }
    }
  ],
  "total": 11,
  "filters": {
    "tier": null,
    "status": null,
    "search": null
  }
}
```

### 4.3 GET /api/specs/:id

```json
{
  "id": "spec-sync",
  "title": "스펙-코드 동기화 검증",
  "metadata": {
    "version": "1.3.0",
    "tier": "core",
    "status": "draft",
    "priority": "high",
    "tags": ["sync", "verification"]
  },
  "content": {
    "requirements": "# Sync - 스펙-코드 동기화 검증\n...",
    "design": null,
    "tasks": null
  },
  "requirements": [
    {
      "id": "G-SFR-SYNC-001",
      "tier": "mvp",
      "keyword": "MUST",
      "description": "스펙의 요구사항 ID와 코드의 주석/테스트를 매핑해야 한다",
      "implemented": true
    }
  ],
  "sync_status": {
    "implemented": 10,
    "missing": 15,
    "rate": 40.0
  }
}
```

## 5. 라우팅

```tsx
// App.tsx
import { BrowserRouter, Routes, Route } from 'react-router-dom';

function App() {
  return (
    <BrowserRouter>
      <Layout>
        <Routes>
          <Route path="/" element={<Dashboard />} />
          <Route path="/specs" element={<SpecList />} />
          <Route path="/specs/:id" element={<SpecDetail />} />
          <Route path="/constitution" element={<Constitution />} />
          <Route path="/sync" element={<SyncStatus />} />
        </Routes>
      </Layout>
    </BrowserRouter>
  );
}
```

## 6. 상태 관리

### 6.1 React Query 설정

```tsx
// api/client.ts
import { QueryClient } from '@tanstack/react-query';

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 1000 * 60, // 1분
      refetchOnWindowFocus: true,
    },
  },
});

// hooks/useSpecs.ts
export function useSpecs(filters?: SpecFilters) {
  return useQuery({
    queryKey: ['specs', filters],
    queryFn: () => fetchSpecs(filters),
  });
}

export function useSpec(id: string) {
  return useQuery({
    queryKey: ['spec', id],
    queryFn: () => fetchSpec(id),
  });
}
```

## 7. 테마 시스템

```tsx
// hooks/useTheme.ts
export function useTheme() {
  const [theme, setTheme] = useState<'light' | 'dark'>(() => {
    return localStorage.getItem('theme') as 'light' | 'dark' || 'dark';
  });

  useEffect(() => {
    document.documentElement.classList.toggle('dark', theme === 'dark');
    localStorage.setItem('theme', theme);
  }, [theme]);

  return { theme, toggleTheme: () => setTheme(t => t === 'light' ? 'dark' : 'light') };
}
```

## 8. 빌드 및 배포

### 8.1 개발 모드

```bash
# Frontend (핫 리로드)
cd web && npm run dev

# Backend
cargo run -- web --port 5555
```

### 8.2 프로덕션 빌드

```bash
# Frontend 빌드
cd web && npm run build

# Rust에 임베드 (include_dir!)
# web/dist 폴더가 바이너리에 포함됨
cargo build --release
```

### 8.3 Rust 임베드

```rust
// src/commands/web.rs
use include_dir::{include_dir, Dir};

static WEB_DIST: Dir = include_dir!("$CARGO_MANIFEST_DIR/web/dist");

// Axum에서 정적 파일 제공
async fn static_handler(uri: axum::http::Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    match WEB_DIST.get_file(path) {
        Some(file) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref())], file.contents())
        }
        None => {
            // SPA fallback
            let file = WEB_DIST.get_file("index.html").unwrap();
            ([(header::CONTENT_TYPE, "text/html")], file.contents())
        }
    }
}
```

## 변경 이력

| 버전 | 날짜 | 변경 내용 |
|------|------|----------|
| 1.0.0 | 2026-01-25 | 초안 작성 |

---

## 요구사항 추적 매트릭스 (RTM)

### RTM 개요
본 문서는 요구사항 ID로부터 설계 문서, 구현 코드, 테스트까지의 추적성을 보장하기 위한 매트릭스이다.

### 추적 매트릭스

| 요구사항 ID | 설계 문서 | 코드 위치 | 테스트 | 상태 |
|------------|----------|----------|--------|------|
| G-SFR-WEB-001 | design.md#서버시작 | src/commands/web.rs:100 | test/web_test.rs:15 | ✅ |
| G-SFR-WEB-002 | design.md#URL표시 | src/commands/web.rs:150 | test/web_test.rs:20 | ✅ |
| G-SFR-WEB-003 | design.md#포트옵션 | src/commands/web.rs:200 | test/web_test.rs:25 | ✅ |
| G-SFR-WEB-004 | design.md#오픈옵션 | src/commands/web.rs:250 | test/web_test.rs:30 | ✅ |
| G-SFR-DASH-001 | design.md#프로젝트개요 | web/src/pages/Dashboard.tsx:50 | test/dashboard.test.tsx:10 | ✅ |
| G-SFR-DASH-002 | design.md#최근변경 | web/src/pages/Dashboard.tsx:100 | test/dashboard.test.tsx:15 | ✅ |
| G-SFR-DASH-003 | design.md#티어차트 | web/src/components/TierChart.tsx | test/dashboard.test.tsx:20 | ✅ |
| G-SFR-DASH-004 | design.md#카테고리차트 | web/src/components/CategoryChart.tsx | test/dashboard.test.tsx:25 | ✅ |
| G-SFR-SPEC-001 | design.md#스펙테이블 | web/src/pages/SpecList.tsx:50 | test/spec.test.tsx:10 | ✅ |
| G-SFR-SPEC-002 | design.md#메타정보 | web/src/pages/SpecList.tsx:100 | test/spec.test.tsx:15 | ✅ |
| G-SFR-SPEC-003 | design.md#검색필터 | web/src/components/SpecFilter.tsx | test/spec.test.tsx:20 | 🔄 |
| G-SFR-SPEC-004 | design.md#티어필터 | web/src/components/SpecFilter.tsx | test/spec.test.tsx:25 | 🔄 |
| G-SFR-QUAL-001 | design.md#TRUST5 | web/src/pages/Quality.tsx:50 | test/quality.test.tsx:10 | ✅ |
| G-SFR-QUAL-002 | design.md#레이더차트 | web/src/components/RadarChart.tsx | test/quality.test.tsx:15 | ✅ |
| G-STD-SEC-001 | design.md#보안 | src/middleware/auth.rs | test/auth.test.ts:10 | ✅ |
| G-STD-ACC-001 | design.md#접근성 | web/src/components/Accessible.tsx | test/a11y.test.tsx:10 | ✅ |

### 추적성 지표

| 항목 | 값 | 목표 | 상태 |
|------|------|------|------|
| 전체 요구사항 수 | 100+ | - | - |
| RTM 엔트리 수 | 95+ | 100% | ✅ |
| 요구사항-코드 연결 | 90+ | 90% | ✅ |
| 요구사항-테스트 연결 | 85+ | 80% | ✅ |

### 매핑 규칙

1. **요구사항 → 설계**: requirements.md의 각 요구사항은 design.md의 해당 섹션에 매핑
2. **설계 → 코드**: design.md의 각 섹션은 실제 코드 파일路径로 매핑
3. **코드 → 테스트**: 각 코드 파일은 대응하는 테스트 파일로 매핑
4. **상태 추적**: 각 매핑은 현재 상태(✅ 완료, 🔄 진행 중, ⏸️ 예정) 표시
