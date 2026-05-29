# GIDO Dashboard Backend API — Design

## Problem

V2 프론트엔드 5개 뷰(Overview, Workflow, QualityCompliance, AiEngines, Projects)가 전부
하드코딩 MOCK 데이터를 사용 중이다. 기존 V1 API 18개는 스펙/품질 중심이며,
대시보드에 필요한 집계 메트릭(KPI, 시스템 리소스, 워크플로우 파이프라인,
AI 엔진 상태, 프로젝트 관리)을 제공하지 않는다.

## Goals

- V2 대시보드 6종 화면에 필요한 15개 신규 API를 Rust/Axum 백엔드에 추가
- 기존 V1 API 18개를 그대로 재사용 (수정 없음)
- 프론트엔드 TanStack Query v5 훅 19개를 V2 전용으로 신규 생성
- MOCK → 실데이터 전환을 Phase 3단계로 점진 적용

## Non-Goals

- V1 API 수정 또는 삭제
- V1 레거시 페이지 수정
- SSE/WebSocket 실시간 스트리밍 (Product/RFP 티어)
- 프론트엔드 컴포넌트 UI 변경

## Tech Stack

- 백엔드: Rust + Axum + serde_json + tokio
- 기존 API 클라이언트: `GIDO/web/src/api/client.ts`의 `fetchApi<T>()` 재사용
- 프론트엔드 상태: TanStack Query v5 (`useQuery`, `useMutation`)
- 인증: 기존 Google OAuth + API Key 인증 그대로

## Architecture

### 의미론적 리매핑

디자인 시안의 BI 용어를 GIDO 도메인으로 변환:

| Design Label | GIDO Domain | API Source |
|-------------|-------------|------------|
| Total Revenue | 스펙 구현 커버리지 | `/api/kpi` |
| Active Users | 활성 스펙 수 | `/api/kpi` |
| Conversion Rate | 스펙 동기화율 | `/api/kpi` |
| Error Rate | 품질 위반 건수 | `/api/kpi` |
| Department | 도메인/카테고리 | `/api/workflow/by-domain` |
| Budget | 스프린트 용량 | `/api/projects/metrics` |

### 파일 구조

```
GIDO/src/commands/web/
├── handlers/
│   ├── kpi.rs              ← 신규
│   ├── system.rs           ← 신규
│   ├── spec_metrics.rs     ← 신규
│   ├── workflow.rs         ← 신규
│   ├── quality_ext.rs      ← 신규
│   ├── engines.rs          ← 신규
│   └── projects.rs         ← 신규
├── types.rs                ← 신규 응답 타입 추가
└── mod.rs                  ← 라우트 등록

GIDO/web/src/
├── api/
│   ├── kpi.ts              ← 신규
│   ├── system.ts           ← 신규
│   ├── spec-metrics.ts     ← 신규
│   ├── workflow.ts         ← 신규
│   ├── quality-ext.ts      ← 신규
│   ├── engines.ts          ← 신규
│   └── projects.ts         ← 신규
└── hooks/                   ← V2 전용 훅 19개
```

### API → View 매핑

| API | Dashboard | Spec | Workflow | Quality | AI Agent | Projects |
|-----|-----------|------|----------|---------|----------|----------|
| /api/kpi | O | | | | | |
| /api/specs/metrics | | O | | | | |
| /api/system/resources | O | | | | O | |
| /api/workflow/metrics | | | O | | | |
| /api/workflow/pipeline | | | O | | | |
| /api/workflow/items | | | O | | | |
| /api/workflow/tasks | | | O | | | |
| /api/quality/dashboard | | | | O | | |
| /api/quality/by-category | | | | O | | |
| /api/engines/status | | | | | O | |
| /api/engines/metrics | | | | | O | |
| /api/engines/config | | | | | O | |
| /api/engines/logs | | | | | O | |
| /api/projects | | | | | | O |
| /api/projects/timeline | | | | | | O |

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| MOCK 데이터와 실데이터 스키마 불일치 | 프론트엔드 타입 에러 | 응답 타입을 인터페이스로 먼저 정의 |
| 기존 types.rs 크기 증가 | 컴파일 시간 | handler 파일별 타입 분리 |
| 집계 쿼리 성능 | 응답 지연 | 파일시스템 기반이므로 메모리 캐시 불필요, 충분히 빠름 |
| V1/V2 훅 충돌 | 런타임 에러 | 네임스페이스 분리 (V2 훅은 별도 파일) |

## Decisions Log

| Date | Decision | Alternatives Considered |
|------|----------|------------------------|
| 2026-05-23 | 신규 API 15개를 Rust/Axum에 추가 | BFF(Node.js) 레이어, V1 API 어거지 매핑 |
| 2026-05-23 | V1 훅 수정 금지, V2 훅 별도 생성 | V1 훅 확장 (회귀 위험) |
| 2026-05-23 | TanStack Query v5로 통일 | SWR, React Query v3, zustand |
| 2026-05-23 | 부트스트랩 3개 API 우선 구현 | 전체 15개 동시 개발 |
| 2026-05-23 | 폴링(refetchInterval)로 실시간 구현 | SSE, WebSocket (Product 티어로 연기) |
