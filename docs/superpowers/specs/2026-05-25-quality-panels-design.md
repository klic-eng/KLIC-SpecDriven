# Quality & Compliance Panels 설계

**날짜:** 2026-05-25
**상태:** Approved
**범위:** Quality 페이지의 6개 탭 패널 분리 + 사이드바 3개 메뉴 추가 + 폴백 더미 제거
**목표:** Workflow Sub-Menu와 동일한 슬롯 패턴 적용, 백엔드 데이터 완전 연결, FALLBACK 더미 제거

---

## 1. 범위

### 구현 대상

| 영역 | 작업 |
|------|------|
| 6개 탭 패널 컴포넌트 분리 | `QualityOverviewPanel`, `CompliancePanel`, `SecurityPanel`, `GapAnalysisPanel`, `ImpactPanel`, `SyncStatusPanel` |
| 사이드바 메뉴 추가 | Gap, Impact, Sync 3개 (Analysis & Check 그룹) |
| 폴백 더미 제거 | `SPEC_DATA_FALLBACK`, `HEATMAP_DATA_FALLBACK`, `SYNC_ITEMS_FALLBACK`, `DEP_NODES/DEP_EDGES` |
| Compliance 탭 실 구현 | `useCompliance` 연결, checks/PII findings/deepfake risk 패널 |
| Impact 탭 spec 드롭다운 | `useSpecs({status:"approved"})` 옵션, 폴백 패턴으로 기본값 |
| Quality.tsx orphan 제거 | 544줄 dead code 삭제 |

### 범위 외

- `useCompliance`/`useImpact` 훅 자체 수정 — 이미 정상 동작
- 백엔드 API 변경 — 기존 `/api/compliance`, `/api/impact/{id}` 등 그대로 사용
- WebAnalysis 페이지 — 별도 작업
- Compliance 스캔 mutation — `useCompliance`는 GET only, 자동 수집 가정 (YAGNI)
- `/api/copula/graph` 직접 통합 — ImpactPanel은 `useImpact`만 사용

---

## 2. 아키텍처

### 라우팅

기존 `/quality` 라우트 유지, `?tab=` 쿼리로 6개 탭 분기.

```
/quality                       → QualityOverviewPanel (default)
/quality?tab=compliance        → CompliancePanel
/quality?tab=security          → SecurityPanel
/quality?tab=gap-analysis      → GapAnalysisPanel
/quality?tab=impact            → ImpactPanel
/quality?tab=sync-status       → SyncStatusPanel
```

### 파일 구조

```
GIDO/web/src/
├── pages/
│   ├── Quality.tsx                              🗑️ 삭제 (orphan)
│   └── QualityCompliance.tsx                    수정: 탭 컨테이너만
└── components/quality/                          🆕
    └── panels/
        ├── QualityOverviewPanel.tsx             🆕
        ├── QualityOverviewPanel.test.tsx        🆕
        ├── CompliancePanel.tsx                  🆕
        ├── CompliancePanel.test.tsx             🆕
        ├── SecurityPanel.tsx                    🆕
        ├── SecurityPanel.test.tsx               🆕
        ├── GapAnalysisPanel.tsx                 🆕
        ├── GapAnalysisPanel.test.tsx            🆕
        ├── ImpactPanel.tsx                      🆕
        ├── ImpactPanel.test.tsx                 🆕
        ├── SyncStatusPanel.tsx                  🆕
        └── SyncStatusPanel.test.tsx             🆕

GIDO/web/src/components/layout/
└── Sidebar.tsx                                  수정: Gap/Impact/Sync 메뉴 추가
```

### 패널 공통 패턴

모든 패널이 **자체 데이터 페치** (Workflow panels와 동일 철학). `QualityCompliance.tsx`는 props 전달 없이 탭 라우팅만 담당.

---

## 3. 컴포넌트 상세

### QualityCompliance.tsx (탭 컨테이너)

