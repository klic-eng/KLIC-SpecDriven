---
spec_id: "gido-dashboard-backend"
version: "1.0.0"
tier: "core"
status: "draft"
---

# GIDO Dashboard Backend API — Requirements

## Context

### Current State
- V2 프론트엔드 5개 뷰(Overview, Workflow, QualityCompliance, AiEngines, Projects)가 전부 하드코딩 MOCK 데이터 사용
- 기존 V1 API 18개가 스펙/품질 중심으로 구축되어 있으나 대시보드 집계 메트릭은 없음
- 프론트엔드 TanStack Query v5가 이미 설치되어 있으나 V2 페이지에서 미사용

### Dependencies
- 기존 API: `/api/dashboard`, `/api/specs`, `/api/quality/*`, `/api/sync`, `/api/gap`, `/api/muse/*`, `/api/copula/*`
- 크레이트: `sysinfo` (시스템 리소스), `serde_json`, `axum`, `tokio`
- 프론트엔드: TanStack Query v5, `fetchApi<T>()` 클라이언트

### Related Files
- 부모 스펙: `.gido/specs/gido-ux-refactor/`
- 백엔드 타입: `GIDO/src/commands/web/types.rs`
- 백엔드 라우트: `GIDO/src/commands/web/mod.rs`
- 프론트엔드 API 클라이언트: `GIDO/web/src/api/client.ts`
- 설명서: `/Users/macmini/Downloads/gido/GIDO-대시보드-설명서.md`

---

## 1. KPI 통합 API

🟢 **[G-SFR-KPI-001]** MVP
WHEN 클라이언트가 `GET /api/kpi`를 요청하면,
시스템은 **MUST** 대시보드 KPI 메트릭 배열을 반환한다:

```json
{
  "kpis": [
    { "id": "coverage", "label": "Spec Coverage", "value": 92.4, "unit": "%", "delta": 1.2, "trend": "up" },
    { "id": "active_specs", "label": "Active Specs", "value": 98.6, "unit": "%", "delta": -0.3, "trend": "down" },
    { "id": "sync_rate", "label": "Sync Rate", "value": 67.1, "unit": "%", "delta": 2.1, "trend": "up" },
    { "id": "violations", "label": "Violations", "value": 7, "unit": "", "delta": -2, "trend": "down" }
  ]
}
```

시스템은 **MUST** 기존 `/api/dashboard`, `/api/quality/analyze`, `/api/sync`에서
데이터를 집계하여 KPI를 계산한다.

🟢 **[G-SFR-KPI-002]** MVP
WHEN KPI 데이터 원본이 누락되면,
시스템은 **MUST** 503 대신 합리적 기본값으로 응답한다 (graceful degradation).

---

## 2. 시스템 리소스 API

🟢 **[G-SFR-SYS-001]** MVP
WHEN 클라이언트가 `GET /api/system/resources`를 요청하면,
시스템은 **MUST** 서버 리소스 사용량을 반환한다:

```json
{
  "cpu_percent": 24.0,
  "memory_percent": 67.0,
  "memory_used_mb": 2048,
  "memory_total_mb": 3072,
  "network_mbps": 234.5,
  "uptime_seconds": 864000,
  "response_time_ms": 82.4
}
```

시스템은 **MUST** `sysinfo` 크레이트를 사용하여 실시간 시스템 메트릭을 수집한다.

🟢 **[G-SFR-SYS-002]** MVP
시스템은 **MUST NOT** 민감한 시스템 경로(hostname, IP 주소, 프로세스 목록)를
응답에 포함한다.

---

## 3. 스펙 메트릭 API

🟢 **[G-SFR-SPEC-001]** MVP
WHEN 클라이언트가 `GET /api/specs/metrics`를 요청하면,
시스템은 **MUST** 스펙 통계 요약을 반환한다:

```json
{
  "total": 42,
  "approved": 18,
  "in_review": 8,
  "draft": 12,
  "closed": 4,
  "compliance_rate": 97.5,
  "quality_score": 92.0,
  "tier_distribution": {
    "mvp": 15,
    "core": 12,
    "product": 10,
    "rfp": 5
  }
}
```

