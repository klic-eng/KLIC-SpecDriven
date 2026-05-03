# 4대 시각화 요소 + 통합 계약

## 4대 시각화 요소

### ApexCharts 데이터 차트

| 용도 | 차트 유형 | 모듈 |
|------|----------|------|
| 기능별 코드량 비교 | 수평 바 | M1 |
| 이벤트 흐름 타임라인 | 라인 | M3 |
| 성능 비교 | 그룹 바 | M5 |
| 테스트 커버리지 | 히트맵/도넛 | M7 |
| 빌드 파이프라인 | 타임라인 | M9 |
| 모듈별 복잡도 | 레이더 | M11 |

### Vis-network 인터랙티브 아키텍처 맵

| 모듈 | 맵 유형 | 노드 수 |
|------|---------|---------|
| M2 | 전체 개요 | 5~10 |
| M4 | 경계 맵 (내부↔외부) | 8~15 |
| M6 | 인증 흐름 | 6~12 |
| M8 | 영향 범위 | 전체 |
| M10 | 확장 지점 | 전체 |
| M11 | 풀 맵 (전체 통합) | 전체 |

- 노드 클릭 → Tippy 팝업 (파일명, 줄 수, 역할, 의존성)
- 엣지 두께 = 호출 빈도 (weight)
- 레이어 토글 체크박스 (코어/인프라/외부/테스트)
- 노드 색상 = Group Chat 액터 색상과 통일

### Group Chat 시뮬레이션

컴포넌트가 "사람처럼" 대화하는 형식으로 데이터 흐름을 보여준다.

- 각 컴포넌트 = 고유 색상 + 아이콘 (Vis-network 색상과 동일)
- Anime.js 타이핑 효과 (한 글자씩, 300ms 간격)
- 재생/일시정지/다시재생 컨트롤
- 각 메시지에 Tippy 툴팁: 실제 코드 `파일:라인` 표시
- 한국어 대화, 기술 용어에 용어집 툴팁

### Fullpage.js 수직 + 수평 슬라이드

- **수직** (↑↓): 모듈 간 전환. 우측 도트 네비게이션
- **수평** (←→): 모듈 내 슬라이드 전환. 하단 도트 + 좌우 화살표
- `controlArrows: true` — 좌우 화살표 버튼 표시
- `slidesNavigation: true` — 하단 슬라이드 도트 표시
- `loopHorizontal: false` — 마지막→첫 슬라이드 순환 안 함
- 모바일: 좌우 스와이프 = 슬라이드 전환, 상하 스와이프 = 모듈 전환
- `scrollOverflow: true` — 슬라이드 내용이 화면보다 길면 내부 스크롤

## 통합 계약 — 파일 간 인터페이스 (CRITICAL)

**병렬 에이전트로 빌드할 때 이 계약이 유일한 진실이다.**
모든 파일은 이 계약의 스키마와 명명 규칙을 정확히 따라야 한다.

### data.js 스키마 (정확히 이 구조)

```javascript
const APP_DATA = {
  meta: { project: "string", theme: "string", generatedAt: "string" },

  modules: [
    { id: "m1", title: "string", subtitle: "string", metaphor: "string", skip: false }
  ],

  // 단수형 archMap — 하나의 전역 아키텍처 맵
  archMap: {
    nodes: [
      { id: "node_id", label: "표시명", group: "core",
        file: "src/path.rs", lines: 123, role: "한국어 역할 설명",
        overview: "상세 설명", tags: ["tag1"], extensible: false }
    ],
    edges: [
      { from: "node_a", to: "node_b", weight: 3, label: "관계 설명" }
    ],
    groups: {
      core:     { color: "#60a5fa", label: "핵심" },
      analysis: { color: "#34d399", label: "분석" },
      external: { color: "#fb923c", label: "외부" },
      infra:    { color: "#fbbf24", label: "인프라" }
    }
  },

  // chats[].id 는 HTML의 data-chat-id 와 매칭
  chats: [
    {
      id: "chat-m1-user-journey",    // ← HTML: data-chat-id="chat-m1-user-journey"
      module: "m1",
      title: "대화 제목",
      messages: [
        { actor: "컴포넌트명", color: "#hex", msg: "대사", file: "src/path.rs" }
      ]
    }
  ],

  // charts[].id 는 HTML의 data-chart-id 와 매칭
  charts: [
    {
      id: "chart-m1-code-volume",    // ← HTML: data-chart-id="chart-m1-code-volume"
      module: "m1",
      type: "bar",                   // bar | radar | donut | line
      title: "차트 제목",
      data: {
        categories: ["A", "B", "C"],
        series: [
          { name: "시리즈명", values: [10, 20, 30] }
        ]
      }
    }
  ]
};
```