```tsx
import { useSearchParams } from "react-router-dom";
import { Tabs, TabsList, TabsTrigger, TabsContent } from "@/components/ui/tabs";
import { QualityOverviewPanel } from "@/components/quality/panels/QualityOverviewPanel";
import { CompliancePanel }       from "@/components/quality/panels/CompliancePanel";
import { SecurityPanel }         from "@/components/quality/panels/SecurityPanel";
import { GapAnalysisPanel }      from "@/components/quality/panels/GapAnalysisPanel";
import { ImpactPanel }           from "@/components/quality/panels/ImpactPanel";
import { SyncStatusPanel }       from "@/components/quality/panels/SyncStatusPanel";

const TAB_ITEMS = [
  { id: "quality",       label: "품질",      icon: ShieldCheck },
  { id: "compliance",    label: "컴플라이언스", icon: Scale },
  { id: "security",      label: "보안",      icon: Shield },
  { id: "gap-analysis",  label: "갭 분석",    icon: GitCompare },
  { id: "impact",        label: "영향 분석",  icon: Network },
  { id: "sync-status",   label: "동기화",     icon: RefreshCw },
];

export default function QualityCompliance() {
  const [searchParams, setSearchParams] = useSearchParams();
  const activeTab = searchParams.get("tab") ?? "quality";

  return (
    <div data-testid="view-root" data-view="quality" className="p-6 space-y-4">
      <h1 className="text-2xl font-semibold">품질 및 컴플라이언스</h1>
      <Tabs value={activeTab} onValueChange={(v) =>
        setSearchParams(v === "quality" ? {} : { tab: v })
      }>
        <TabsList>...</TabsList>
        <TabsContent value="quality">      <QualityOverviewPanel /></TabsContent>
        <TabsContent value="compliance">   <CompliancePanel /></TabsContent>
        <TabsContent value="security">     <SecurityPanel /></TabsContent>
        <TabsContent value="gap-analysis"> <GapAnalysisPanel /></TabsContent>
        <TabsContent value="impact">       <ImpactPanel /></TabsContent>
        <TabsContent value="sync-status">  <SyncStatusPanel /></TabsContent>
      </Tabs>
    </div>
  );
}
```

페이지 상단의 KPI 처리 (B-2 Essential, 2026-05-25 revision):
- **`QualityCompliance.tsx` 페이지 상단에 4개 Essential KPI 고정 노출** (`전체 요구사항`, `테스트 통과율`, `컴플라이언스`, `품질 게이트`) — 모든 탭에서 의사결정 컨텍스트 유지.
- 페이지가 `useQualityDashboard()` 직접 호출하여 데이터 페치.
- `QualityOverviewPanel`은 보조 KPI 2개 (`커버됨`, `드리프트 점수`) 만 Quality 탭에서 상세 컨텍스트로 표시 (중복 방지).
- 근거: Workflow 페이지의 `RightSidebar` 패턴과 일관성, Compliance/Security 검토 시 전체 분모/통과율 컨텍스트가 의사결정 품질 향상.

### QualityOverviewPanel

| 영역 | 내용 |
|------|------|
| 데이터 | `useQualityDashboard()`, `useQualityByCategory()`, `useSpecs()` |
| KPI 6개 | 전체 요구사항 · 커버됨 · 통과율 · 컴플라이언스 · 품질 게이트 · 드리프트 |
| 도넛 3개 | 상태별 · 우선순위별 · 카테고리별 |
| 스펙 테이블 | `specsResponse.specs` 전체 (FALLBACK 제거) |
| Empty State | "표시할 스펙이 없습니다 · [스펙 목록 →]" |

### CompliancePanel (가장 큰 갭 — 신규 구현)

