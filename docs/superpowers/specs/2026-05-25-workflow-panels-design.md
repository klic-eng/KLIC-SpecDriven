# Workflow Sub-Menu Panels 설계

**날짜:** 2026-05-25  
**상태:** Approved  
**범위:** Core Workflow 3개 + Gate Check — 총 4개 stage 패널 완성  
**목표:** 백엔드-프론트엔드 연결 완성, 실제 데이터 기반 렌더링, 실행 가능한 액션 버튼

---

## 1. 범위

### 구현 대상 (4개 경로)

| 경로 | Stage ID | 대상 스펙 조건 |
|------|----------|---------------|
| `/workflow/code-create` | `code-create` | `status = "approved"` |
| `/workflow/code-review` | `code-review` | `status = "review"` |
| `/workflow/gate-check` | `gate-check` | `status = "implemented"` + `quality_score < 80` |
| `/workflow` (메인) | — | 기존 WorkflowDashboard 유지 |

### 범위 외

- 나머지 6개 stage(brainstorm, spec-new, validate, analyze-gap, quality-check, code-ship) — 기존 범용 StagePanel 폴백 유지
- `/web-analysis` 페이지 — 별도 작업
- 실제 CI/CD 파이프라인 연동 — 이번 범위 밖

---

## 2. 아키텍처

### 라우팅 (변경 없음)

기존 `/workflow/:stage` 라우트 재사용. `Workflow.tsx`가 `:stage` 파람을 읽어 `WorkflowPanelSlot`에 전달.

```
/workflow               → WorkflowDashboard (기존 유지)
/workflow/code-create   → CodeCreatePanel
/workflow/code-review   → CodeReviewPanel
/workflow/gate-check    → GateCheckPanel
/workflow/:other        → StagePanel (기존 범용 폴백)
```

### 파일 구조 (신규 추가)

```
GIDO/web/src/
├── components/workflow/
│   ├── WorkflowStrip.tsx              (기존 — 변경 없음)
│   ├── WorkflowPanelSlot.tsx          🆕 stage → 패널 컴포넌트 라우터
│   └── panels/
│       ├── CodeCreatePanel.tsx        🆕
│       ├── CodeReviewPanel.tsx        🆕
│       └── GateCheckPanel.tsx         🆕
├── hooks/
│   └── useWorkflowTrigger.ts          🆕 useMutation + invalidation
└── pages/
    └── Workflow.tsx                   수정: WorkflowPanelSlot 삽입

GIDO/src/commands/web/handlers/
└── workflow.rs                        수정: POST /api/workflow/trigger 추가
```

---

## 3. 컴포넌트 상세

### WorkflowPanelSlot.tsx

`stageId`를 받아 해당 패널 컴포넌트를 렌더링. 미지원 stage는 기존 `StagePanel`로 폴백.

```tsx
const PANEL_MAP = {
  "code-create": CodeCreatePanel,
  "code-review": CodeReviewPanel,
  "gate-check":  GateCheckPanel,
} as const;

interface WorkflowPanelSlotProps {
  stageId: string;
  onTrigger: (action: string, specId: string) => void;
}
```

새 stage 추가 시 이 파일의 `PANEL_MAP`만 수정.

### 패널 Props 인터페이스

```ts
interface StagePanelProps {
  onTrigger: (action: string, specId: string) => void;
}
```

각 패널이 **자체적으로** `useSpecs(filter)`를 호출해 데이터를 가져옴.  
쉘에서 props로 스펙 배열을 전달하지 않음 — 쉘-패널 결합 방지.

---

## 4. 각 패널 UI 상세

### CodeCreatePanel

**데이터:** `useSpecs({ status: "approved" })`

| 영역 | 내용 |
|------|------|
| KPI 4개 | 대기 스펙 수 · 평균 복잡도(요구사항÷스펙) · 예상 소요(h) · 완료율 |
| 작업 큐 테이블 | 스펙 ID, 티어(MVP/Core), 요구사항 수, 우선순위, 액션 버튼 |
| 액션 — 구현 시작 | `onTrigger("start-impl", specId)` → navigate `/specs/{id}` (status 변경 없음) |
| 보조 — 스펙 보기 | navigate `/specs/{id}` |
| 가이던스 카드 | "TDD 먼저: K-TDD-001 · 테스트 없이 머지 금지" |
| 빈 상태 | "구현 대기 스펙이 없습니다 · [스펙 목록 →]" |

### CodeReviewPanel

**데이터:** `useSpecs({ status: "review" })`

| 영역 | 내용 |
|------|------|
| KPI 4개 | 리뷰 대기 수 · 평균 품질 점수 · 오픈 태스크 수 · 평균 소요(h) |
| 작업 큐 테이블 | 스펙 ID, 품질 점수 바, 태그, 우선순위, 액션 버튼 |
| 액션 — 승인 | `onTrigger("approve", specId)` → status `review → approved` |
| 보조 — 변경 요청 | `onTrigger("request-changes", specId)` → status `review → draft` |
| 가이던스 카드 | "EARS 표기법 준수 · RFC 2119 키워드 확인" |
| 빈 상태 | "검토할 스펙이 없습니다 · [스펙 목록 →]" |

### GateCheckPanel

**데이터:** `useSpecs({ status: "implemented" })` → 클라이언트에서 `quality_score < 80` 필터

| 영역 | 내용 |
|------|------|
| KPI 4개 | 게이트 대기 수 · 평균 품질 점수 · 통과율 · 미통과 수 |
| 게이트 체크리스트 | K-TDD-001 · K-SEC-001 · K-LAW_024 · TRUST5 ≥ 80 — 각 Pass/Fail 뱃지 |
| 작업 큐 테이블 | 스펙 ID, TRUST5 점수 바, 위반 수, 액션 버튼 |
| 액션 — 상세 보기 | navigate `/specs/{id}` (quality_score가 gate 기준 — 별도 status 전환 없음) |
| 보조 — 재작업 | navigate `/specs/{id}` |
| 가이던스 카드 | "품질 80점 미만 → 머지 불가 (K-TDD-002)" |
| 빈 상태 | "모든 스펙이 품질 게이트를 통과했습니다 ✓" |