시스템은 **MUST** `.gido/specs/` 디렉토리를 스캔하여 실시간으로 집계한다.

---

## 4. 워크플로우 API

🔵 **[G-SFR-WF-001]** Core
WHEN 클라이언트가 `GET /api/workflow/metrics`를 요청하면,
시스템은 **MUST** 워크플로우 집계 메트릭을 반환한다:

```json
{
  "total_workflows": 1234,
  "active_tasks": 567,
  "completion_rate": 89.5,
  "avg_duration_hours": 3.2
}
```

🔵 **[G-SFR-WF-002]** Core
WHEN 클라이언트가 `GET /api/workflow/pipeline`를 요청하면,
시스템은 **MUST** 9단계 파이프라인 분포를 반환한다:

```json
{
  "stages": [
    { "id": "brainstorm", "name": "Brainstorm", "spec_count": 5, "avg_duration_hours": 0.5 },
    { "id": "spec-new", "name": "Spec New", "spec_count": 3, "avg_duration_hours": 1.2 }
  ]
}
```

시스템은 **MUST** `.gido/specs/` 내 스펙의 현재 단계를 기준으로 분포를 계산한다.

🔵 **[G-SFR-WF-003]** Core
WHEN 클라이언트가 `GET /api/workflow/items`를 요청하면,
시스템은 **MUST** 스펙 진행 상태 목록을 반환한다:

```json
{
  "items": [
    { "id": "auth-migration", "name": "Auth Migration", "stage": "validate", "assignee": "Alice", "status": "active", "duration_hours": 4.2 }
  ]
}
```

시스템은 **SHOULD** `assignee`를 `metadata.json`의 `owner`에서 추출한다.

🔵 **[G-SFR-WF-004]** Core
WHEN 클라이언트가 `GET /api/workflow/tasks`를 요청하면,
시스템은 **MUST** 태스크 목록을 반환한다:

```json
{
  "tasks": [
    { "id": "T-001", "name": "Write auth tests", "assignee": "Bob", "deadline": "2026-05-25", "priority": "high", "done": false }
  ]
}
```

시스템은 **MUST** `.gido/specs/{spec}/tasks.md`에서 태스크를 파싱하여 반환한다.

---

## 5. 품질 대시보드 API

🔵 **[G-SFR-QA-001]** Core
WHEN 클라이언트가 `GET /api/quality/dashboard`를 요청하면,
시스템은 **MUST** 종합 품질 점수를 반환한다:

```json
{
  "quality_score": 92.0,
  "on_time_delivery": 98.5,
  "satisfaction": 4.7,
  "efficiency": 89.0,
  "defect_rate": 3.2,
  "total_requirements": 248,
  "covered_requirements": 214,
  "pass_rate": 94.2,
  "compliance_rate": 97.0
}
```

시스템은 **MUST** 기존 `/api/quality/analyze`, `/api/quality/gate`,
`/api/gap`에서 데이터를 집계한다.

🔵 **[G-SFR-QA-002]** Core
WHEN 클라이언트가 `GET /api/quality/by-category`를 요청하면,
시스템은 **MUST** 카테고리별 품질 집계를 반환한다:

```json
{
  "categories": [
    { "name": "Functional", "score": 94.0, "violation_count": 2, "spec_count": 15 },
    { "name": "Security", "score": 88.0, "violation_count": 5, "spec_count": 8 }
  ]
}
```

---

## 6. AI 엔진 API

🟡 **[G-SFR-AI-001]** Product
WHEN 클라이언트가 `GET /api/engines/status`를 요청하면,
시스템은 **MUST** 모든 내부 엔진의 상태를 반환한다:

```json
{
  "engines": [
    { "name": "MUSE", "status": "running", "uptime_seconds": 86400, "last_activity": "2026-05-23T14:30:00Z" },
    { "name": "Copula", "status": "running", "uptime_seconds": 86400, "last_activity": "2026-05-23T14:28:00Z" },
    { "name": "Sponte", "status": "idle", "uptime_seconds": 0, "last_activity": null },
    { "name": "FDE", "status": "running", "uptime_seconds": 43200, "last_activity": "2026-05-23T12:00:00Z" }
  ]
}
```

