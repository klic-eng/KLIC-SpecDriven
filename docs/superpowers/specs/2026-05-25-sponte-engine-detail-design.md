# Sponte Engine Detail 설계

**날짜:** 2026-05-25
**상태:** Draft
**범위:** `/engines/sponte` 상세 화면을 AiEngines 대형 파일에서 분리하고 Sponte 전용 관측/실험 패널로 재구성
**목표:** `AiEngines.tsx`의 엔진별 상세 분기를 해소하고, Sponte 자율 실험 루프의 상태·추천·실험 이력·리스크를 한 화면에서 판단 가능하게 만든다.

---

## 1. 배경

`AiEngines.tsx`는 1260 LOC 규모이며 Sponte, MUSE, Copula, FDE 상세 화면을 한 파일에서 처리한다. Sponte는 `/api/engines/sponte/dashboard` 계약을 이미 사용하지만, 공통 상세 패널에 묶여 있어 Sponte 고유 개념인 hypothesis, round, recommendation, compliance warning을 충분히 표현하지 못한다.

---

## 2. 구현 대상

| 영역 | 작업 |
|------|------|
| 라우팅 | 기존 `/engines/sponte` 유지 |
| 페이지 | `SponteEngine.tsx` 신규 생성 |
| 데이터 | `useEngineDashboard("sponte")`, `useEngineLogs({ engine: "sponte" })`, `useEngineMetrics()` |
| 패널 | Overview, ExperimentLoop, Recommendations, Compliance, Logs |
| 기존 파일 | `AiEngines.tsx`에서 Sponte 상세 분기 제거 |

---

## 3. 범위 외

- Sponte Rust 알고리즘 변경
- 새 백엔드 엔드포인트 추가
- Sponte 자동 실행 mutation
- MUSE/Copula/FDE 화면 개편

---

## 4. 아키텍처

```
GIDO/web/src/pages/
└── SponteEngine.tsx

GIDO/web/src/components/engines/sponte/
├── SponteOverviewPanel.tsx
├── SponteExperimentLoopPanel.tsx
├── SponteRecommendationsPanel.tsx
├── SponteCompliancePanel.tsx
└── SponteLogsPanel.tsx
```

`SponteEngine.tsx`는 레이아웃과 탭/섹션 배치만 담당한다. 각 패널은 필요한 hook을 직접 호출한다.

---

## 5. 패널 상세

| 패널 | 내용 |
|------|------|
| Overview | 상태, 최근 실행, round, success rate, latency |
| ExperimentLoop | observe → hypothesize → test → learn 단계 진행 |
| Recommendations | dashboard recommendations 리스트, priority 정렬 |
| Compliance | complexity/compliance warning, goal alignment 요약 |
| Logs | Sponte 로그 필터와 최근 이벤트 |

---

## 6. 수용 기준

- `/engines/sponte`가 `SponteEngine`을 렌더링한다.
- `AiEngines.tsx`의 Sponte 상세 전용 JSX가 제거된다.
- Sponte 화면은 공통 엔진 dashboard shape을 사용하되 Sponte 용어로 표시한다.
- 빈 데이터는 fallback 그래프가 아니라 명시적 Empty State로 처리한다.
- `bun run test:run` 대상 테스트와 `bun run build`가 통과한다.

