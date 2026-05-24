# GIDO Dashboard Backend API — Acceptance Criteria

## AC-1: 부트스트랩 API 3개 동작 (MVP)

**Given** `.gido/specs/`에 최소 1개 이상의 스펙이 존재한다
**When** 다음 3개 API를 순차 호출한다:
  - `GET /api/kpi`
  - `GET /api/specs/metrics`
  - `GET /api/system/resources`
**Then** 모두 200 OK와 JSON 응답을 반환한다
**And** `/api/kpi` 응답은 `kpis` 배열에 정확히 4개 항목을 포함한다
**And** `/api/specs/metrics` 응답은 `total` 필드가 0보다 크다
**And** `/api/system/resources` 응답은 `hostname` 필드를 포함하지 않는다

## AC-2: 워크플로우 API 동작 (Core)

**Given** 스펙들이 여러 단계에 분포되어 있다
**When** `GET /api/workflow/pipeline`를 호출하면
**Then** `stages` 배열의 길이가 9이다 (9단계 표준 워크플로우)
**And** 각 stage는 `id`, `name`, `spec_count` 필드를 포함한다

## AC-3: 품질 대시보드 API 동작 (Core)

**Given** 품질 분석 데이터가 존재한다
**When** `GET /api/quality/dashboard`를 호출하면
**Then** `quality_score`, `defect_rate`, `pass_rate` 필드가 포함된다
**And** 모든 퍼센티지 값은 0~100 범위 내에 있다

## AC-4: 엔진 설정 API CRUD (Product)

**Given** `.gido/config/engines.json`이 존재하지 않는다
**When** `GET /api/engines/config`를 호출하면
**Then** 기본값을 반환한다 (model: "claude-sonnet-4-6", temperature: 0.7, max_tokens: 4096, autonomous_mode: false)

**When** `PUT /api/engines/config`에 `{ "temperature": 1.2, "max_tokens": 8192 }`를 전송하면
**Then** 200 OK를 반환한다

**When** 다시 `GET /api/engines/config`를 호출하면
**Then** temperature가 1.2, max_tokens가 8192로 변경되어 있다

**When** `PUT /api/engines/config`에 `{ "temperature": 5.0 }`를 전송하면
**Then** 400 Bad Request와 에러 메시지를 반환한다

## AC-5: 프로젝트 API 동작 (Product)

**Given** `.gido/specs/`에 3개 이상의 스펙 디렉토리가 존재한다
**When** `GET /api/projects`를 호출하면
**Then** `projects` 배열의 길이가 3 이상이다
**And** 각 프로젝트는 `id`, `name`, `domain`, `progress`, `status` 필드를 포함한다

## AC-6: 에러 처리

**Given** `.gido/specs/`가 비어 있다
**When** `GET /api/kpi`를 호출하면
**Then** 200 OK를 반환하고 합리적 기본값(모든 KPI = 0)을 반환한다 (500 에러가 아님)

## AC-7: 보안 검증

**When** `GET /api/system/resources` 응답을 검사하면
**Then** 다음 필드가 존재하지 않는다: hostname, ip, mac, processes, env_vars, paths

## AC-8: 성능 기준

**When** `.gido/specs/`에 50개 이하의 스펙이 존재한다
**Then** 모든 GET API는 500ms 이내에 응답한다

## AC-9: 프론트엔드 전환 (Product)

**Given** 부트스트랩 API 3개가 구현되었다
**When** `Overview.tsx`에서 `useKpiDashboard` 훅을 사용하면
**Then** 하드코딩된 `KPI_SPARKLINES` 상수가 완전히 제거되고 API 데이터로 대체된다
**And** API 장애 시 MOCK 데이터로 graceful fallback한다

## AC-10: TDD 준수

**Given** 모든 API 핸들러가 구현되었다
**When** `cargo test`를 실행하면
**Then** 모든 핸들러에 대한 단위 테스트가 통과한다
**And** 테스트 커버리지가 각 핸들러의 정상/에러/엣지 케이스를 포함한다
