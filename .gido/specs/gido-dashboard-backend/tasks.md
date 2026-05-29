# GIDO Dashboard Backend API — Tasks

## Phase 0: 기반 (Foundation) ✅

### T0-1: types.rs 신규 응답 타입 정의 ✅
- fulfills: G-STR-API-001, G-COR-CONST-002
- 파일: `GIDO/src/commands/web/types.rs`
- 작업:
  - `KpiResponse`, `KpiItem` 구조체
  - `SystemResourcesResponse` 구조체
  - `SpecMetricsResponse` 구조체
  - `WorkflowMetricsResponse`, `WorkflowPipelineResponse`, `WorkflowItemResponse`, `WorkflowTaskResponse` 구조체
  - `QualityDashboardResponse`, `QualityCategoryScore` 구조체
  - `EngineStatusResponse`, `EngineMetricsResponse`, `EngineConfig`, `EngineLogEntry`, `EngineLogsResponse` 구조체
  - `ProjectResponse`, `ProjectMetricsResponse`, `ProjectTimelineResponse` 구조체
- 테스트: serde 직렬화/역직렬화 테스트

### T0-2: sysinfo 크레이트 의존성 추가 ✅
- fulfills: G-SFR-SYS-001
- 파일: `GIDO/Cargo.toml`
- 작업: `sysinfo = "0.33"` 의존성 추가

### T0-3: mod.rs 라우트 등록 인프라 ✅
- fulfills: G-STR-API-002
- 파일: `GIDO/src/commands/web/mod.rs`
- 작업: 신규 핸들러 모듈 선언 및 라우트 그룹 생성

---

## Phase 1: 부트스트랩 API (MVP) — Dashboard + Spec 활성화 ✅

### T1-1: GET /api/kpi 핸들러 구현 ✅
- fulfills: G-SFR-KPI-001, G-SFR-KPI-002, G-PER-API-001
- 파일: `GIDO/src/commands/web/handlers/kpi.rs`
- 작업:
  - 기존 dashboard API에서 project 정보 수집
  - 기존 quality API에서 violation_count 수집
  - 기존 sync API에서 sync_rate 수집
  - 4개 KPI 계산: coverage, active_specs, sync_rate, violations
  - 데이터 누락 시 기본값 반환 (graceful degradation)
- 테스트: 정상 응답, 빈 스펙 디렉토리, 부분 데이터 누락

### T1-2: GET /api/system/resources 핸들러 구현 ✅
- fulfills: G-SFR-SYS-001, G-SFR-SYS-002, G-SER-API-001
- 파일: `GIDO/src/commands/web/handlers/system.rs`
- 작업:
  - sysinfo 크레이트로 CPU, 메모리 수집
  - 네트워크 throughput 계산
  - uptime, 응답 시간 추정
  - 민감 정보 필터링 (hostname, IP, 프로세스 목록 제외)
- 테스트: 응답 필드 검증, 민감 정보 미포함 확인

### T1-3: GET /api/specs/metrics 핸들러 구현 ✅
- fulfills: G-SFR-SPEC-001
- 파일: `GIDO/src/commands/web/handlers/spec_metrics.rs`
- 작업:
  - `.gido/specs/` 스캔
  - metadata.json 파싱하여 상태/티어별 카운트
  - compliance_rate, quality_score 계산
- 테스트: 정상 집계, 빈 디렉토리, 잘못된 metadata.json

### T1-4: 프론트엔드 부트스트랩 훅 3개 ✅
- fulfills: G-PER-API-002
- 파일: `GIDO/web/src/api/kpi.ts`, `system.ts`, `spec-metrics.ts`
- 파일: `GIDO/web/src/hooks/useKpiDashboard.ts`, `useSystemResources.ts`, `useSpecMetrics.ts`
- 작업:
  - API 클라이언트 함수 작성 (fetchApi 재사용)
  - TanStack Query 훅 작성 (refetchInterval: 60000)
  - TypeScript 타입 정의
- 테스트: 훅 렌더링 테스트, API 모킹 테스트

### T1-5: Overview.tsx MOCK → API 전환 ✅
- fulfills: AC-9
- 파일: `GIDO/web/src/pages/Overview.tsx`
- 작업:
  - `KPI_SPARKLINES` → `useKpiDashboard`
  - `PERFORMANCE_DATA` → `useSystemResources`
  - API 장애 시 기존 MOCK 데이터로 fallback
- 테스트: API 데이터 렌더링, fallback 동작

---

## Phase 2: Workflow + Quality API (Core) ✅

### T2-1: GET /api/workflow/metrics 핸들러 ✅
- fulfills: G-SFR-WF-001
- 파일: `GIDO/src/commands/web/handlers/workflow.rs`
- 작업: total_workflows, active_tasks, completion_rate, avg_duration 집계

