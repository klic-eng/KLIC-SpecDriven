# Copula Graph Redesign 설계

**날짜:** 2026-05-25
**상태:** Draft
**범위:** `/engines/copula`와 Copula graph UI를 그래프 탐색 중심으로 정리
**목표:** `CopulaGraph.tsx` 966 LOC의 그래프·필터·인스펙터·액션을 분리하고, Copula 전용 API 계약에 맞춘 안정적인 그래프 운영 화면을 만든다.

---

## 1. 배경

Copula는 지식 그래프 인터랙션이 핵심이며 `/api/copula/*` 엔드포인트도 다수 존재한다. 현재 `CopulaGraph.tsx`는 2D ReactFlow, 3D force graph, 필터, 클러스터, 인스펙터, 저장/공유/내보내기 액션이 한 파일에 집중되어 유지보수 리스크가 크다.

---

## 2. 구현 대상

| 영역 | 작업 |
|------|------|
| 라우팅 | `/engines/copula`와 `/copula` 경로 정리 |
| 페이지 | `CopulaGraphPage.tsx` 또는 기존 `CopulaGraph.tsx` 슬림화 |
| 데이터 | `copulaApi.graph`, health, search, gaps, analysis, clusters, snapshots, config |
| 그래프 | mode별 2D/3D renderer 분리 |
| 액션 | index, save snapshot, export, config source management |

---

## 3. 범위 외

- Copula Rust graph model 변경
- 3D 렌더링 라이브러리 교체
- WebAnalysis/Sponte/MUSE 화면 개편
- 대규모 graph 성능 최적화 알고리즘 변경

---

## 4. 아키텍처

```
GIDO/web/src/pages/
└── CopulaGraphPage.tsx

GIDO/web/src/components/copula/
├── CopulaToolbar.tsx
├── CopulaKpiStrip.tsx
├── CopulaFilterPanel.tsx
├── CopulaInspector.tsx
├── CopulaClusterPanel.tsx
├── renderers/
│   ├── ClassifiedFlowRenderer.tsx
│   ├── LargeGraph3dRenderer.tsx
│   └── AutoOrbitRenderer.tsx
└── hooks/
    ├── useCopulaGraphState.ts
    └── useCopulaActions.ts
```

---

## 5. UI 상세

| 영역 | 내용 |
|------|------|
| Toolbar | 저장, 공유, 임베딩 내보내기, 인덱싱, 필터 토글 |
| KPI Strip | nodes, edges, density, clusters, health |
| Filter Panel | node type, cluster, search, confidence |
| Renderer | classified 2D, large 3D, auto orbit 3D |
| Inspector | selected node detail + relationships |
| Cluster Panel | cluster list and layout map |
| Snapshots | list/save/diff entry |

---

## 6. 수용 기준

- `CopulaGraph.tsx`가 페이지 조립 수준으로 축소되거나 `CopulaGraphPage.tsx`로 대체된다.
- 2D/3D renderer가 별도 컴포넌트로 분리된다.
- toolbar dead buttons는 실제 mutation 또는 명시적 disabled 안내를 가진다.
- fallback graph는 명시적인 empty/loading/error 상태로 대체된다.
- `copulaApi` query/mutation 테스트가 주요 액션을 보호한다.
- 대상 테스트와 build가 통과한다.

