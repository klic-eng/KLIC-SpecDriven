# Sprint 4b: 그래프 인터랙션 (Focus + Diff + 검색 + 투어)

> **기간**: 2주 | **출처**: UA dashboard 인터랙션 패턴
> **상태**: draft | **선행 조건**: Sprint 4 완료 (기본 그래프 렌더링)

## 목표

S4에서 구현한 기본 그래프 뷰에 인터랙티브 기능을 추가.
Focus 모드, Diff 오버레이, 검색 하이라이트, 투어 모드, 사이드바를 구현.

## 작업 목록

### S4b-01: Focus 모드 (S4-11에서 이동, V2 3에이전트 합의)

> **참고**: Ratio 지적 S4-11 코드가 S4에 포함되어 있으나 S4b로 이동이 명시됨.
> 전체 코드는 여기서 통합.

**파일**: `GIDO/web/src/components/graph/hooks/useFocusMode.ts`

```tsx
interface FocusState {
  centerNodeId: string | null;
  focusedNodeIds: Set<string>;
  focusedEdgeIds: Set<string>;
}

function useFocusMode(graph: GidoKnowledgeGraph) {
  const [focusState, setFocusState] = useState<FocusState>({
    centerNodeId: null,
    focusedNodeIds: new Set(),
    focusedEdgeIds: new Set(),
  });
  const [history, setHistory] = useState<string[]>([]); // 최대 50

  // center 노드 + 1-hop 연결 노드만 필터
  // 나머지 노드 opacity 20% (faded)
  // 연결 엣지만 표시
  // 뒤로 가기 스택
}
```

### S4b-02: Diff 오버레이

**파일**: `GIDO/web/src/components/graph/hooks/useDiffOverlay.ts`

UA Visual Overlay 패턴: topology + overlay 2단계 분리
1. Topology: Dagre 레이아웃 (그래프 구조 변경 시만 재계산)
2. Visual Overlay: diff 하이라이트 (O(n) 패스)

```tsx
interface DiffState {
  changedNodeIds: string[];    // 빨강 ring + glow
  affectedNodeIds: string[];   // 주황 ring (1-hop)
  unchangedStyle: NodeStyle;   // 기본 스타일
}

function useDiffOverlay(changedNodeIds: string[], graph: GidoKnowledgeGraph) {
  // 1-hop 확장으로 affected 계산
  // 스타일 매핑: changed → 빨강, affected → 주황, 나머지 → 기본
}
```

### S4b-03: 검색 하이라이트

**파일**: `GIDO/web/src/components/graph/hooks/useSearchHighlight.ts`

```tsx
interface SearchHighlightState {
  query: string;
  matchedNodeIds: Map<string, number>;  // nodeId → score (0-1)
}

function useSearchHighlight(query: string, graph: GidoKnowledgeGraph) {
  // S2 FuzzySearchEngine API 호출: GET /api/search?q={query}&type=all
  // score에 따른 ring 강도 3단계:
  // score < 0.2 → 밝은 금색 ring
  // score < 0.5 → 중간 금색 ring
  // score < 0.8 → 어두운 금색 ring
  // 나머지 → opacity 20% (faded)
}
```

### S4b-04: 투어 모드

**파일**: `GIDO/web/src/components/graph/hooks/useTourMode.ts`

```tsx
interface TourState {
  steps: TourStep[];
  currentStepIdx: number;
  isPlaying: boolean;
}

function useTourMode(tour: TourStep[]) {
  // 현재 스텝의 노드만 활성화
  // 다음 스텝 노드를 반투명으로 미리 보여줌
  // lesson이 있으면 사이드바에 표시
  // 자동 재생: 3초 간격 (설정 가능)
  // 수동: ←/→ 키보드 네비게이션
}
```

### S4b-05: 사이드바 상세 정보

**파일**: `GIDO/web/src/components/graph/Sidebar.tsx`

```tsx
function GraphSidebar({ selectedNode }: { selectedNode: GidoNode | null }) {
  // 노드 타입별 상세 정보 표시:
  //
  // SpecNode:
  //   - 요구사항 전문 (markdown 렌더링)
  //   - 티어 배지 (색상)
  //   - 상태 (draft/review/approved/implemented)
  //   - 구현 코드 목록 (클릭 → Focus 모드)
  //
  // CodeNode:
  //   - 파일 경로 (클릭 → Zed 열기)
  //   - 함수 목록
  //   - 관련 스펙 요구사항
  //   - 테스트 상태 (녹색/빨간색)
  //
  // TestNode:
  //   - 테스트 대상 스펙
  //   - 마지막 실행 결과
  //   - 커버리지 %
}
```

### S4b-06: 노드 타입 필터 확장

S4의 4개 카테고리를 6개로 확장 + 고급 필터:

```tsx
// 기본 카테고리
const categories = {
  spec: { types: ["spec", "requirement"], color: "blue", label: "스펙" },
  code: { types: ["codeFile", "codeFunction"], color: "gray", label: "코드" },
  test: { types: ["test"], color: "green", label: "테스트" },
  config: { types: ["config"], color: "yellow", label: "설정" },
};

// 고급 필터 (추가)
// - 티어 필터: MVP만 / Core+ / 전체
// - 상태 필터: draft / review / approved / implemented
// - 엣지 타입 필터: implements만 / tested_by만 / 전체
```

### S4b-07: 미니맵 + 뷰 컨트롤

```tsx
// React Flow 미니맵
<MiniMap
  nodeColor={(n) => tierColors[n.data?.tier] || "#6b7280"}
  maskColor="rgba(0,0,0,0.3)"
/>

// 줌 적응형 레벨 오브 디테일
// zoom < 0.3: 노드 ID만 표시
// zoom 0.3-0.7: ID + 아이콘
// zoom > 0.7: ID + 이름 + 티어 배지
```

## 검증 기준

- [ ] Focus 모드에서 1-hop 정확도 100%
- [ ] Diff 오버레이가 빨강/주황 색상 정상 표시
- [ ] 검색 하이라이트가 3단계 강도로 정상 표시
- [ ] 투어 모드가 ←/→ 키보드로 스텝 전환
- [ ] 사이드바가 노드 타입별 상세 정보 정상 표시
- [ ] 노드 100개 이상에서 인터랙션 지연 < 100ms
- [ ] `npm run build` 성공 (Vite 프로덕션 빌드)

## 의존성

- **선행**: Sprint 4 (기본 그래프 렌더링)
- **후속**: Sprint 5 (도메인 뷰에서 투어/검색 재사용)

## 파일 구조

```
GIDO/web/src/components/graph/
├── hooks/
│   ├── useFocusMode.ts          # ★ Focus 모드
│   ├── useDiffOverlay.ts        # ★ Diff 오버레이
│   ├── useSearchHighlight.ts    # ★ 검색 하이라이트
│   └── useTourMode.ts           # ★ 투어 모드
├── Sidebar.tsx                  # ★ 사이드바
└── FilterPanel.tsx              # ★ 확장 필터
```
