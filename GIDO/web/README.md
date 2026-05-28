# GIDO Web Dashboard

GIDO Web은 Rust CLI가 내장 서빙하는 React 대시보드입니다. 단독 SaaS가 아니라 `gido web start`로 현재 프로젝트의 `.gido/` 상태, 스펙, 품질, 엔진 데이터를 읽어 보여주는 로컬 운영 콘솔입니다.

## 기술 스택

| 영역 | 사용 기술 |
|------|-----------|
| UI | React 19, TypeScript, React Router 7 |
| 데이터 | TanStack Query, GIDO REST API |
| 스타일 | Tailwind CSS 4, CSS variables, Radix primitives |
| 시각화 | Recharts, Mermaid, ReactFlow, Cytoscape, react-force-graph-3d |
| 빌드/테스트 | Bun, Vite 8, Vitest, Testing Library |

## 개발 명령

```bash
cd GIDO/web
bun install
bun run test:run
bunx tsc --noEmit
bun run build
```

개발 서버가 필요하면:

```bash
bun run dev
```

실제 GIDO 서버에 반영하려면 Rust 바이너리를 다시 빌드하면 됩니다. Cargo build script가 필요한 경우 Vite 번들을 먼저 갱신합니다.

```bash
cd GIDO
cargo build
gido web stop
gido web start --background
```

`GIDO/build.rs`가 `web/src`, `web/public`, Vite 설정 변경을 감지해 `bun run build`를 실행하고, `GIDO/src/commands/web/mod.rs`가 `include_dir!("$CARGO_MANIFEST_DIR/web/dist")`로 정적 번들을 컴파일 시점에 포함합니다.

## 현재 라우트

| 경로 | 페이지 | 설명 |
|------|--------|------|
| `/`, `/dashboard` | Overview | KPI, 워크플로우, 최근 스펙, 엔진 상태 |
| `/specs`, `/specs/:id` | SpecManagement | 스펙 목록과 상세 진입 |
| `/workflow`, `/workflow/:stage` | Workflow | 9단계 파이프라인과 단계별 패널 |
| `/web-analysis` | WebAnalysis | IA, 화면, WCAG, 디자인 시스템, 이슈, 리포트 |
| `/quality` | QualityCompliance | 품질 내부 탭 컨테이너 |
| `/engines`, `/engines/:engine` | AiEngines | Sponte, MUSE, FDE 등 엔진 상태 |
| `/engines/copula`, `/copula` | CopulaGraph | Copula 지식 그래프 전용 화면 |
| `/projects`, `/projects/:id`, `/projects/:id/:tab` | Projects | 프로젝트 포트폴리오와 상세 |
| `/settings` | Settings | 시스템 상태와 환경 설정 |

V1 경로는 `src/redirects.ts`의 `V1_TO_V2` 매핑으로 V2 화면에 리다이렉트됩니다.

## 사이드바 IA

사이드바는 최상위 작업 영역만 노출합니다.

| 그룹 | 항목 |
|------|------|
| Core Workflow | Spec, Workflow, Code, Review |
| Analysis & Check | Web, Quality, Gate |
| AI Engines | Sponte, MUSE, Copula, FDE UI/UX |
| Management | Projects, Settings, System Status, Docs |

`컴플라이언스`, `보안`, `갭 분석`, `영향 분석`, `동기화`는 사이드바 항목이 아니라 `/quality` 페이지 내부 탭입니다. `/quality?tab=impact`처럼 직접 진입해도 사이드바에서는 `Quality`만 active가 됩니다.

## Quality 페이지

`QualityCompliance.tsx`가 다음 탭을 관리합니다.

| 탭 ID | 라벨 | 패널 |
|-------|------|------|
| `quality` | 품질 | `QualityOverviewPanel` |
| `compliance` | 컴플라이언스 | `CompliancePanel` |
| `security` | 보안 | `SecurityPanel` |
| `gap-analysis` | 갭 분석 | `GapAnalysisPanel` |
| `impact` | 영향 분석 | `ImpactPanel` |
| `sync-status` | 동기화 | `SyncStatusPanel` |

운영 규칙:

- 상단 `Sync` 버튼이 `/api/quality/sync`를 호출해 품질 대시보드와 카테고리 캐시를 갱신합니다.
- 대시보드/카테고리 쿼리는 자동 폴링하지 않습니다.
- 영향 분석은 전체 스펙을 대상으로 선택하며, approved 스펙이 없어도 동작합니다.
- 영향 분석 API는 서버 캐시를 사용하므로 같은 스펙을 반복 조회할 때 즉시 반환됩니다.

## API 훅 구조

| 훅 | API |
|----|-----|
| `useSpecs` | `/api/specs` |
| `useSpecMetrics` | `/api/specs/metrics` |
| `useWorkflowPipeline` | `/api/workflow/pipeline` |
| `useWorkflowTrigger` | `/api/workflow/trigger` |
| `useQualityDashboard` | `/api/quality/dashboard` |
| `useQualityByCategory` | `/api/quality/by-category` |
| `useQualitySync` | `/api/quality/sync` |
| `useImpact` | `/api/impact/{specId}` |
| `useWebAnalysis` | `/api/web-analysis/*` |

## 테스트 기준

좁은 변경은 관련 테스트를 먼저 실행합니다.

```bash
bun run test:run src/components/layout/Sidebar.test.tsx
bun run test:run src/pages/QualityCompliance.test.tsx
bun run test:run src/components/quality/panels/ImpactPanel.test.tsx
```

릴리스 전 최소 확인:

```bash
bunx tsc --noEmit
bun run test:run
bun run build
```

웹 번들이 Rust 서버에 포함되는지까지 확인할 때:

```bash
cd ..
cargo build
gido web start --background
```

## 문서 위치

- 루트 개요: `../../README.md`
- 웹 운영 문서: `../../docs/WEB_DASHBOARD.md`
- 라우트 마이그레이션: `../../docs/route-migration.md`