시스템은 **MUST** 각 엔진의 상태를 `/api/muse/status`, `/api/copula/health`에서 집계한다.

🟡 **[G-SFR-AI-002]** Product
WHEN 클라이언트가 `GET /api/engines/metrics`를 요청하면,
시스템은 **MUST** 엔진 사용량 메트릭을 반환한다:

```json
{
  "tokens": 125000,
  "tasks": 42,
  "inferences": 156,
  "latency_ms": 850
}
```

시스템은 **SHOULD** MUSE 관측 데이터와 LLM 실행 로그에서 메트릭을 추정한다.
정확한 데이터가 없으면 **MUST** 합리적 추정치를 반환한다.

🟡 **[G-SFR-AI-003]** Product
WHEN 클라이언트가 `GET /api/engines/config`를 요청하면,
시스템은 **MUST** 현재 엔진 설정을 반환한다:

```json
{
  "model": "claude-sonnet-4-6",
  "temperature": 0.7,
  "max_tokens": 4096,
  "autonomous_mode": false
}
```

WHEN 클라이언트가 `PUT /api/engines/config`를 요청하면,
시스템은 **MUST** 설정을 업데이트하고 200 OK를 반환한다.

시스템은 **MUST** 설정을 `.gido/config/engines.json`에 저장한다.
파일이 없으면 **MUST** 기본값으로 생성한다.

🟡 **[G-SFR-AI-004]** Product
WHEN 클라이언트가 `GET /api/engines/logs`를 요청하면,
시스템은 **MUST** 실행 로그를 반환한다:

```json
{
  "entries": [
    { "timestamp": "2026-05-23T14:30:00Z", "level": "info", "message": "MUSE observation recorded: pattern-detected" }
  ],
  "total": 150
}
```

시스템은 **MUST** `?level=info|warn|error` 쿼리 파라미터를 지원한다.
시스템은 **MUST** `?limit=N` 쿼리 파라미터를 지원한다 (기본값 50).

---

## 7. 프로젝트 API

🟡 **[G-SFR-PROJ-001]** Product
WHEN 클라이언트가 `GET /api/projects`를 요청하면,
시스템은 **MUST** 프로젝트 목록을 반환한다:

```json
{
  "projects": [
    { "id": "gido-ux-refactor", "name": "GIDO UX Refactor", "domain": "IT", "progress": 72, "team": ["Alice", "Bob"], "status": "active" }
  ]
}
```

시스템은 **MUST** `.gido/specs/` 디렉토리를 프로젝트로 간주하여 스캔한다.
시스템은 **SHOULD** `metadata.json`에서 domain, team 정보를 읽는다.

WHEN 클라이언트가 `POST /api/projects`를 요청하면,
시스템은 **MUST** 새 스펙 디렉토리를 생성하고 201을 반환한다.

🟡 **[G-SFR-PROJ-002]** Product
WHEN 클라이언트가 `GET /api/projects/metrics`를 요청하면,
시스템은 **MUST** 프로젝트 집계 메트릭을 반환한다:

```json
{
  "total_projects": 12,
  "active_members": 8,
  "tasks_due_today": 3,
  "sprint_capacity": 45
}
```

🟡 **[G-SFR-PROJ-003]** Product
WHEN 클라이언트가 `GET /api/projects/timeline`를 요청하면,
시스템은 **MUST** 월별 프로젝트 진행 추이를 반환한다:

```json
{
  "months": [
    { "month": "2026-01", "project_count": 3, "task_count": 45 },
    { "month": "2026-02", "project_count": 5, "task_count": 62 }
  ]
}
```

시스템은 **MUST** 스펙 메타데이터의 `created_at`을 기준으로 월별 집계한다.

---

## 8. 공통 요구사항

### 8.1 API 설계 원칙

🟢 **[G-STR-API-001]** MVP
모든 API 엔드포인트는 **MUST** JSON 응답을 반환한다.
Content-Type은 **MUST** `application/json`이다.

🟢 **[G-STR-API-002]** MVP
모든 API 엔드포인트는 **MUST** CORS 헤더를 포함한다.
개발 환경에서는 **MUST** `localhost:5173`을 허용한다.

