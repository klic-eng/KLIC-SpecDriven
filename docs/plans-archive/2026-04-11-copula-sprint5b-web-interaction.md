# Copula Sprint 5+: 웹 인터랙션 (Focus + Diff + 검색 + 투어)

> **목표**: S5 기본 그래프 뷰에 인터랙티브 기능 추가.
> Focus 모드, Diff 오버레이, 검색 하이라이트, 투어 모드, 사이드바 상세 정보.
>
> **기간**: 2주 | **의존성**: S5 (기본 렌더링) | **설계 참조**: [copula-design.md](./2026-04-11-gido-copula-design.md)
>
> **출처**: 아카이브 `knowledge-graph-sprint4b-interaction.md`에서 Copula 타입 체계에 맞게 변환.

---

## 작업 목록

### S5+-01: Focus 모드

**파일**: `GIDO/web/src/components/copula/hooks/useFocusMode.ts` (신규)

특정 노드의 1-hop neighborhood만 격리 표시:

```typescript
interface FocusState {
  centerNodeId: string | null;
  focusedNodeIds: Set<string>;
  focusedEdgeIds: Set<string>;
}

function useFocusMode(graph: GraphResponse) {
  const [focusState, setFocusState] = useState<FocusState>({
    centerNodeId: null,
    focusedNodeIds: new Set(),
    focusedEdgeIds: new Set(),
  });
  const [history, setHistory] = useState<string[]>([]); // 최대 50

  // 1. center 노드 + 1-hop 연결 노드만 필터
  // 2. 나머지 노드 opacity 20% (faded)
  // 3. 연결 엣지만 표시
  // 4. 뒤로 가기 스택
  // 5. ESC → Focus 해제
}
```

### S5+-02: Diff 오버레이

**파일**: `GIDO/web/src/components/copula/hooks/useDiffOverlay.ts` (신규)

`copula diff` 결과를 그래프 위에 시각적으로 오버레이:

```typescript
interface DiffState {
  changedNodeIds: string[];    // 빨강 ring + glow
  affectedNodeIds: string[];   // 주황 ring (1-hop)
  addedEdgeIds: string[];      // 초록 점선
  removedEdgeIds: string[];    // 빨강 파선
  unchangedStyle: NodeStyle;   // 기본 스타일
}

// API: GET /api/copula/diff?before=2026-04-10&after=2026-04-11
// 백엔드의 SnapshotManager.diff() 활용
```

**렌더링 전략**: topology + overlay 2단계 분리
1. Topology: Dagre 레이아웃 (그래프 구조 변경 시만 재계산)
2. Visual Overlay: diff 하이라이트 (O(n) 패스)

### S5+-03: 검색 하이라이트

**파일**: `GIDO/web/src/components/copula/hooks/useSearchHighlight.ts` (신규)

그래프 위에 검색 결과를 하이라이트:

```typescript
interface SearchHighlightState {
  query: string;
  matchedNodeIds: Map<string, number>;  // nodeId → score (0-1)
}

function useSearchHighlight(query: string, graph: GraphResponse) {
  // API: GET /api/copula/search?q={query}
  // score에 따른 ring 강도 3단계:
  // score ≥ 0.8 → 밝은 금색 ring (신뢰도 높음)
  // score ≥ 0.4 → 중간 금색 ring
  // score < 0.4 → 어두운 금색 ring
  // 나머지 → opacity 20% (faded)
}
```

### S5+-04: 투어 모드

**파일**: `GIDO/web/src/components/copula/hooks/useTourMode.ts` (신규)

커뮤니티별 순차 탐색:

```typescript
interface TourStep {
  nodeId: string;
  title: string;
  description: string;
  lesson?: string;     // 학습 포인트
}

interface TourState {
  steps: TourStep[];
  currentStepIdx: number;
  isPlaying: boolean;
}

function useTourMode(steps: TourStep[]) {
  // 현재 스텝의 노드만 활성화
  // 다음 스텝 노드를 반투명으로 미리 보여줌
  // lesson이 있으면 사이드바에 표시
  // 자동 재생: 3초 간격 (설정 가능)
  // 수동: ←/→ 키보드 네비게이션
  // Space → 일시정지/재생
  // ESC → 투어 종료
}
```

**투어 생성 로직** (백엔드):

```rust
/// GET /api/copula/tour?community=auth
/// 커뮤니티 내 노드를 의존성 순서로 정렬하여 투어 스텝 생성
pub async fn get_tour(community: &str, store: &CopulaStore) -> Vec<TourStep> {
    // 1. 커뮤니티 내 노드 수집
    // 2. DependsOn 엣지 기반 위상 정렬
    // 3. 각 노드에 대해 TourStep 생성
    //    - spec: 요구사항 설명 + 관련 규칙
    //    - experiment: 가설 + 결과 (Keep/Discard)
    //    - pattern: 패턴 설명 + 적용 사례
    //    - bug: 이슈 설명 + 해결 상태
}
```