| 영역 | 내용 |
|------|------|
| 데이터 | `useCompliance()` → `/api/compliance` |
| 헤더 KPI | `overall_score` 큰 숫자 + 색상 분기 (≥80 녹색, ≥60 노랑, <60 빨강) |
| 체크 리스트 | `checks[]` 각 항목: name + description + 상태 뱃지(pass/warning/fail) |
| PII Findings 테이블 | `pii_findings[]`: file, line, type, severity — 페이징 |
| Deepfake Risk 카드 | `deepfake_risk`: level + score + factors 리스트 |
| 가이던스 | "K-LAW_024 (PII 금지) · K-LAW_020 (딥페이크 표시)" |
| API 실패 | "컴플라이언스 데이터를 가져올 수 없습니다" |
| 빈 응답 | "K-LAW 컴플라이언스 데이터가 없습니다 · 백엔드에서 자동 수집됩니다" (버튼 없음) |

### SecurityPanel (강화)

| 영역 | 내용 |
|------|------|
| 데이터 | `useQualityDashboard()` + `useCompliance()` |
| KPI 3개 | 결함률 · 위반 항목 · 품질 점수 (기존 유지) |
| PII Findings 상위 5개 | `pii_findings.slice(0, 5)` |
| 전체 보기 링크 | `<Link to="/quality?tab=compliance">전체 보기 →</Link>` |
| 가이던스 | "OWASP Top 10 검토 · K-SEC-001 시크릿 금지" |
| 빈 응답 | "보안 이슈가 없습니다 ✓" |

### GapAnalysisPanel

| 영역 | 내용 |
|------|------|
| 데이터 | `useGap()` → `/api/gap` |
| KPI 3개 | 전체 갭 · 커버리지율 (`overall_rate`) · 미구현 수 |
| HeatmapGrid | 기존 cells 생성 로직 유지, gapResponse 없으면 Empty State |
| 미커버 요구사항 테이블 | `specs.flatMap(s => s.missing_requirements.map(r => ({ spec: s.id, req: r })))` |
| Empty State | `overall_rate === 100` → "모든 요구사항이 커버되었습니다 ✓" |

### ImpactPanel (드롭다운 + dependent query)

| 영역 | 내용 |
|------|------|
| 데이터 | `useSpecs({status:"approved"})` + `useImpact(selectedSpecId)` |
| Spec 드롭다운 | 상단, approved specs 목록 |
| 기본값 | **폴백 패턴** (useEffect 불필요) |
| 영향 파일 테이블 | `affected_files[]`: path · change_type 뱃지 · lines_changed |
| Dependencies 리스트 | `dependencies[]`: from → to (imports/implements/extends/uses) |
| Mermaid 다이어그램 | `mermaid_diagram?.trim()` 검사 후 `<MermaidDiagram chart={...}/>` |
| 가이던스 | "변경 전 의존성 검토 권장" |
| approved spec 없음 | "approved 스펙이 없습니다 · [스펙 목록 →]" |
| spec 선택됨 but impact 없음 | "영향 분석 데이터 없음" |
| mermaid 빈 문자열 | "의존성 다이어그램 미생성" |

**ImpactPanel 폴백 패턴 (논리 검증 통과):**
```tsx
const [userPicked, setUserPicked] = useState<string | null>(null);
const { data: specsData } = useSpecs({ status: 'approved' });
const selectedSpecId = userPicked ?? specsData?.specs?.[0]?.id ?? '';
const { data: impact } = useImpact(selectedSpecId);
// useImpact는 enabled: !!selectedSpecId 로 가드됨
```

### SyncStatusPanel

| 영역 | 내용 |
|------|------|
| 데이터 | `useSync()` → `/api/sync` |
| KPI 4개 | 동기화율 (`status.rate`) · 구현됨 · 미구현 · orphan |
| SyncStatusTree | 기존 컴포넌트 그대로, FALLBACK 제거 |
| Empty State | `syncResponse === null` → "동기화 상태 데이터 없음" |

---

## 4. 데이터 흐름