---

## 5. 데이터 흐름

```
Workflow.tsx (쉘)
  ├── useWorkflowMetrics()    → /api/workflow/metrics  (KPI 공유)
  ├── useWorkflowPipeline()   → /api/workflow/pipeline (WorkflowStrip)
  └── useWorkflowTrigger()    → 신규 훅, 트리거 mutation 관리
       │
       ▼ stageId + onTrigger 전달
  WorkflowPanelSlot
       │
       ▼ 패널 마운트
  CodeCreatePanel
    └── useSpecs({ status: "approved" })   → /api/specs?status=approved

  CodeReviewPanel
    └── useSpecs({ status: "review" })     → /api/specs?status=review

  GateCheckPanel
    └── useSpecs({ status: "implemented"}) → /api/specs?status=implemented
         + 클라이언트 .filter(s => s.quality_score < 80)
```

---

## 6. useWorkflowTrigger 훅

```ts
// hooks/useWorkflowTrigger.ts
export function useWorkflowTrigger() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();

  return useMutation({
    mutationFn: ({ action, specId }: { action: string; specId: string }) =>
      fetchApi<TriggerResponse>("/workflow/trigger", {
        method: "POST",
        body: JSON.stringify({ action, spec_id: specId }),
      }),
    onSuccess: (data) => {
      if (data.redirect_url) navigate(data.redirect_url);
    },
    onSettled: () => {
      // 성공/실패 모두 스펙 목록 최신화
      queryClient.invalidateQueries({ queryKey: ["specs"] });
    },
    onError: () => {
      // toast 에러 표시 (기존 토스트 시스템 사용)
    },
  });
}
```

---

## 7. 백엔드 — POST /api/workflow/trigger

### 엔드포인트

```
POST /api/workflow/trigger
Content-Type: application/json
```

### 요청 바디

```json
{
  "stage": "code-review",
  "spec_id": "user-auth",
  "action": "approve"
}
```

### Status 전환 테이블

| action | 전환 | redirect_url |
|--------|------|-------------|
| `approve` | `review → approved` | `/workflow/code-create` |
| `request-changes` | `review → draft` | `/specs/{spec_id}` |
| `start-impl` | 변경 없음 | `/specs/{spec_id}` |
| 그 외 | 400 오류 | — |

> Gate Check는 `quality_score`가 기준 — status 전환 없음, 버튼은 navigate만.

### 응답

```json
{ "success": true, "message": "스펙이 승인되었습니다.", "redirect_url": "/workflow/code-create" }
```

### 에러 응답

| 상황 | HTTP |
|------|------|
| spec_id 미존재 | 404 |
| 미지원 action | 400 |
| 파일 쓰기 실패 | 500 |

---

## 8. 에러 핸들링

| 상황 | 처리 |
|------|------|
| API 실패 | `isFallback` 패턴 — 빈 배열 폴백, Empty State 렌더링 |
| Trigger 실패 | `onError` → toast 에러, 낙관적 업데이트 없음 |
| 미지원 stageId | `WorkflowPanelSlot` → 기존 `StagePanel` 폴백 |
| 네트워크 단절 | React Query 자동 재시도 3회 → stale 데이터 유지 |

---

## 9. 테스트

### 프론트엔드 (Vitest + Testing Library)

```
components/workflow/panels/CodeCreatePanel.test.tsx
  ✓ approved 스펙 목록 테이블 렌더링
  ✓ 스펙 없을 때 empty state 렌더링
  ✓ "구현 시작" 클릭 → onTrigger("start-impl", specId) 호출

components/workflow/panels/CodeReviewPanel.test.tsx
  ✓ review 스펙 목록 렌더링
  ✓ "승인" 클릭 → onTrigger("approve", specId) 호출
  ✓ "변경 요청" 클릭 → onTrigger("request-changes", specId) 호출

components/workflow/panels/GateCheckPanel.test.tsx
  ✓ quality_score < 80 스펙만 표시
  ✓ 게이트 체크리스트 4항목 렌더링
  ✓ quality_score ≥ 80 스펙 없을 때 통과 empty state 렌더링

components/workflow/WorkflowPanelSlot.test.tsx
  ✓ "code-create" → CodeCreatePanel 마운트
  ✓ "code-review" → CodeReviewPanel 마운트
  ✓ "gate-check" → GateCheckPanel 마운트
  ✓ 미지원 stageId → StagePanel 폴백
```

### 백엔드 (Rust)

```rust
test_trigger_approve_transitions_review_to_approved()
test_trigger_request_changes_transitions_to_draft()
test_trigger_start_impl_returns_redirect_without_status_change()
test_trigger_unknown_action_returns_400()
test_trigger_missing_spec_returns_404()
```

---

## 10. 구현 순서

1. 백엔드: `POST /api/workflow/trigger` 핸들러 + 라우트 등록 + 테스트
2. 프론트엔드: `useWorkflowTrigger` 훅
3. `WorkflowPanelSlot.tsx` — stage → 컴포넌트 매핑
4. `CodeCreatePanel.tsx` + 테스트
5. `CodeReviewPanel.tsx` + 테스트
6. `GateCheckPanel.tsx` + 테스트
7. `Workflow.tsx` 수정 — 슬롯 삽입
8. 사이드바 라우팅 픽스 확인
9. E2E 확인: 각 경로 접근 → 올바른 패널 렌더링