### index.html 컨테이너 규칙

```html
<!-- 차트: data-chart-id = data.js charts[].id (정확히 일치) -->
<div class="chart-container" data-chart-id="chart-m1-code-volume"></div>

<!-- 채팅: data-chat-id = data.js chats[].id (정확히 일치) -->
<div class="module-chat" data-chat-id="chat-m1-user-journey"></div>

<!-- 아키텍처 맵: id 속성 필수, class="arch-map" -->
<div class="arch-map" id="arch-map-overview"></div>

<!-- 정적 채팅 HTML은 넣지 않는다 — JS가 data.js에서 동적 렌더링 -->
```

### app.js 연결 로직 (정확히 이 패턴)

```javascript
// 차트 연결
document.querySelectorAll('[data-chart-id]').forEach(function(el) {
  var chartDef = APP_DATA.charts.find(function(c) { return c.id === el.getAttribute('data-chart-id'); });
  if (chartDef) renderChart(el.id || (el.id = 'c-' + chartDef.id), chartDef);
});

// 채팅 연결
document.querySelectorAll('[data-chat-id]').forEach(function(el) {
  var chatDef = APP_DATA.chats.find(function(c) { return c.id === el.getAttribute('data-chat-id'); });
  if (chatDef) renderChat(el.id || (el.id = 'ch-' + chatDef.id), chatDef);
});

// 아키텍처 맵 연결
document.querySelectorAll('.arch-map[id]').forEach(function(el) {
  renderArchMap(el.id, APP_DATA.archMap.nodes, APP_DATA.archMap.edges, APP_DATA.archMap.groups);
});
```

### components.js 함수 시그니처

```javascript
function getThemeMode()     → 'dark' | 'light'
function renderArchMap(containerId, nodes[], edges[], groups{})  → vis.Network
function renderChat(containerId, chatDef)   → void   // chatDef = { id, title, messages[] }
function renderChart(containerId, chartDef) → ApexCharts  // chartDef = { type, title, data }
function renderTranslation(containerId)     → void
function registerComponent(type, id)        → void   // 테마 전환 시 재렌더링 대상 등록
function rerenderAllComponents()            → void
```

### interactions.js 필수 exports

```javascript
var FULLPAGE_CALLBACKS = {
  onLeave(origin, dest, dir),
  onSlideLeave(section, origin, dest, dir),
  afterSlideLoad(section, origin, dest, dir),
  afterLoad(origin, dest, dir)
};

function initializeTippy()           → void
function renderAllVisibleElements()  → void
function triggerChatAutoplay(slideEl) → void
function pauseChatsInSlide(slideEl)  → void
```

### course.css 필수 클래스

```
.slide-content        — 슬라이드 내 콘텐츠 래퍼 (max-width: 900px, 세로 중앙)
.module-metaphor      — 은유 배지
.module-chat          — 채팅 시뮬레이션 컨테이너
.chat-bubble          — 채팅 메시지 버블
.chat-actor           — 채팅 액터 이름
.chart-container      — ApexCharts 컨테이너 (min-height: 350px)
.arch-map             — Vis-network 컨테이너 (height: 500px)
.translation-block    — 코드↔한국어 그리드 (2열)
.translation-code     — 좌측 코드 패널
.translation-korean   — 우측 한국어 패널
.callout              — 콜아웃 박스 (--info, --success, --warning)
.data-table           — 데이터 테이블
.theme-toggle         — 다크모드 토글 버튼
```