```
QualityCompliance.tsx (탭 컨테이너 — 데이터 페치 없음)
  └── activeTab 라우팅
       │
       ├── QualityOverviewPanel
       │     ├── useQualityDashboard()        → /api/quality/dashboard
       │     ├── useQualityByCategory()       → /api/quality/by-category
       │     └── useSpecs()                   → /api/specs
       │
       ├── CompliancePanel
       │     └── useCompliance()              → /api/compliance
       │
       ├── SecurityPanel
       │     ├── useQualityDashboard()        → /api/quality/dashboard (캐시 공유)
       │     └── useCompliance()              → /api/compliance (캐시 공유)
       │
       ├── GapAnalysisPanel
       │     └── useGap()                     → /api/gap
       │
       ├── ImpactPanel
       │     ├── useSpecs({status:"approved"})→ /api/specs?status=approved
       │     └── useImpact(selectedSpecId)    → /api/impact/{id}  (enabled: !!specId)
       │
       └── SyncStatusPanel
             └── useSync()                    → /api/sync
```

**캐싱 효과:** 동일 queryKey 사용 시 자동 공유. SecurityPanel과 QualityOverviewPanel이 둘 다 `useQualityDashboard` 호출해도 백엔드 페치는 1회.

---

## 5. 에러 핸들링 & Empty State

| 패널 | API 실패 | 빈 응답 |
|------|---------|---------|
| QualityOverviewPanel | KPI 0, 도넛 0%, 테이블 Empty | "표시할 스펙이 없습니다 · [스펙 목록 →]" |
| CompliancePanel | "컴플라이언스 데이터를 가져올 수 없습니다" | "K-LAW 컴플라이언스 데이터가 없습니다 · 백엔드에서 자동 수집됩니다" |
| SecurityPanel | 3 KPI = 0, PII 섹션 숨김 | "보안 이슈가 없습니다 ✓" |
| GapAnalysisPanel | "갭 분석 데이터를 가져올 수 없습니다" | "모든 요구사항이 커버되었습니다 ✓" |
| ImpactPanel | 드롭다운 비활성, "분석 데이터 없음" | spec 없음 → "approved 스펙이 없습니다" / spec 있고 impact 없음 → "영향 분석 데이터 없음" |
| SyncStatusPanel | "동기화 데이터를 가져올 수 없습니다" | 트리 비표시, "동기화 상태 데이터 없음" |

**공통:** React Query 기본 3회 재시도, stale 데이터 유지, `isLoading` 시 스켈레톤.

---

## 6. 테스트

### 패널별 (Vitest + Testing Library)

```
panels/QualityOverviewPanel.test.tsx
  ✓ 데이터 로드 시 6 KPI 카드 렌더
  ✓ 도넛 3개 (상태/우선순위/카테고리) 렌더
  ✓ specs 비었을 때 Empty State 렌더

panels/CompliancePanel.test.tsx
  ✓ overall_score 색상 분기 (≥80/≥60/<60)
  ✓ checks pass/warning/fail 뱃지 렌더
  ✓ pii_findings 테이블 행 수 = findings.length
  ✓ deepfake_risk 카드 level 표시
  ✓ 응답 비었을 때 Empty State (버튼 없음)

panels/SecurityPanel.test.tsx
  ✓ 3 KPI 카드 (결함률/위반/품질)
  ✓ PII findings 상위 5개만 표시
  ✓ "전체 보기 →" 링크 = /quality?tab=compliance
  ✓ findings 비었을 때 "보안 이슈가 없습니다 ✓"

panels/GapAnalysisPanel.test.tsx
  ✓ KPI 3개 (전체 갭/커버리지율/미구현)
  ✓ HeatmapGrid 렌더 (gap data 있을 때)
  ✓ 미커버 요구사항 테이블 행 = sum(missing_requirements.length)
  ✓ overall_rate === 100 시 "모든 요구사항이 커버되었습니다 ✓"

panels/ImpactPanel.test.tsx
  ✓ 초기 드롭다운 기본값 = 첫 approved spec
  ✓ 드롭다운 변경 → useImpact 재호출
  ✓ affected_files 테이블 렌더
  ✓ dependencies 리스트 렌더
  ✓ mermaid_diagram 있을 때 MermaidDiagram 렌더
  ✓ mermaid_diagram 비었을 때 Empty State
  ✓ approved spec 없을 때 "approved 스펙이 없습니다"

panels/SyncStatusPanel.test.tsx
  ✓ KPI 4개 (동기화율/구현됨/미구현/orphan)
  ✓ SyncStatusTree 렌더
  ✓ 응답 없을 때 Empty State (FALLBACK 제거 검증)
```