🟢 **[G-STR-API-003]** MVP
API 오류 발생 시 시스템은 **MUST** 다음 형식의 에러 응답을 반환한다:

```json
{ "error": "간결한 에러 메시지" }
```

시스템은 **MUST NOT** 스택 트레이스나 내부 경로를 에러 응답에 포함한다.

### 8.2 성능

🔵 **[G-PER-API-001]** Core
모든 GET 엔드포인트는 **MUST** 500ms 이내에 응답한다.
`.gido/specs/` 디렉토리 스캔이 포함된 경우에도 **MUST** 이 기준을 만족한다.

🟡 **[G-PER-API-002]** Product
클라이언트는 **MUST** TanStack Query의 `refetchInterval`로 폴링 주기를 제어한다.
기본값은 30초, 대시보드는 60초로 설정한다.

### 8.3 보안

🟢 **[G-SER-API-001]** MVP
시스템은 **MUST NOT** `/api/system/resources`에서 다음 정보를 노출한다:
- 호스트명, IP 주소, MAC 주소
- 실행 중인 프로세스 목록
- 파일 시스템 경로
- 환경 변수

🟢 **[G-SER-API-002]** MVP
`PUT /api/engines/config`는 **MUST** 입력값을 검증한다:
- `temperature`: 0.0 ~ 2.0 범위
- `max_tokens`: 1 ~ 128000 범위
- `model`: 알려진 모델 목록 내

---

## 9. 헌법 준수

🟢 **[G-COR-CONST-001]** MVP
모든 API 핸들러는 **MUST** TDD로 구현된다 (K-TDD-001).

🟢 **[G-COR-CONST-002]** MVP
API 응답 타입은 **MUST** 한 곳(types.rs 또는 핸들러 내)에만 정의된다 (K-INV-001).

🟢 **[G-COR-CONST-003]** MVP
각 핸들러 모듈은 **MUST** 단일 책임을 갖는다 (K-INV-002):
- `kpi.rs` → KPI 집계만
- `system.rs` → 시스템 리소스만
- `workflow.rs` → 워크플로우만

🟢 **[G-COR-CONST-004]** MVP
API 장애 시 **MUST** 빈 응답이 아닌 명시적 에러를 반환한다 (K-INV-006).

---

## 10. Non-Goals

- V1 API 엔드포인트 수정 또는 삭제
- V1 레거시 페이지 변경
- 프론트엔드 컴포넌트 UI 변경
- SSE/WebSocket 실시간 스트리밍 (RFP 티어)
- 데이터베이스 도입 (현재 파일시스템 기반 유지)
- 외부 모니터링 시스템 연동

---

## 11. Acceptance Scenarios (GWT)

### AC-1: KPI API 동작
GIVEN `.gido/specs/`에 스펙이 존재한다
WHEN 클라이언트가 `GET /api/kpi`를 호출하면
THEN 4개 KPI(coverage, active_specs, sync_rate, violations)가 포함된 JSON을 반환한다

### AC-2: 시스템 리소스 API 동작
GIVEN 서버가 실행 중이다
WHEN 클라이언트가 `GET /api/system/resources`를 호출하면
THEN cpu_percent, memory_percent, network_mbps가 포함된 JSON을 반환하고,
hostname이나 IP 주소는 포함하지 않는다

### AC-3: 워크플로우 파이프라인 API 동작
GIVEN `.gido/specs/`에 여러 단계의 스펙이 존재한다
WHEN 클라이언트가 `GET /api/workflow/pipeline`를 호출하면
THEN 9단계 각각의 spec_count가 포함된 JSON을 반환한다

### AC-4: 엔진 설정 API 동작
GIVEN 엔진 설정 파일이 존재하지 않는다
WHEN 클라이언트가 `GET /api/engines/config`를 호출하면
THEN 기본값(model: claude-sonnet-4-6, temperature: 0.7, max_tokens: 4096)을 반환한다

GIVEN 엔진 설정 파일이 존재한다
WHEN 클라이언트가 `PUT /api/engines/config`에 `{ "temperature": 1.5 }`를 전송하면
THEN 200 OK를 반환하고, 이후 GET 요청에서 변경된 값을 확인한다