### S5+-05: 사이드바 상세 정보

**파일**: `GIDO/web/src/components/copula/CopulaSidebar.tsx` (신규)

```tsx
function CopulaSidebar({ selectedNode }: { selectedNode: NodeResponse | null }) {
  if (!selectedNode) return <EmptyState />;

  return (
    <div className="w-80 border-l bg-white overflow-y-auto">
      {/* 공통 헤더 */}
      <div className="p-4 border-b">
        <NodeTypeBadge type={selectedNode.nodeType} />
        <h2>{selectedNode.label}</h2>
        <ConfidenceBar score={selectedNode.confidenceScore} type={selectedNode.confidence} />
        {selectedNode.tier && <TierBadge tier={selectedNode.tier} />}
      </div>

      {/* 노드 타입별 상세 */}
      <NodeDetailSwitch node={selectedNode} />

      {/* 연결 정보 */}
      <ConnectionsSection nodeId={selectedNode.id} />
    </div>
  );
}

// 노드 타입별 상세 정보:
//
// Spec:
//   - 요구사항 전문 (markdown 렌더링)
//   - 티어 배지 (색상)
//   - 상태 (draft/review/approved/implemented)
//   - 구현 코드 목록 (클릭 → Focus 모드)
//   - 관련 실험 결과
//
// Decision:
//   - 결정 내용
//   - 대안 정보
//   - 결정 근거
//
// Experiment:
//   - 가설
//   - 결과 (Keep/Discard/CRASH)
//   - 관련 스펙 요구사항
//
// Pattern:
//   - 패턴 설명
//   - 도메인 태그
//   - 적용 횟수
//
// Bug:
//   - 에러 타입
//   - 파일 경로
//   - 해결 상태 + 해결 방법
//
// Code:
//   - 파일 경로
//   - 함수 목록
//   - 관련 스펙 요구사항
//   - 테스트 상태
```

### S5+-06: 커뮤니티 뷰 전환

Overview ↔ Detail 2단계 내비게이션:

```typescript
// Overview: 각 Community를 하나의 큰 클러스터 노드로 축약
// 클러스터 간 엣지: 커뮤니티 간 엣지 집계 (개수 + 타입 분포)
// 클릭 → 해당 커뮤니티로 drill-in

// Detail: 커뮤니티 내 개별 노드 표시
// Portal 노드: 다른 커뮤니티와의 연결을 점선으로 표현
// 뒤로 가기 → Overview 복귀
```

### S5+-07: 필터 확장

S5의 기본 필터에 고급 필터 추가:

```tsx
// 기본 (S5에서 구현)
- 노드 타입 체크박스 (9종)
- 티어 필터 (MVP/Core/Product/RFP)
- 신뢰도 슬라이더

// 고급 (S5+에서 추가)
- 커뮤니티 필터: 특정 커뮤니티만 표시
- 엣지 타입 필터: DependsOn만 / Implements만 / 전체
- 시간 범위: 특정 기간에 추가/변경된 노드만
- 검색 필터: 텍스트 검색 → 매칭 노드만 하이라이트
```

---

## 수용 기준

- [ ] Focus 모드: 클릭 → 1-hop 노드만 활성, 나머지 faded
- [ ] Focus 모드: ESC → 전체 복귀
- [ ] Focus 모드: 1-hop 정확도 100%
- [ ] Diff 오버레이: 빨강(변경) / 주황(영향) / 초록(추가) / 빨강 파선(삭제)
- [ ] 검색 하이라이트: 3단계 금색 ring 강도
- [ ] 투어 모드: ←/→ 키보드 스텝 전환
- [ ] 투어 모드: Space 일시정지/재생
- [ ] 투어 모드: ESC 종료
- [ ] 사이드바: 노드 타입별 상세 정보 정상 표시
- [ ] 사이드바: 연결 노드 클릭 → Focus 모드 전환
- [ ] 커뮤니티 뷰: Overview ↔ Detail 전환
- [ ] 노드 100개 이상에서 인터랙션 지연 < 100ms
- [ ] `npm run build` 성공

---

## 파일 구조

```
GIDO/web/src/components/copula/
├── hooks/
│   ├── useFocusMode.ts          # ★ Focus 모드
│   ├── useDiffOverlay.ts        # ★ Diff 오버레이
│   ├── useSearchHighlight.ts    # ★ 검색 하이라이트
│   └── useTourMode.ts           # ★ 투어 모드
├── CopulaSidebar.tsx            # ★ 사이드바 상세 정보
├── FilterPanel.tsx              # 확장 (S5 기본 + S5+ 고급)
├── CommunityView.tsx            # ★ Overview/Detail 전환
└── ... (S5 파일들)
```

---

## 의존성

- **선행**: S5 (기본 그래프 렌더링, REST API)
- **후속**: 없음 (Copula 웹 기능 완성)