### QualityCompliance.tsx (기존 테스트 수정)

```
QualityCompliance.test.tsx
  ✓ ?tab=quality      → QualityOverviewPanel 마운트
  ✓ ?tab=compliance   → CompliancePanel 마운트
  ✓ ?tab=security     → SecurityPanel 마운트
  ✓ ?tab=gap-analysis → GapAnalysisPanel 마운트
  ✓ ?tab=impact       → ImpactPanel 마운트
  ✓ ?tab=sync-status  → SyncStatusPanel 마운트
```

### Sidebar (기존 테스트 수정)

```
Sidebar.test.tsx
  ✓ Analysis & Check 그룹에 Gap, Impact, Sync 항목 노출
  ✓ /quality?tab=gap-analysis 접근 시 Gap 활성화
  ✓ /quality?tab=impact 접근 시 Impact 활성화
  ✓ /quality?tab=sync-status 접근 시 Sync 활성화
```

---

## 7. 구현 순서

1. `components/quality/panels/` 디렉토리 생성
2. `SyncStatusPanel` + 테스트 — 기존 코드 단순 분리, FALLBACK 제거 (가장 안전한 첫 단계)
3. `GapAnalysisPanel` + 테스트 — 기존 코드 분리, FALLBACK 제거
4. `QualityOverviewPanel` + 테스트 — 기존 quality 탭 + 상단 KPI 이동
5. `SecurityPanel` + 테스트 — 확장 (PII findings 추가)
6. `CompliancePanel` + 테스트 — **신규** (가장 큰 갭)
7. `ImpactPanel` + 테스트 — **신규** (드롭다운 + dependent query)
8. `QualityCompliance.tsx` 리팩토링 — 탭 컨테이너만 유지, 모든 FALLBACK 제거
9. `Sidebar.tsx` 수정 — Gap/Impact/Sync 항목 추가
10. `Quality.tsx` 삭제 (orphan)
11. E2E 검증 — 6개 탭 URL 직접 접근 + 사이드바 클릭

---

## 8. 사이드바 추가 항목

```tsx
// NAV_GROUPS의 "Analysis & Check" 그룹에 추가
{
  title: "Analysis & Check",
  items: [
    { to: "/web-analysis",            icon: BarChart3,   label: "Web" },
    { to: "/quality",                 icon: ShieldCheck, label: "Quality", end: true },
    { to: "/quality?tab=security",    icon: Shield,      label: "Security" },
    { to: "/quality?tab=compliance",  icon: Scale,       label: "Compliance" },
    { to: "/quality?tab=gap-analysis",icon: GitCompare,  label: "Gap" },        // 🆕
    { to: "/quality?tab=impact",      icon: Network,     label: "Impact" },     // 🆕
    { to: "/quality?tab=sync-status", icon: RefreshCw,   label: "Sync" },       // 🆕
    { to: "/workflow/gate-check",     icon: Gauge,       label: "Gate" },
  ],
}
```

`Sidebar.tsx`의 `isNavItemActive(item, location.pathname, location.search)` 함수가 이미 query string 매칭을 지원하므로 추가 로직 불필요.