GIVEN 엔진 설정 파일이 존재한다
WHEN 클라이언트가 `PUT /api/engines/config`에 `{ "temperature": 5.0 }`를 전송하면
THEN 400 Bad Request를 반환한다

### AC-5: 프론트엔드 전환
GIVEN 부트스트랩 API 3개가 구현되었다
WHEN 개발자가 Overview.tsx에서 `useKpiDashboard` 훅을 사용하면
THEN 하드코딩된 `KPI_SPARKLINES` 대신 API 데이터가 표시된다

---

## 12. RTM (Requirements Traceability Matrix)

| Requirement | Tier | API Endpoint | Handler | Frontend Hook | View |
|-------------|------|-------------|---------|---------------|------|
| G-SFR-KPI-001 | MVP | GET /api/kpi | kpi.rs | useKpiDashboard | Dashboard |
| G-SFR-KPI-002 | MVP | GET /api/kpi | kpi.rs | useKpiDashboard | Dashboard |
| G-SFR-SYS-001 | MVP | GET /api/system/resources | system.rs | useSystemResources | Dashboard, AI Agent |
| G-SFR-SYS-002 | MVP | GET /api/system/resources | system.rs | useSystemResources | Dashboard, AI Agent |
| G-SFR-SPEC-001 | MVP | GET /api/specs/metrics | spec_metrics.rs | useSpecMetrics | Spec |
| G-SFR-WF-001 | Core | GET /api/workflow/metrics | workflow.rs | useWorkflowMetrics | Workflow |
| G-SFR-WF-002 | Core | GET /api/workflow/pipeline | workflow.rs | useWorkflowPipeline | Workflow |
| G-SFR-WF-003 | Core | GET /api/workflow/items | workflow.rs | useWorkflowItems | Workflow |
| G-SFR-WF-004 | Core | GET /api/workflow/tasks | workflow.rs | useWorkflowTasks | Workflow |
| G-SFR-QA-001 | Core | GET /api/quality/dashboard | quality_ext.rs | useQualityDashboard | Quality |
| G-SFR-QA-002 | Core | GET /api/quality/by-category | quality_ext.rs | useQualityByCategory | Quality |
| G-SFR-AI-001 | Product | GET /api/engines/status | engines.rs | useEnginesStatus | AI Agent |
| G-SFR-AI-002 | Product | GET /api/engines/metrics | engines.rs | useEngineMetrics | AI Agent |
| G-SFR-AI-003 | Product | GET/PUT /api/engines/config | engines.rs | useEngineConfig | AI Agent |
| G-SFR-AI-004 | Product | GET /api/engines/logs | engines.rs | useEngineLogs | AI Agent |
| G-SFR-PROJ-001 | Product | GET/POST /api/projects | projects.rs | useProjects | Projects |
| G-SFR-PROJ-002 | Product | GET /api/projects/metrics | projects.rs | useProjectMetrics | Projects |
| G-SFR-PROJ-003 | Product | GET /api/projects/timeline | projects.rs | useProjectTimeline | Projects |
| G-STR-API-001 | MVP | 모든 엔드포인트 | mod.rs | - | 공통 |
| G-STR-API-002 | MVP | 모든 엔드포인트 | mod.rs | - | 공통 |
| G-STR-API-003 | MVP | 모든 엔드포인트 | mod.rs | - | 공통 |
| G-PER-API-001 | Core | 모든 GET 엔드포인트 | - | - | 공통 |
| G-PER-API-002 | Product | - | - | TanStack Query | 공통 |
| G-SER-API-001 | MVP | GET /api/system/resources | system.rs | - | 공통 |
| G-SER-API-002 | MVP | PUT /api/engines/config | engines.rs | - | 공통 |
| G-COR-CONST-001 | MVP | 모든 핸들러 | - | - | 공통 |
| G-COR-CONST-002 | MVP | 모든 핸들러 | types.rs | - | 공통 |
| G-COR-CONST-003 | MVP | 모든 핸들러 | - | - | 공통 |
| G-COR-CONST-004 | MVP | 모든 핸들러 | - | - | 공통 |