### T2-2: GET /api/workflow/pipeline 핸들러 ✅
- fulfills: G-SFR-WF-002
- 작업: 9단계 분포 계산, spec_count 및 avg_duration 포함

### T2-3: GET /api/workflow/items 핸들러 ✅
- fulfills: G-SFR-WF-003
- 작업: 스펙별 진행 상태, assignee(owner), duration 포함

### T2-4: GET /api/workflow/tasks 핸들러 ✅
- fulfills: G-SFR-WF-004
- 작업: tasks.md 파싱, 체크박스 상태, priority, deadline 추출

### T2-5: GET /api/quality/dashboard 핸들러 ✅
- fulfills: G-SFR-QA-001
- 파일: `GIDO/src/commands/web/handlers/quality_ext.rs`
- 작업: 기존 quality/analyze + quality/gate + gap 데이터 집합

### T2-6: GET /api/quality/by-category 핸들러 ✅
- fulfills: G-SFR-QA-002
- 작업: 카테고리별 품질 점수, 위반 건수, 스펙 수 집계

### T2-7: 프론트엔드 Workflow + Quality 훅 ✅
- 파일: `GIDO/web/src/hooks/` (8개 훅)
- 작업: useWorkflowMetrics, useWorkflowPipeline, useWorkflowItems, useWorkflowTasks, useWorkflowAlerts, useWorkflowByDomain, useQualityDashboard, useQualityByCategory

### T2-8: Workflow.tsx, QualityCompliance.tsx MOCK → API 전환 ✅
- 작업: 하드코딩 상수 → 훅 교체, fallback 유지

---

## Phase 3: AI Engine + Projects API (Product) ✅

### T3-1: GET /api/engines/status 핸들러 ✅
- fulfills: G-SFR-AI-001
- 파일: `GIDO/src/commands/web/handlers/engines.rs`
- 작업: MUSE, Copula, Sponte, FDE 엔진 상태 집계

### T3-2: GET /api/engines/metrics 핸들러 ✅
- fulfills: G-SFR-AI-002
- 작업: 토큰, 태스크, 추론, 지연 메트릭 추정

### T3-3: GET/PUT /api/engines/config 핸들러 ✅
- fulfills: G-SFR-AI-003, G-SER-API-002
- 작업: 설정 CRUD, 입력값 검증, `.gido/config/engines.json` 읽기/쓰기

### T3-4: GET /api/engines/logs 핸들러 ✅
- fulfills: G-SFR-AI-004
- 작업: 실행 로그 수집, level 필터, limit 파라미터, 페이지네이션

### T3-5: GET/POST /api/projects 핸들러 ✅
- fulfills: G-SFR-PROJ-001
- 파일: `GIDO/src/commands/web/handlers/projects.rs`
- 작업: 스펙 디렉토리 → 프로젝트 매핑, CRUD

### T3-6: GET /api/projects/metrics 핸들러 ✅
- fulfills: G-SFR-PROJ-002
- 작업: total, active_members, tasks_due_today, sprint_capacity 집계

### T3-7: GET /api/projects/timeline 핸들러 ✅
- fulfills: G-SFR-PROJ-003
- 작업: 월별 프로젝트/태스크 수 집계

### T3-8: 프론트엔드 AI Engine + Projects 훅 ✅
- 파일: `GIDO/web/src/hooks/` (8개 훅)
- 작업: useEnginesStatus, useEngineMetrics, useEngineConfig, useEngineLogs, useAutonomousMode, useProjects, useProjectMetrics, useProjectTimeline

### T3-9: AiEngines.tsx, Projects.tsx MOCK → API 전환 ✅
- 작업: 하드코딩 상수 → 훅 교체, fallback 유지

---

## Phase 4: 통합 테스트 및 마감 ✅

### T4-1: 통합 API 테스트 ✅
- fulfills: AC-6, AC-7, AC-8
- 작업: 모든 엔드포인트에 대한 통합 테스트, 에러 케이스, 성능 측정

### T4-2: 프론트엔드 E2E 스크린샷 테스트 ✅
- fulfills: AC-9
- 작업: 각 뷰의 API 데이터 렌더링 검증

### T4-3: 스펙 검증 및 갭 분석 ✅
- fulfills: G-COR-CONST-001, AC-10
- 작업: `gido check spec gido-dashboard-backend` 실행, 누락 요구사항 보완

### T4-4: 최종 lint + 포맷 ✅
- fulfills: G-COR-CONST-001
- 작업: `cargo clippy`, `cargo fmt --check`, `bun run lint`
