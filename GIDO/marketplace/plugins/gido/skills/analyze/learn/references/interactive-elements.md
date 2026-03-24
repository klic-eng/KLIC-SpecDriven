# Interactive Elements Reference — v2

4대 시각화 요소 + 코드 번역 + 용어집 툴팁 + 100개 CSS 컴포넌트 카탈로그.
퀴즈는 v2에서 삭제됨.

## Table of Contents

### Part A: 4대 시각화 (상세 구현)
1. [Vis-network 아키텍처 맵](#1-vis-network-아키텍처-맵)
2. [Group Chat 시뮬레이션](#2-group-chat-시뮬레이션)
3. [ApexCharts 데이터 차트](#3-apexcharts-데이터-차트)
4. [Fullpage.js 섹션](#4-fullpagejs-섹션)

### Part B: 콘텐츠 요소
5. [코드↔한국어 번역 블록](#5-코드한국어-번역-블록)
6. [용어집 Tippy 툴팁](#6-용어집-tippy-툴팁)
7. [콜아웃 박스](#7-콜아웃-박스)
8. [Reduced Motion 대응](#8-reduced-motion-대응)

### Part C: CSS 컴포넌트 카탈로그 (100개)
9. [입문: 기본 UI 및 인터랙션 (1-20)](#9-입문-기본-ui-및-인터랙션)
10. [중급: 폼 입력 및 데이터 처리 (21-40)](#10-중급-폼-입력-및-데이터-처리)
11. [고급: 데이터 시각화 및 대시보드 (41-60)](#11-고급-데이터-시각화-및-대시보드)
12. [실전: 미디어 및 인터랙티브 요소 (61-80)](#12-실전-미디어-및-인터랙티브-요소)
13. [심화: 유틸리티 및 특수 UI (81-100)](#13-심화-유틸리티-및-특수-ui)

---

# Part A: 4대 시각화 (상세 구현)

---

## 1. Vis-network 아키텍처 맵

### 1.1 6단계 맵 유형별 상세 옵션

#### M2 개요 맵 (Overview)

```javascript
function renderOverviewMap(containerId) {
  const options = {
    layout: {
      hierarchical: {
        direction: 'UD',           // 위→아래
        sortMethod: 'directed',
        levelSeparation: 120,
        nodeSpacing: 180,
        treeSpacing: 200
      }
    },
    physics: { enabled: false },
    groups: {
      core:     { color: { background: '#60a5fa20', border: '#60a5fa' }, shape: 'box', borderWidth: 2 },
      infra:    { color: { background: '#fbbf2420', border: '#fbbf24' }, shape: 'database', borderWidth: 2 },
      external: { color: { background: '#fb923c20', border: '#fb923c' }, shape: 'diamond', borderWidth: 2 },
      test:     { color: { background: '#34d39920', border: '#34d399' }, shape: 'ellipse', borderWidth: 2 }
    },
    nodes: {
      font: { size: 14, face: 'var(--font-body)', color: '#e2e8f0' },
      margin: { top: 10, bottom: 10, left: 15, right: 15 },
      shadow: { enabled: true, color: 'rgba(0,0,0,0.2)', size: 6 }
    },
    edges: {
      arrows: { to: { enabled: true, scaleFactor: 0.8 } },
      color: { color: '#475569', highlight: '#94a3b8', hover: '#94a3b8' },
      font: { size: 11, color: '#94a3b8', align: 'middle', strokeWidth: 3, strokeColor: '#0f172a' },
      smooth: { type: 'cubicBezier', roundness: 0.4 }
    },
    interaction: {
      hover: true,
      tooltipDelay: 200,
      zoomView: true,
      dragView: true,
      navigationButtons: false
    }
  };
  // 노드 5~10개만 필터 (핵심 액터)
  const filteredNodes = APP_DATA.archMap.nodes.filter(n => n.overview === true);
  return createNetwork(containerId, filteredNodes, options);
}
```

#### M4 경계 맵 (Boundary)

```javascript
function renderBoundaryMap(containerId) {
  const options = {
    layout: {
      hierarchical: {
        direction: 'LR',           // 좌→우 (내부→외부 흐름)
        sortMethod: 'directed',
        levelSeparation: 200
      }
    },
    // 내부/외부 영역 시각 구분
    nodes: {
      font: { size: 14, color: '#e2e8f0' },
      margin: 12
    },
    edges: {
      smooth: { type: 'curvedCW', roundness: 0.2 },
      dashes: false  // 외부 연결은 점선으로 오버라이드
    }
  };

  // 외부 엣지는 점선 처리
  const edges = APP_DATA.archMap.edges.map(e => {
    const toNode = APP_DATA.archMap.nodes.find(n => n.id === e.to);
    return {
      ...e,
      dashes: toNode && toNode.group === 'external' ? [5, 5] : false,
      color: toNode && toNode.group === 'external'
        ? { color: '#fb923c80', highlight: '#fb923c' }
        : { color: '#475569', highlight: '#94a3b8' }
    };
  });

  return createNetwork(containerId, APP_DATA.archMap.nodes, options, edges);
}
```

#### M6 인증 흐름 맵 (Auth Flow)

```javascript
function renderAuthFlowMap(containerId) {
  const options = {
    layout: {
      hierarchical: {
        direction: 'LR',
        levelSeparation: 160,
        sortMethod: 'directed'
      }
    },
    nodes: {
      font: { size: 13, color: '#e2e8f0' }
    },
    edges: {
      smooth: { type: 'cubicBezier' },
      font: { size: 10, color: '#f87171' },
      // 인증 경로 강조: 빨간색 엣지
      color: { color: '#f8717180', highlight: '#f87171' }
    }
  };

  // 인증 관련 노드만 필터
  const authNodes = APP_DATA.archMap.nodes.filter(n =>
    n.tags && n.tags.some(t => ['auth', 'session', 'middleware', 'token'].includes(t))
  );
  const authNodeIds = new Set(authNodes.map(n => n.id));
  const authEdges = APP_DATA.archMap.edges.filter(e =>
    authNodeIds.has(e.from) || authNodeIds.has(e.to)
  );

  return createNetwork(containerId, authNodes, options, authEdges);
}
```

#### M8 영향 범위 맵 (Blast Radius)

```javascript
function renderBlastRadiusMap(containerId, failNodeId) {
  const options = {
    layout: { randomSeed: 42 },    // 물리 엔진으로 자유 배치
    physics: {
      enabled: true,
      stabilization: { iterations: 100 },
      barnesHut: { gravitationalConstant: -3000, springLength: 150 }
    }
  };

  const network = createNetwork(containerId, APP_DATA.archMap.nodes, options);

  // 장애 전파 애니메이션
  function animateBlastRadius(sourceId) {
    const visited = new Set();
    const queue = [{ id: sourceId, depth: 0 }];

    function step() {
      if (queue.length === 0) return;
      const { id, depth } = queue.shift();
      if (visited.has(id)) { step(); return; }
      visited.add(id);

      // 노드를 빨간색으로 변경 (깊이에 따라 투명도)
      const opacity = Math.max(0.3, 1 - depth * 0.15);
      network.body.data.nodes.update({
        id: id,
        color: {
          background: `rgba(248, 113, 113, ${opacity})`,
          border: '#f87171'
        },
        font: { color: '#fff' }
      });

      // 연결된 노드를 큐에 추가
      APP_DATA.archMap.edges
        .filter(e => e.from === id)
        .forEach(e => queue.push({ id: e.to, depth: depth + 1 }));

      setTimeout(step, 400);  // 400ms 간격으로 전파
    }

    step();
  }

  // 노드 클릭 시 장애 시뮬레이션
  network.on('click', (params) => {
    if (params.nodes.length > 0) {
      // 리셋
      APP_DATA.archMap.nodes.forEach(n => {
        network.body.data.nodes.update({
          id: n.id,
          color: {
            background: APP_DATA.archMap.groups[n.group].color + '20',
            border: APP_DATA.archMap.groups[n.group].color
          }
        });
      });
      animateBlastRadius(params.nodes[0]);
    }
  });

  return network;
}
```

#### M10 확장 지점 맵 (Extension Points)

```javascript
function renderExtensionMap(containerId) {
  const options = {
    layout: {
      hierarchical: { direction: 'UD', levelSeparation: 130 }
    },
    physics: { enabled: false }
  };

  // 확장 가능 노드에 별표 아이콘
  const nodes = APP_DATA.archMap.nodes.map(n => ({
    ...n,
    shape: n.extensible ? 'star' : 'box',
    size: n.extensible ? 25 : undefined,
    color: n.extensible
      ? { background: '#34d39940', border: '#34d399' }
      : { background: APP_DATA.archMap.groups[n.group].color + '20',
          border: APP_DATA.archMap.groups[n.group].color },
    label: n.extensible ? `⭐ ${n.label}` : n.label
  }));

  return createNetwork(containerId, nodes, options);
}
```

#### M11 풀 맵 (Full Architecture)

```javascript
function renderFullMap(containerId) {
  // M2~M10의 모든 노드 통합
  const options = {
    layout: {
      hierarchical: {
        direction: 'UD',
        sortMethod: 'hubsize',
        levelSeparation: 100,
        nodeSpacing: 120
      }
    },
    physics: { enabled: false },
    interaction: {
      hover: true,
      zoomView: true,
      dragView: true,
      multiselect: true          // 다중 선택 허용
    }
  };

  const network = createNetwork(containerId, APP_DATA.archMap.nodes, options);

  // 줌 레벨에 따라 라벨 크기 자동 조절
  network.on('zoom', (params) => {
    const scale = params.scale;
    const fontSize = Math.max(8, Math.min(16, 14 / scale));
    APP_DATA.archMap.nodes.forEach(n => {
      network.body.data.nodes.update({ id: n.id, font: { size: fontSize } });
    });
  });

  return network;
}
```

### 1.2 공통 헬퍼

```javascript
function createNetwork(containerId, nodeData, options, edgeData) {
  const groups = APP_DATA.archMap.groups;

  const nodes = new vis.DataSet(nodeData.map(n => ({
    id: n.id,
    label: n.label || n.id,
    group: n.group,
    color: n.color || {
      background: groups[n.group].color + '20',
      border: groups[n.group].color,
      highlight: { background: groups[n.group].color + '40', border: groups[n.group].color }
    },
    font: n.font || { color: '#e2e8f0', size: 14 },
    shape: n.shape || 'box',
    borderWidth: n.borderWidth || 2,
    margin: n.margin || 10,
    ...(n.size ? { size: n.size } : {})
  })));

  const edges = new vis.DataSet(
    (edgeData || APP_DATA.archMap.edges)
      .filter(e => nodes.get(e.from) && nodes.get(e.to))
      .map(e => ({
        from: e.from, to: e.to,
        label: e.label || '',
        width: e.width || e.weight || 1,
        arrows: e.arrows || 'to',
        dashes: e.dashes || false,
        color: e.color || { color: '#475569', highlight: '#94a3b8' },
        font: e.font || { size: 11, color: '#94a3b8', align: 'middle' },
        smooth: e.smooth || { type: 'cubicBezier', roundness: 0.4 }
      }))
  );

  const container = document.getElementById(containerId);
  const network = new vis.Network(container, { nodes, edges }, options);

  // 공통: 노드 클릭 → Tippy 팝업
  network.on('click', (params) => {
    if (params.nodes.length > 0) {
      const nodeData = APP_DATA.archMap.nodes.find(n => n.id === params.nodes[0]);
      if (nodeData) showNodePopup(container, params.pointer.DOM, nodeData);
    }
  });

  return network;
}
```

### 1.3 노드 팝업 CSS

```css
@layer custom {
  .node-popup-wrap {
    position: fixed;
    z-index: 1000;
    pointer-events: none;
    transform: translateX(-50%) translateY(-100%);
  }
  .node-popup {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    padding: var(--space-3) var(--space-4);
    box-shadow: var(--shadow-lg);
    font-size: var(--text-sm);
    min-width: 200px;
    max-width: 300px;
  }
  .node-popup strong {
    display: block;
    font-size: var(--text-base);
    margin-bottom: var(--space-1);
  }
  .node-popup .node-file {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    color: var(--color-primary);
    margin-bottom: var(--space-1);
  }
  .node-popup .node-lines {
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }
  .node-popup .node-role {
    margin-top: var(--space-2);
    color: var(--color-text-secondary);
    line-height: 1.4;
  }
  .node-popup .node-deps {
    margin-top: var(--space-2);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }

  /* 다크모드 */
  [data-theme="dark"] .node-popup {
    background: var(--color-surface);
    border-color: var(--color-border);
  }

  /* 맵 컨테이너 */
  .arch-map-container {
    background: var(--color-surface);
    border-radius: var(--radius-lg);
    padding: var(--space-4);
    box-shadow: var(--shadow-md);
    margin: var(--space-6) 0;
  }
  .arch-map {
    border-radius: var(--radius-md);
    background: #0f172a;
  }
  .arch-map-controls {
    display: flex;
    gap: var(--space-4);
    margin-bottom: var(--space-3);
    font-size: var(--text-sm);
    flex-wrap: wrap;
  }
  .arch-map-controls label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    cursor: pointer;
    color: var(--color-text-secondary);
  }
  .arch-map-controls input[type="checkbox"] {
    accent-color: var(--color-primary);
  }

  /* 맵 컨트롤 힌트 */
  .arch-map-hint {
    text-align: center;
    font-size: var(--text-xs);
    color: var(--color-text-muted);
    margin-top: var(--space-2);
  }
}
```

### 1.4 다크모드 색상 대응

```javascript
// 테마 변경 시 맵 노드 색상 업데이트
document.addEventListener('themeChanged', () => {
  const isDark = document.documentElement.getAttribute('data-theme') === 'dark';
  const fontColor = isDark ? '#e2e8f0' : '#1e293b';
  const bgSuffix = isDark ? '20' : '15';
  const mapBg = isDark ? '#0f172a' : '#f8fafc';

  // 모든 맵 배경색 변경
  document.querySelectorAll('.arch-map').forEach(el => {
    el.style.background = mapBg;
  });

  // 노드 폰트색 업데이트 (각 네트워크 인스턴스에서)
  // networks는 전역 Map에 저장됨
  if (window._archNetworks) {
    window._archNetworks.forEach((network) => {
      APP_DATA.archMap.nodes.forEach(n => {
        network.body.data.nodes.update({
          id: n.id,
          font: { color: fontColor },
          color: {
            background: APP_DATA.archMap.groups[n.group].color + bgSuffix,
            border: APP_DATA.archMap.groups[n.group].color
          }
        });
      });
    });
  }
});
```

### 1.5 레이어 토글

```javascript
function initArchMapFilters(containerId, network) {
  const wrap = document.getElementById(containerId).closest('.arch-map-container');
  if (!wrap) return;

  // 네트워크 인스턴스 글로벌 저장 (다크모드 연동용)
  if (!window._archNetworks) window._archNetworks = new Map();
  window._archNetworks.set(containerId, network);

  wrap.querySelectorAll('[data-group]').forEach(cb => {
    cb.addEventListener('change', () => {
      const active = new Set(
        Array.from(wrap.querySelectorAll('[data-group]:checked'))
          .map(c => c.dataset.group)
      );
      APP_DATA.archMap.nodes.forEach(node => {
        network.body.data.nodes.update({
          id: node.id,
          hidden: !active.has(node.group)
        });
      });
      // 숨겨진 노드의 엣지도 자동으로 숨겨짐 (Vis-network 내장)
    });
  });
}
```

---

## 2. Group Chat 시뮬레이션

### 2.1 HTML

```html
<div class="module-chat" data-chat-id="auth-flow">
  <div class="chat-header">
    <span class="chat-title">로그인 요청이 들어오면</span>
    <span class="chat-count">4개 메시지</span>
  </div>
  <div class="chat-messages"></div>
  <div class="chat-controls">
    <button class="btn btn--sm btn--ghost chat-replay" aria-label="다시 재생">▶ 다시 재생</button>
    <button class="btn btn--sm btn--ghost chat-pause" aria-label="일시정지">⏸ 일시정지</button>
    <div class="chat-speed">
      <label>속도:</label>
      <select class="chat-speed-select">
        <option value="0.5">느리게</option>
        <option value="1" selected>보통</option>
        <option value="2">빠르게</option>
        <option value="0">즉시</option>
      </select>
    </div>
  </div>
</div>
```

### 2.2 CSS

```css
@layer custom {
  .module-chat {
    background: var(--color-surface);
    border-radius: var(--radius-lg);
    padding: var(--space-6);
    box-shadow: var(--shadow-md);
    max-width: 600px;
    margin: var(--space-8) auto;
    border: 1px solid var(--color-border-light);
  }
  .chat-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-weight: 700;
    margin-bottom: var(--space-4);
    padding-bottom: var(--space-3);
    border-bottom: 1px solid var(--color-border-light);
  }
  .chat-count {
    font-size: var(--text-xs);
    color: var(--color-text-muted);
    font-weight: 400;
  }
  .chat-messages {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-height: 200px;
    max-height: 500px;
    overflow-y: auto;
    scroll-behavior: smooth;
    padding-right: var(--space-2);
  }
  .chat-messages::-webkit-scrollbar { width: 4px; }
  .chat-messages::-webkit-scrollbar-thumb {
    background: var(--color-border);
    border-radius: var(--radius-full);
  }
  .chat-bubble {
    max-width: 85%;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
    line-height: 1.6;
    opacity: 0;
    transform: translateY(10px);
    transition: opacity 0.3s var(--ease-out), transform 0.3s var(--ease-out);
  }
  .chat-bubble.visible { opacity: 1; transform: translateY(0); }
  .chat-bubble.left { align-self: flex-start; border-top-left-radius: 4px; }
  .chat-bubble.right { align-self: flex-end; border-top-right-radius: 4px; }
  .chat-actor {
    font-weight: 700;
    font-size: var(--text-xs);
    font-family: var(--font-mono);
    letter-spacing: 0.02em;
    margin-bottom: var(--space-1);
  }
  .chat-text {
    min-height: 1.2em;
  }
  .chat-cursor {
    display: inline-block;
    width: 2px;
    height: 1em;
    background: currentColor;
    animation: blink 0.7s step-end infinite;
    vertical-align: text-bottom;
    margin-left: 1px;
  }
  @keyframes blink { 50% { opacity: 0; } }
  .chat-file-ref {
    font-size: var(--text-xs);
    opacity: 0.5;
    margin-top: var(--space-1);
    font-family: var(--font-mono);
  }
  .chat-controls {
    margin-top: var(--space-4);
    display: flex;
    gap: var(--space-3);
    justify-content: center;
    align-items: center;
    flex-wrap: wrap;
  }
  .chat-speed {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }
  .chat-speed-select {
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    color: var(--color-text);
    font-size: var(--text-xs);
  }

  /* 모바일 */
  @media (max-width: 480px) {
    .module-chat { padding: var(--space-4); }
    .chat-bubble { max-width: 95%; }
  }
}
```

### 2.3 JS (완전판)

```javascript
function renderChat(containerEl, chatId) {
  const chat = APP_DATA.chats.find(c => c.id === chatId);
  if (!chat) return;

  const messagesEl = containerEl.querySelector('.chat-messages');
  const speedSelect = containerEl.querySelector('.chat-speed-select');
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  let currentIndex = 0;
  let paused = false;
  let currentAnim = null;
  let speed = 1;

  // 속도 변경
  if (speedSelect) {
    speedSelect.addEventListener('change', () => {
      speed = parseFloat(speedSelect.value);
    });
  }

  function getTypingDuration(text) {
    if (speed === 0 || prefersReducedMotion) return 0;
    return (text.length * 50) / speed;  // 기본 50ms/글자
  }

  function scrollToBottom() {
    messagesEl.scrollTo({
      top: messagesEl.scrollHeight,
      behavior: prefersReducedMotion ? 'auto' : 'smooth'
    });
  }

  function playMessages() {
    if (currentIndex >= chat.messages.length || paused) return;
    const msg = chat.messages[currentIndex];
    const isLeft = currentIndex % 2 === 0;

    const bubble = document.createElement('div');
    bubble.className = `chat-bubble ${isLeft ? 'left' : 'right'}`;
    bubble.style.borderLeft = `3px solid ${msg.color}`;
    bubble.style.background = msg.color + '12';

    bubble.innerHTML = `
      <div class="chat-actor" style="color:${msg.color}">${msg.actor}</div>
      <div class="chat-text">${speed === 0 || prefersReducedMotion ? msg.msg : '<span class="chat-cursor"></span>'}</div>
      ${msg.file ? `<div class="chat-file-ref">${msg.file}</div>` : ''}
    `;
    messagesEl.appendChild(bubble);

    // Tippy 툴팁 (파일 참조)
    if (msg.file) {
      tippy(bubble, {
        content: `📁 <code>${msg.file}</code>`,
        placement: 'top',
        theme: 'dark',
        allowHTML: true,
        appendTo: document.body
      });
    }

    // 표시 + 스크롤
    requestAnimationFrame(() => {
      bubble.classList.add('visible');
      scrollToBottom();

      const duration = getTypingDuration(msg.msg);

      if (duration === 0) {
        // 즉시 표시
        currentIndex++;
        setTimeout(playMessages, 200);
        return;
      }

      // 타이핑 애니메이션
      const textEl = bubble.querySelector('.chat-text');
      const chars = msg.msg.split('');
      let charIdx = 0;

      currentAnim = anime({
        targets: {},
        duration: duration,
        easing: 'linear',
        update: (anim) => {
          const progress = Math.floor((anim.progress / 100) * chars.length);
          if (progress > charIdx) {
            textEl.innerHTML = chars.slice(0, progress).join('') + '<span class="chat-cursor"></span>';
            charIdx = progress;
            scrollToBottom();
          }
        },
        complete: () => {
          textEl.textContent = msg.msg;
          currentIndex++;
          const delay = Math.max(200, 600 / speed);
          setTimeout(playMessages, delay);
        }
      });
    });
  }

  // 컨트롤
  containerEl.querySelector('.chat-replay').addEventListener('click', () => {
    if (currentAnim) currentAnim.pause();
    currentIndex = 0;
    paused = false;
    messagesEl.innerHTML = '';
    playMessages();
  });

  containerEl.querySelector('.chat-pause').addEventListener('click', () => {
    paused = !paused;
    const btn = containerEl.querySelector('.chat-pause');
    btn.textContent = paused ? '▶ 계속' : '⏸ 일시정지';
    if (!paused) playMessages();
    if (paused && currentAnim) currentAnim.pause();
    if (!paused && currentAnim) currentAnim.play();
  });

  // 터치 스와이프로 다시 재생 (모바일)
  let touchStartY = 0;
  containerEl.addEventListener('touchstart', (e) => {
    touchStartY = e.touches[0].clientY;
  }, { passive: true });
  containerEl.addEventListener('touchend', (e) => {
    const diff = touchStartY - e.changedTouches[0].clientY;
    if (diff > 50) {
      // 위로 스와이프 → 다시 재생
      containerEl.querySelector('.chat-replay').click();
    }
  }, { passive: true });

  return { play: playMessages };
}
```

### 2.4 긴 대화 처리

10개 이상 메시지일 때:
```javascript
// 15개 이상이면 오래된 버블 서서히 사라짐
if (messagesEl.children.length > 12) {
  const oldest = messagesEl.firstElementChild;
  oldest.style.opacity = '0';
  oldest.style.transform = 'translateY(-10px)';
  setTimeout(() => oldest.remove(), 300);
}
```

---

## 3. ApexCharts 데이터 차트

### 3.1 6종 차트별 상세 옵션

#### 수평 바 차트 (M1 코드량)

```javascript
function renderBarChart(containerId, chartData) {
  return new ApexCharts(document.getElementById(containerId), {
    chart: { type: 'bar', height: 300, background: 'transparent', toolbar: { show: false } },
    plotOptions: {
      bar: {
        horizontal: true,
        borderRadius: 6,
        barHeight: '60%',
        distributed: true   // 각 바에 다른 색상
      }
    },
    colors: Object.values(APP_DATA.archMap.groups).map(g => g.color),
    xaxis: {
      categories: chartData.data.categories,
      labels: { style: { fontSize: '12px' } }
    },
    yaxis: { labels: { style: { fontSize: '13px', fontFamily: 'var(--font-mono)' } } },
    series: chartData.data.series,
    dataLabels: { enabled: true, style: { fontSize: '12px' }, formatter: (val) => val + '줄' },
    tooltip: { y: { formatter: (val) => val + '줄' } },
    legend: { show: false },
    grid: { borderColor: 'rgba(255,255,255,0.06)', xaxis: { lines: { show: true } } },
    theme: { mode: getThemeMode() }
  }).render();
}
```

#### 라인 차트 (M3 이벤트 흐름)

```javascript
function renderLineChart(containerId, chartData) {
  return new ApexCharts(document.getElementById(containerId), {
    chart: { type: 'line', height: 300, background: 'transparent', toolbar: { show: false },
      animations: { enabled: true, easing: 'easeinout', speed: 800 }
    },
    stroke: { curve: 'smooth', width: 3 },
    markers: { size: 5, hover: { size: 7 } },
    xaxis: {
      categories: chartData.data.categories,
      labels: { rotate: -45, style: { fontSize: '11px' } }
    },
    yaxis: { title: { text: chartData.data.yAxisLabel || '' } },
    series: chartData.data.series,
    tooltip: { shared: true, intersect: false },
    grid: { borderColor: 'rgba(255,255,255,0.06)' },
    theme: { mode: getThemeMode() }
  }).render();
}
```

#### 그룹 바 차트 (M5 성능 비교)

```javascript
function renderGroupBarChart(containerId, chartData) {
  return new ApexCharts(document.getElementById(containerId), {
    chart: { type: 'bar', height: 350, background: 'transparent', toolbar: { show: false } },
    plotOptions: { bar: { borderRadius: 4, columnWidth: '50%' } },
    colors: ['#f87171', '#34d399'],  // before=빨강, after=초록
    xaxis: { categories: chartData.data.categories },
    series: chartData.data.series,   // [{ name: 'Before', data: [...] }, { name: 'After', data: [...] }]
    dataLabels: { enabled: false },
    legend: { position: 'top' },
    grid: { borderColor: 'rgba(255,255,255,0.06)' },
    theme: { mode: getThemeMode() }
  }).render();
}
```

#### 도넛 차트 (M7 커버리지)

```javascript
function renderDonutChart(containerId, chartData) {
  return new ApexCharts(document.getElementById(containerId), {
    chart: { type: 'donut', height: 300, background: 'transparent' },
    labels: chartData.data.categories,
    series: chartData.data.series[0].data,
    colors: ['#34d399', '#60a5fa', '#fbbf24', '#f87171', '#a78bfa'],
    plotOptions: {
      pie: {
        donut: {
          size: '65%',
          labels: {
            show: true,
            total: {
              show: true,
              label: '전체',
              formatter: (w) => {
                const total = w.globals.seriesTotals.reduce((a, b) => a + b, 0);
                return total + '%';
              }
            }
          }
        }
      }
    },
    legend: { position: 'bottom', fontSize: '13px' },
    dataLabels: { enabled: false },
    theme: { mode: getThemeMode() }
  }).render();
}
```

#### 히트맵 (M7 모듈별 커버리지)

```javascript
function renderHeatmap(containerId, chartData) {
  return new ApexCharts(document.getElementById(containerId), {
    chart: { type: 'heatmap', height: 350, background: 'transparent', toolbar: { show: false } },
    plotOptions: {
      heatmap: {
        radius: 4,
        colorScale: {
          ranges: [
            { from: 0, to: 30, name: '낮음', color: '#f87171' },
            { from: 31, to: 60, name: '보통', color: '#fbbf24' },
            { from: 61, to: 80, name: '양호', color: '#60a5fa' },
            { from: 81, to: 100, name: '우수', color: '#34d399' }
          ]
        }
      }
    },
    xaxis: { categories: chartData.data.xCategories },
    series: chartData.data.series,
    dataLabels: { enabled: true, style: { fontSize: '11px' } },
    tooltip: { y: { formatter: (val) => val + '%' } },
    theme: { mode: getThemeMode() }
  }).render();
}
```

#### 레이더 차트 (M11 복잡도)

```javascript
function renderRadarChart(containerId, chartData) {
  return new ApexCharts(document.getElementById(containerId), {
    chart: { type: 'radar', height: 380, background: 'transparent', toolbar: { show: false } },
    xaxis: { categories: chartData.data.categories },
    series: chartData.data.series,
    stroke: { width: 2 },
    fill: { opacity: 0.15 },
    markers: { size: 4 },
    yaxis: { show: false },
    plotOptions: {
      radar: {
        polygons: {
          strokeColors: 'rgba(255,255,255,0.1)',
          connectorColors: 'rgba(255,255,255,0.1)',
          fill: { colors: ['rgba(255,255,255,0.02)', 'transparent'] }
        }
      }
    },
    legend: { position: 'bottom' },
    theme: { mode: getThemeMode() }
  }).render();
}
```

### 3.2 다크모드 연동

```javascript
function getThemeMode() {
  return document.documentElement.getAttribute('data-theme') === 'dark' ? 'dark' : 'light';
}

// 전역 차트 인스턴스 저장
const chartInstances = new Map();

function renderChart(containerId, chartId) {
  const cd = APP_DATA.charts.find(c => c.id === chartId);
  if (!cd) return;

  const renderers = { bar: renderBarChart, line: renderLineChart, donut: renderDonutChart,
    radar: renderRadarChart, heatmap: renderHeatmap, groupbar: renderGroupBarChart };

  const renderer = renderers[cd.type] || renderers.bar;
  const chart = renderer(containerId, cd);
  chartInstances.set(chartId, chart);
  return chart;
}

// 테마 변경 시 모든 차트 업데이트
document.addEventListener('themeChanged', () => {
  const mode = getThemeMode();
  chartInstances.forEach((chart) => {
    chart.updateOptions({
      theme: { mode },
      grid: { borderColor: mode === 'dark' ? 'rgba(255,255,255,0.06)' : 'rgba(0,0,0,0.08)' }
    });
  });
});
```

### 3.3 한국어 포맷

```javascript
// 숫자 포맷
function formatKorean(val) {
  if (val >= 10000) return (val / 10000).toFixed(1) + '만';
  if (val >= 1000) return (val / 1000).toFixed(1) + '천';
  return val.toLocaleString('ko-KR');
}

// 차트 글로벌 설정
window.Apex = {
  chart: { locales: [{ name: 'ko', options: {
    months: ['1월','2월','3월','4월','5월','6월','7월','8월','9월','10월','11월','12월'],
    shortMonths: ['1월','2월','3월','4월','5월','6월','7월','8월','9월','10월','11월','12월']
  }}], defaultLocale: 'ko' }
};
```

### 3.4 접근성 테이블 fallback

```javascript
function generateA11yTable(containerId, chartData) {
  const table = document.querySelector(`[data-chart-id="${chartData.id}"] table tbody`);
  if (!table || !chartData.data.categories) return;
  table.innerHTML = '';
  chartData.data.categories.forEach((cat, i) => {
    const row = document.createElement('tr');
    const values = chartData.data.series.map(s => s.data[i]).join(' / ');
    row.innerHTML = `<td>${cat}</td><td>${values}</td>`;
    table.appendChild(row);
  });
}
```

---

## 4. Fullpage.js 섹션

### 4.1 초기화 (app.js)

```javascript
document.addEventListener('DOMContentLoaded', function() {
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  const fp = new fullpage('#fullpage', {
    // 스크롤 동작
    autoScrolling: true,
    scrollOverflow: true,        // 긴 모듈 내부 스크롤
    fitToSection: false,         // mandatory 스냅 금지
    scrollingSpeed: prefersReducedMotion ? 0 : 700,
    css3: true,                  // GPU 가속 transform

    // 네비게이션
    navigation: true,
    navigationPosition: 'right',
    anchors: ['intro', ...APP_DATA.modules.map(m => m.id)],
    navigationTooltips: ['시작', ...APP_DATA.modules.map(m => m.title)],
    showActiveTooltip: true,

    // 반응형
    responsiveWidth: 768,        // 768px 이하에서 일반 스크롤로 전환
    responsiveHeight: 400,

    // 접근성
    keyboardScrolling: true,
    animateAnchor: !prefersReducedMotion,
    recordHistory: true,         // 뒤로가기 지원

    // 이벤트
    afterLoad: function(origin, destination) {
      initModuleVisualizations(destination.anchor);
      updateProgressIndicator(destination.index);
    },
    onLeave: function(origin, destination) {
      // 떠나는 섹션의 애니메이션 정리
      pauseModuleAnimations(origin.anchor);
    },
    afterResize: function(width, height) {
      // 차트 리사이즈
      chartInstances.forEach(chart => chart.resize && chart.resize());
    }
  });

  // 전역 참조 저장
  window._fullpage = fp;

  // 용어집 툴팁 초기화
  tippy('[data-tippy-content]', {
    placement: 'top',
    theme: 'light-border',
    maxWidth: 280,
    appendTo: document.body,
    delay: [200, 0],
    touch: ['hold', 300],
    interactive: true,
    allowHTML: true
  });
});
```

### 4.2 모듈 진입 시 Lazy Init

```javascript
function initModuleVisualizations(moduleId) {
  if (moduleId === 'intro') return;

  const section = document.querySelector(`[data-anchor="${moduleId}"]`);
  if (!section || section.dataset.initialized) return;

  // GSAP ScrollTrigger 애니메이션 (섹션 내부)
  gsap.utils.toArray(section.querySelectorAll('.animate-in')).forEach((el, i) => {
    gsap.fromTo(el,
      { opacity: 0, y: 20 },
      {
        opacity: 1, y: 0,
        duration: 0.5,
        delay: i * 0.1,
        ease: 'power2.out'
      }
    );
  });

  // 차트
  APP_DATA.charts
    .filter(c => c.module === moduleId)
    .forEach(c => {
      const el = document.getElementById('chart-' + c.id);
      if (el && !el.dataset.init) {
        renderChart('chart-' + c.id, c.id);
        generateA11yTable('chart-' + c.id, c);
        el.dataset.init = '1';
      }
    });

  // 아키텍처 맵
  const mapEl = document.getElementById('arch-map-' + moduleId);
  if (mapEl && !mapEl.dataset.init) {
    const mapType = section.dataset.mapType || 'overview';
    const renderers = {
      overview: renderOverviewMap,
      boundary: renderBoundaryMap,
      authflow: renderAuthFlowMap,
      blast: renderBlastRadiusMap,
      extension: renderExtensionMap,
      full: renderFullMap
    };
    const network = (renderers[mapType] || renderOverviewMap)('arch-map-' + moduleId);
    initArchMapFilters('arch-map-' + moduleId, network);
    mapEl.dataset.init = '1';
  }

  // Group Chat
  section.querySelectorAll('.module-chat').forEach(el => {
    if (!el.dataset.init) {
      const chatInstance = renderChat(el, el.dataset.chatId);
      chatInstance.play();
      el.dataset.init = '1';
    }
  });

  section.dataset.initialized = '1';
}

function pauseModuleAnimations(moduleId) {
  // 떠나는 섹션의 채팅 일시정지
  const section = document.querySelector(`[data-anchor="${moduleId}"]`);
  if (!section) return;
  section.querySelectorAll('.chat-pause').forEach(btn => {
    if (btn.textContent.includes('일시정지')) btn.click();
  });
}
```

### 4.3 네비게이션 도트 커스텀

```css
@layer custom {
  /* Fullpage.js 네비게이션 커스텀 */
  #fp-nav ul li a span,
  .fp-slidesNav ul li a span {
    background: var(--color-text-muted);
    width: 8px;
    height: 8px;
    margin: -4px 0 0 -4px;
    transition: all 0.3s var(--ease-out);
  }
  #fp-nav ul li a.active span,
  .fp-slidesNav ul li a.active span {
    background: var(--color-primary);
    width: 12px;
    height: 12px;
    margin: -6px 0 0 -6px;
    box-shadow: 0 0 8px var(--color-primary);
  }
  #fp-nav ul li .fp-tooltip {
    font-family: var(--font-body);
    font-size: var(--text-xs);
    background: var(--color-surface);
    color: var(--color-text);
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-sm);
    box-shadow: var(--shadow-md);
    border: 1px solid var(--color-border-light);
  }

  /* 모바일에서 네비게이션 숨김 */
  @media (max-width: 768px) {
    #fp-nav { display: none; }
  }
}
```

### 4.4 모바일 스와이프

Fullpage.js가 기본 제공하지만, 추가 제스처:

```javascript
// 채팅 영역에서 스와이프가 Fullpage.js에 전파되지 않도록
document.querySelectorAll('.module-chat, .arch-map').forEach(el => {
  el.addEventListener('touchmove', (e) => {
    e.stopPropagation();  // Fullpage.js의 섹션 전환 방지
  }, { passive: false });
});
```

### 4.5 진행률 표시

```javascript
function updateProgressIndicator(sectionIndex) {
  const total = APP_DATA.modules.length + 1;  // +1 for intro
  const progress = ((sectionIndex + 1) / total) * 100;

  const bar = document.querySelector('.course-progress-bar');
  if (bar) bar.style.width = progress + '%';

  const text = document.querySelector('.course-progress-text');
  if (text) text.textContent = `${sectionIndex}/${total - 1}`;
}
```

```css
@layer custom {
  .course-progress {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: 3px;
    z-index: 1000;
    background: var(--color-border-light);
  }
  .course-progress-bar {
    height: 100%;
    background: linear-gradient(90deg, var(--color-primary), var(--color-info));
    transition: width 0.5s var(--ease-out);
    border-radius: 0 2px 2px 0;
  }
}
```

---

# Part B: 콘텐츠 요소

---

## 5. 코드↔한국어 번역 블록

```html
<div class="translation-block">
  <div class="translation-code">
    <div class="translation-label">코드</div>
    <pre><code>const token = req.headers.authorization;
if (!token) {
  return res.status(401).json({ error: 'No token' });
}</code></pre>
  </div>
  <div class="translation-explain">
    <div class="translation-label">한국어</div>
    <div class="line-note">
      <span class="line-ref">1줄</span>
      요청 헤더에서 <span data-tippy-content="인증 토큰: 로그인했음을 증명하는 문자열">인증 토큰</span>을 꺼낸다
    </div>
    <div class="line-note">
      <span class="line-ref">2-3줄</span>
      토큰이 없으면 <span data-tippy-content="HTTP 401: '인증 안 됨' 상태 코드">401 에러</span>를 보내고 중단
    </div>
  </div>
</div>
```

```css
@layer custom {
  .translation-block {
    display: grid;
    grid-template-columns: 1fr 1fr;
    border-radius: var(--radius-lg);
    overflow: visible;
    box-shadow: var(--shadow-md);
    margin: var(--space-6) 0;
  }
  .translation-code {
    background: #1e1e2e;
    padding: var(--space-5);
  }
  .translation-code pre, .translation-code code {
    white-space: pre-wrap;
    word-break: break-word;
    overflow-x: hidden;
    color: #e6edf3;
    font-size: var(--text-sm);
    line-height: 1.7;
    margin: 0;
  }
  .translation-explain {
    background: var(--color-surface);
    padding: var(--space-5);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .translation-label {
    font-size: var(--text-xs);
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--color-text-muted);
  }
  .line-ref {
    color: var(--color-primary);
    font-weight: 600;
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }
  @media (max-width: 768px) {
    .translation-block { grid-template-columns: 1fr; }
  }
}
```

---

## 6. 용어집 Tippy 툴팁

```html
<span data-tippy-content="API: 두 프로그램이 대화하는 규칙">API</span>
```

```javascript
tippy('[data-tippy-content]', {
  placement: 'top',
  theme: 'light-border',
  maxWidth: 280,
  appendTo: document.body,
  delay: [200, 0],
  touch: ['hold', 300],
  interactive: true,
  allowHTML: true
});
```

**규칙**: 1%라도 모를 수 있으면 무조건 추가.

---

## 7. 콜아웃 박스

FDE `.callout` 컴포넌트 사용:

```html
<div class="callout callout--info">
  <div class="callout__title">💡 아하!</div>
  <p>캐싱은 냉장고에 반찬을 미리 만들어두는 것과 같아요.</p>
</div>
```

---

## 8. Reduced Motion 대응

```css
@media (prefers-reduced-motion: reduce) {
  .chat-bubble { opacity: 1 !important; transform: none !important; transition: none !important; }
  .animate-in { opacity: 1 !important; transform: none !important; }
  .fp-section { transition: none !important; }
  .course-progress-bar { transition: none !important; }
}
```

```javascript
const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
if (prefersReducedMotion) {
  // 타이핑: 즉시 텍스트 표시
  // Fullpage: scrollingSpeed = 0
  // GSAP: ScrollTrigger 비활성화
  // 차트: 애니메이션 비활성화
}
```

---

# Part C: CSS 컴포넌트 카탈로그

강좌에서 필요할 때 사용할 수 있는 100개 컴포넌트. FDE components.css에 이미 포함된 것은 `[FDE]`로 표시.
나머지는 `course.css`의 `@layer custom`에 추가한다.

---

## 9. 입문: 기본 UI 및 인터랙션

### 9.1 Accordion `[FDE]`

```html
<div class="accordion">
  <div class="accordion__item">
    <button class="accordion__header" aria-expanded="false">
      <span>섹션 제목</span>
      <span class="accordion__icon">▸</span>
    </button>
    <div class="accordion__body">
      <div class="accordion__content">내용</div>
    </div>
  </div>
</div>
```

```css
@layer custom {
  .accordion__item { border: 1px solid var(--color-border-light); border-radius: var(--radius-md); margin-bottom: var(--space-2); overflow: hidden; }
  .accordion__header { width: 100%; display: flex; justify-content: space-between; align-items: center; padding: var(--space-3) var(--space-4); background: var(--color-surface); border: none; cursor: pointer; font-weight: 600; font-size: var(--text-sm); color: var(--color-text); transition: background 0.2s; }
  .accordion__header:hover { background: var(--color-surface-hover); }
  .accordion__icon { transition: transform 0.3s var(--ease-out); color: var(--color-text-muted); }
  .accordion__item.open .accordion__icon { transform: rotate(90deg); }
  .accordion__body { max-height: 0; overflow: hidden; transition: max-height 0.4s ease; }
  .accordion__item.open .accordion__body { max-height: 2000px; }
  .accordion__content { padding: var(--space-4); }
}
```

```javascript
document.querySelectorAll('.accordion__header').forEach(btn => {
  btn.addEventListener('click', () => {
    const item = btn.parentElement;
    item.classList.toggle('open');
    btn.setAttribute('aria-expanded', item.classList.contains('open'));
  });
});
```

### 9.2 Alert

```css
@layer custom {
  .alert { padding: var(--space-3) var(--space-4); border-radius: var(--radius-md); border-left: 4px solid; font-size: var(--text-sm); margin: var(--space-4) 0; }
  .alert--info { background: var(--color-info-light, rgba(96,165,250,0.08)); border-color: var(--color-info); }
  .alert--success { background: var(--color-success-light, rgba(52,211,153,0.08)); border-color: var(--color-success); }
  .alert--warning { background: var(--color-warning-light, rgba(251,191,36,0.08)); border-color: var(--color-warning); }
  .alert--error { background: var(--color-error-light, rgba(248,113,113,0.08)); border-color: var(--color-error); }
  .alert__title { font-weight: 700; margin-bottom: var(--space-1); }
}
```

### 9.3 Badge `[FDE]`

```html
<span class="badge badge--primary">MVP</span>
<span class="badge badge--success">통과</span>
<span class="badge badge--error">실패</span>
<span class="badge badge--warning">주의</span>
```

### 9.4 Breadcrumb

```css
@layer custom {
  .breadcrumb { display: flex; align-items: center; gap: var(--space-2); font-size: var(--text-sm); color: var(--color-text-muted); flex-wrap: wrap; }
  .breadcrumb__sep { color: var(--color-text-muted); }
  .breadcrumb__item { color: var(--color-text-secondary); }
  .breadcrumb__item--active { color: var(--color-text); font-weight: 600; }
}
```

### 9.5 Button `[FDE]`

```html
<button class="btn btn--primary">기본</button>
<button class="btn btn--ghost">고스트</button>
<button class="btn btn--sm">작게</button>
<button class="btn btn--lg">크게</button>
<button class="btn btn--icon"><svg>...</svg></button>
<button class="btn btn--primary" disabled>비활성</button>
<button class="btn btn--primary btn--loading">
  <span class="spinner spinner--sm"></span> 로딩 중
</button>
```

### 9.6 Card `[FDE]`

```html
<div class="card">
  <div class="card__header">제목</div>
  <div class="card__body">내용</div>
  <div class="card__footer">푸터</div>
</div>
```

### 9.7 Carousel

```css
@layer custom {
  .carousel { position: relative; overflow: hidden; border-radius: var(--radius-lg); }
  .carousel__track { display: flex; transition: transform 0.5s var(--ease-out); }
  .carousel__slide { min-width: 100%; }
  .carousel__btn { position: absolute; top: 50%; transform: translateY(-50%); background: var(--color-surface); border: 1px solid var(--color-border); border-radius: var(--radius-full); width: 36px; height: 36px; display: flex; align-items: center; justify-content: center; cursor: pointer; z-index: 2; box-shadow: var(--shadow-md); }
  .carousel__btn--prev { left: var(--space-3); }
  .carousel__btn--next { right: var(--space-3); }
  .carousel__dots { display: flex; justify-content: center; gap: var(--space-2); margin-top: var(--space-3); }
  .carousel__dot { width: 8px; height: 8px; border-radius: var(--radius-full); background: var(--color-text-muted); border: none; cursor: pointer; transition: all 0.3s; }
  .carousel__dot.active { background: var(--color-primary); width: 24px; }
}
```

### 9.8 Checkbox

```css
@layer custom {
  .checkbox { display: flex; align-items: center; gap: var(--space-2); cursor: pointer; }
  .checkbox input[type="checkbox"] { accent-color: var(--color-primary); width: 18px; height: 18px; }
  .checkbox__label { font-size: var(--text-sm); color: var(--color-text); }
}
```

### 9.9 Close Button

```css
@layer custom {
  .btn-close { width: 32px; height: 32px; display: flex; align-items: center; justify-content: center; border: none; background: transparent; cursor: pointer; border-radius: var(--radius-sm); color: var(--color-text-muted); font-size: 18px; transition: all 0.2s; }
  .btn-close:hover { background: var(--color-error-light); color: var(--color-error); }
}
```

### 9.10 Dropdown `[FDE]`

```css
@layer custom {
  .dropdown { position: relative; display: inline-block; }
  .dropdown__menu { position: absolute; top: 100%; left: 0; min-width: 180px; background: var(--color-surface); border: 1px solid var(--color-border); border-radius: var(--radius-md); box-shadow: var(--shadow-lg); padding: var(--space-2) 0; z-index: 100; opacity: 0; transform: translateY(-4px); pointer-events: none; transition: all 0.2s var(--ease-out); }
  .dropdown.open .dropdown__menu { opacity: 1; transform: translateY(0); pointer-events: auto; }
  .dropdown__item { padding: var(--space-2) var(--space-4); font-size: var(--text-sm); cursor: pointer; color: var(--color-text); transition: background 0.15s; }
  .dropdown__item:hover { background: var(--color-surface-hover); }
}
```

### 9.11 List Group

```css
@layer custom {
  .list-group { border: 1px solid var(--color-border-light); border-radius: var(--radius-md); overflow: hidden; }
  .list-group__item { padding: var(--space-3) var(--space-4); border-bottom: 1px solid var(--color-border-light); font-size: var(--text-sm); display: flex; align-items: center; gap: var(--space-3); transition: background 0.15s; }
  .list-group__item:last-child { border-bottom: none; }
  .list-group__item:hover { background: var(--color-surface-hover); }
  .list-group__item.active { background: var(--color-primary-light); color: var(--color-primary); font-weight: 600; }
}
```

### 9.12 Modal `[FDE]`

```css
@layer custom {
  .modal-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.5); z-index: 1000; display: flex; align-items: center; justify-content: center; opacity: 0; pointer-events: none; transition: opacity 0.3s; }
  .modal-overlay.open { opacity: 1; pointer-events: auto; }
  .modal { background: var(--color-surface); border-radius: var(--radius-lg); box-shadow: var(--shadow-xl); max-width: 500px; width: 90%; max-height: 80vh; overflow-y: auto; transform: scale(0.95); transition: transform 0.3s var(--ease-out); }
  .modal-overlay.open .modal { transform: scale(1); }
  .modal__header { padding: var(--space-4) var(--space-5); border-bottom: 1px solid var(--color-border-light); display: flex; justify-content: space-between; align-items: center; }
  .modal__body { padding: var(--space-5); }
  .modal__footer { padding: var(--space-3) var(--space-5); border-top: 1px solid var(--color-border-light); display: flex; justify-content: flex-end; gap: var(--space-2); }
}
```

### 9.13 Navbar `[FDE]`

FDE의 `.topbar` 컴포넌트 사용.

### 9.14 Pagination

```css
@layer custom {
  .pagination { display: flex; align-items: center; gap: var(--space-1); }
  .pagination__btn { width: 36px; height: 36px; display: flex; align-items: center; justify-content: center; border: 1px solid var(--color-border); border-radius: var(--radius-sm); background: var(--color-surface); cursor: pointer; font-size: var(--text-sm); transition: all 0.2s; }
  .pagination__btn:hover { border-color: var(--color-primary); color: var(--color-primary); }
  .pagination__btn.active { background: var(--color-primary); color: #fff; border-color: var(--color-primary); }
  .pagination__btn:disabled { opacity: 0.4; cursor: not-allowed; }
}
```

### 9.15 Popover

```css
@layer custom {
  .popover { position: absolute; background: var(--color-surface); border: 1px solid var(--color-border); border-radius: var(--radius-md); box-shadow: var(--shadow-lg); padding: var(--space-4); max-width: 300px; z-index: 100; }
  .popover__arrow { position: absolute; width: 10px; height: 10px; background: var(--color-surface); border: 1px solid var(--color-border); transform: rotate(45deg); }
}
```

Tippy.js로 구현 권장.

### 9.16 Progress Bar `[FDE]`

```html
<div class="progress">
  <div class="progress__bar" style="width: 65%">65%</div>
</div>
```

```css
@layer custom {
  .progress { height: 8px; background: var(--color-border-light); border-radius: var(--radius-full); overflow: hidden; }
  .progress__bar { height: 100%; background: var(--color-primary); border-radius: var(--radius-full); transition: width 0.5s var(--ease-out); font-size: 0; }
  .progress--lg { height: 20px; }
  .progress--lg .progress__bar { font-size: var(--text-xs); color: #fff; display: flex; align-items: center; justify-content: center; }
}
```

### 9.17 Radio Button

```css
@layer custom {
  .radio { display: flex; align-items: center; gap: var(--space-2); cursor: pointer; }
  .radio input[type="radio"] { accent-color: var(--color-primary); width: 18px; height: 18px; }
}
```

### 9.18 Spinner `[FDE]`

```html
<span class="spinner"></span>
<span class="spinner spinner--sm"></span>
```

### 9.19 Toast

```css
@layer custom {
  .toast-container { position: fixed; bottom: var(--space-6); right: var(--space-6); z-index: 2000; display: flex; flex-direction: column; gap: var(--space-2); }
  .toast { background: var(--color-surface); border: 1px solid var(--color-border); border-radius: var(--radius-md); padding: var(--space-3) var(--space-4); box-shadow: var(--shadow-lg); font-size: var(--text-sm); display: flex; align-items: center; gap: var(--space-3); min-width: 250px; animation: slideInRight 0.3s var(--ease-out); }
  .toast--success { border-left: 4px solid var(--color-success); }
  .toast--error { border-left: 4px solid var(--color-error); }
  @keyframes slideInRight { from { transform: translateX(100%); opacity: 0; } to { transform: translateX(0); opacity: 1; } }
}
```

### 9.20 Tooltip

Tippy.js로 구현. `data-tippy-content` 속성 사용.

---

## 10. 중급: 폼 입력 및 데이터 처리

### 10.1 Auto-complete

Fuse.js + 커스텀 드롭다운. FDE의 ai-trends-kr 프로토타입 참조.

### 10.2 Color Picker

```css
@layer custom {
  .color-picker { display: flex; align-items: center; gap: var(--space-3); }
  .color-picker__preview { width: 36px; height: 36px; border-radius: var(--radius-sm); border: 2px solid var(--color-border); cursor: pointer; }
  .color-picker__input { font-family: var(--font-mono); font-size: var(--text-sm); padding: var(--space-2); border: 1px solid var(--color-border); border-radius: var(--radius-sm); width: 100px; }
}
```

### 10.3 Date Picker — Flatpickr (FDE _vendor/js)

### 10.4 File Uploader — FilePond (FDE _vendor/js)

### 10.5 Input Group `[FDE]`

```css
@layer custom {
  .input-group { display: flex; align-items: stretch; }
  .input-group__prepend, .input-group__append { padding: var(--space-2) var(--space-3); background: var(--color-surface-hover); border: 1px solid var(--color-border); display: flex; align-items: center; font-size: var(--text-sm); color: var(--color-text-muted); }
  .input-group__prepend { border-radius: var(--radius-sm) 0 0 var(--radius-sm); border-right: none; }
  .input-group__append { border-radius: 0 var(--radius-sm) var(--radius-sm) 0; border-left: none; }
  .input-group .form__input { border-radius: 0; }
}
```

### 10.6 Multi-select — Tom Select (FDE _vendor/js)

### 10.7 Number Input

```css
@layer custom {
  .number-input { display: flex; align-items: stretch; }
  .number-input__btn { width: 36px; background: var(--color-surface-hover); border: 1px solid var(--color-border); cursor: pointer; font-size: 18px; display: flex; align-items: center; justify-content: center; transition: background 0.15s; }
  .number-input__btn:hover { background: var(--color-primary-light); }
  .number-input__btn:first-child { border-radius: var(--radius-sm) 0 0 var(--radius-sm); }
  .number-input__btn:last-child { border-radius: 0 var(--radius-sm) var(--radius-sm) 0; }
  .number-input input { text-align: center; width: 60px; border: 1px solid var(--color-border); border-left: none; border-right: none; font-size: var(--text-sm); }
}
```

### 10.8 Password Strength Meter

```css
@layer custom {
  .pwd-meter { display: flex; gap: 3px; height: 4px; margin-top: var(--space-2); }
  .pwd-meter__bar { flex: 1; border-radius: 2px; background: var(--color-border-light); transition: background 0.3s; }
  .pwd-meter[data-strength="1"] .pwd-meter__bar:nth-child(1) { background: var(--color-error); }
  .pwd-meter[data-strength="2"] .pwd-meter__bar:nth-child(-n+2) { background: var(--color-warning); }
  .pwd-meter[data-strength="3"] .pwd-meter__bar:nth-child(-n+3) { background: var(--color-info); }
  .pwd-meter[data-strength="4"] .pwd-meter__bar { background: var(--color-success); }
}
```

### 10.9 Range Slider

```css
@layer custom {
  .range-slider input[type="range"] { width: 100%; accent-color: var(--color-primary); height: 6px; }
  .range-slider__labels { display: flex; justify-content: space-between; font-size: var(--text-xs); color: var(--color-text-muted); }
}
```

### 10.10 Rating (Stars)

```css
@layer custom {
  .rating { display: flex; gap: 2px; }
  .rating__star { font-size: 24px; cursor: pointer; color: var(--color-border); transition: color 0.15s; }
  .rating__star.active, .rating__star:hover { color: #fbbf24; }
  .rating:hover .rating__star { color: var(--color-border); }
  .rating:hover .rating__star:hover, .rating:hover .rating__star:hover ~ .rating__star { color: var(--color-border); }
  .rating .rating__star:hover, .rating .rating__star:hover ~ .rating__star { color: #fbbf24; }
}
```

### 10.11 Search Bar — Fuse.js 연동 (FDE ai-trends-kr 참조)

### 10.12 Select Dropdown — Tom Select 또는 Choices.js

### 10.13 Switch/Toggle

```css
@layer custom {
  .switch { position: relative; width: 44px; height: 24px; }
  .switch input { opacity: 0; width: 0; height: 0; }
  .switch__slider { position: absolute; inset: 0; background: var(--color-border); border-radius: var(--radius-full); cursor: pointer; transition: background 0.3s; }
  .switch__slider::before { content: ''; position: absolute; width: 18px; height: 18px; left: 3px; bottom: 3px; background: #fff; border-radius: 50%; transition: transform 0.3s var(--ease-out); }
  .switch input:checked + .switch__slider { background: var(--color-primary); }
  .switch input:checked + .switch__slider::before { transform: translateX(20px); }
}
```

### 10.14 Tag Input

```css
@layer custom {
  .tag-input { display: flex; flex-wrap: wrap; gap: var(--space-2); padding: var(--space-2); border: 1px solid var(--color-border); border-radius: var(--radius-md); min-height: 42px; align-items: center; }
  .tag-input:focus-within { border-color: var(--color-primary); box-shadow: 0 0 0 3px var(--color-primary-light); }
  .tag { display: flex; align-items: center; gap: var(--space-1); padding: var(--space-1) var(--space-2); background: var(--color-primary-light); color: var(--color-primary); border-radius: var(--radius-sm); font-size: var(--text-xs); font-weight: 500; }
  .tag__remove { cursor: pointer; font-size: 14px; line-height: 1; opacity: 0.6; }
  .tag__remove:hover { opacity: 1; }
  .tag-input__field { border: none; outline: none; font-size: var(--text-sm); flex: 1; min-width: 80px; background: transparent; color: var(--color-text); }
}
```

### 10.15 Textarea (Auto-resize)

```javascript
document.querySelectorAll('.textarea--auto').forEach(el => {
  el.addEventListener('input', () => {
    el.style.height = 'auto';
    el.style.height = el.scrollHeight + 'px';
  });
});
```

### 10.16 Time Picker — Flatpickr enableTime 옵션

### 10.17 Transfer List

```css
@layer custom {
  .transfer { display: grid; grid-template-columns: 1fr auto 1fr; gap: var(--space-3); align-items: center; }
  .transfer__list { border: 1px solid var(--color-border); border-radius: var(--radius-md); min-height: 200px; overflow-y: auto; }
  .transfer__controls { display: flex; flex-direction: column; gap: var(--space-2); }
}
```

### 10.18 Validation Message

```css
@layer custom {
  .form__error { font-size: var(--text-xs); color: var(--color-error); margin-top: var(--space-1); display: flex; align-items: center; gap: var(--space-1); }
  .form__input--error { border-color: var(--color-error) !important; }
  .form__input--success { border-color: var(--color-success) !important; }
}
```

### 10.19 Floating Label Input

```css
@layer custom {
  .float-label { position: relative; }
  .float-label input { padding: var(--space-4) var(--space-3) var(--space-2); }
  .float-label label { position: absolute; left: var(--space-3); top: 50%; transform: translateY(-50%); font-size: var(--text-sm); color: var(--color-text-muted); transition: all 0.2s; pointer-events: none; }
  .float-label input:focus + label, .float-label input:not(:placeholder-shown) + label { top: var(--space-2); font-size: var(--text-xs); color: var(--color-primary); }
}
```

### 10.20 OTP Input

```css
@layer custom {
  .otp { display: flex; gap: var(--space-2); justify-content: center; }
  .otp__digit { width: 48px; height: 56px; text-align: center; font-size: var(--text-2xl); font-family: var(--font-mono); border: 2px solid var(--color-border); border-radius: var(--radius-md); transition: border-color 0.2s; }
  .otp__digit:focus { border-color: var(--color-primary); outline: none; box-shadow: 0 0 0 3px var(--color-primary-light); }
}
```

---

## 11. 고급: 데이터 시각화 및 대시보드

### 11.1~11.7 차트류

ApexCharts로 구현. Part A 섹션 3 참조 (bar, line, donut, radar, heatmap 상세 옵션).
추가: area(`type:'area'`), scatter(`type:'scatter'`), pie(`type:'pie'`).

### 11.8~11.11 Data Table

FDE _vendor의 Tabulator.js 또는 커스텀 구현:

```css
@layer custom {
  .data-table { width: 100%; border-collapse: collapse; font-size: var(--text-sm); }
  .data-table th { background: var(--color-surface-hover); padding: var(--space-3); text-align: left; font-weight: 600; border-bottom: 2px solid var(--color-border); position: sticky; top: 0; cursor: pointer; }
  .data-table th:hover { background: var(--color-primary-light); }
  .data-table td { padding: var(--space-3); border-bottom: 1px solid var(--color-border-light); }
  .data-table tr:hover td { background: var(--color-surface-hover); }
  .data-table__sort-icon { margin-left: var(--space-1); opacity: 0.4; }
  .data-table th.sorted .data-table__sort-icon { opacity: 1; }
}
```

### 11.12 Kanban Board — Sortable.js (FDE _vendor/js)

### 11.13 Gantt Chart — ApexCharts rangeBar 타입

### 11.14 Heatmap — ApexCharts heatmap (Part A 참조)

### 11.15 Tree View

```css
@layer custom {
  .tree { font-size: var(--text-sm); font-family: var(--font-mono); }
  .tree__item { padding: var(--space-1) 0; padding-left: var(--space-4); }
  .tree__folder { cursor: pointer; font-weight: 600; display: flex; align-items: center; gap: var(--space-2); }
  .tree__folder::before { content: '📁'; }
  .tree__folder.open::before { content: '📂'; }
  .tree__file { display: flex; align-items: center; gap: var(--space-2); color: var(--color-text-secondary); }
  .tree__file::before { content: '📄'; }
  .tree__children { padding-left: var(--space-5); border-left: 1px dashed var(--color-border-light); max-height: 0; overflow: hidden; transition: max-height 0.3s; }
  .tree__folder.open + .tree__children { max-height: 2000px; }
}
```

### 11.16 Timeline

```css
@layer custom {
  .timeline { position: relative; padding-left: var(--space-8); }
  .timeline::before { content: ''; position: absolute; left: 15px; top: 0; bottom: 0; width: 2px; background: var(--color-border); }
  .timeline__item { position: relative; margin-bottom: var(--space-6); }
  .timeline__dot { position: absolute; left: calc(-1 * var(--space-8) + 8px); width: 16px; height: 16px; border-radius: 50%; background: var(--color-primary); border: 3px solid var(--color-surface); z-index: 1; }
  .timeline__content { background: var(--color-surface); padding: var(--space-4); border-radius: var(--radius-md); box-shadow: var(--shadow-sm); }
  .timeline__date { font-size: var(--text-xs); color: var(--color-text-muted); margin-bottom: var(--space-2); }
}
```

### 11.17 Stats Card

```css
@layer custom {
  .stats-card { background: var(--color-surface); border-radius: var(--radius-lg); padding: var(--space-5); box-shadow: var(--shadow-sm); border: 1px solid var(--color-border-light); }
  .stats-card__label { font-size: var(--text-xs); color: var(--color-text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .stats-card__value { font-size: var(--text-3xl); font-weight: 800; margin: var(--space-2) 0; }
  .stats-card__trend { font-size: var(--text-sm); display: flex; align-items: center; gap: var(--space-1); }
  .stats-card__trend--up { color: var(--color-success); }
  .stats-card__trend--down { color: var(--color-error); }
}
```

### 11.18 Calendar — Flatpickr inline 모드

### 11.19 Dashboard Layout

```css
@layer custom {
  .dashboard-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: var(--space-4); }
  .dashboard-grid__full { grid-column: 1 / -1; }
  .dashboard-grid__half { grid-column: span 2; }
  @media (max-width: 768px) { .dashboard-grid { grid-template-columns: 1fr; } }
}
```

### 11.20 Metric Widget

```css
@layer custom {
  .metric { display: flex; align-items: center; gap: var(--space-4); padding: var(--space-4); background: var(--color-surface); border-radius: var(--radius-md); border: 1px solid var(--color-border-light); }
  .metric__icon { width: 48px; height: 48px; border-radius: var(--radius-md); display: flex; align-items: center; justify-content: center; font-size: 24px; }
  .metric__value { font-size: var(--text-2xl); font-weight: 700; }
  .metric__label { font-size: var(--text-xs); color: var(--color-text-muted); }
}
```

---

## 12. 실전: 미디어 및 인터랙티브 요소

### 12.1 Image Gallery (Lightbox)

```css
@layer custom {
  .gallery { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: var(--space-3); }
  .gallery__item { border-radius: var(--radius-md); overflow: hidden; cursor: pointer; aspect-ratio: 4/3; }
  .gallery__item img { width: 100%; height: 100%; object-fit: cover; transition: transform 0.3s; }
  .gallery__item:hover img { transform: scale(1.05); }
  .lightbox { position: fixed; inset: 0; background: rgba(0,0,0,0.9); z-index: 2000; display: flex; align-items: center; justify-content: center; opacity: 0; pointer-events: none; transition: opacity 0.3s; }
  .lightbox.open { opacity: 1; pointer-events: auto; }
  .lightbox img { max-width: 90%; max-height: 90vh; border-radius: var(--radius-md); }
}
```

### 12.2 Infinite Scroll

```javascript
const observer = new IntersectionObserver((entries) => {
  if (entries[0].isIntersecting) loadMore();
}, { rootMargin: '200px' });
observer.observe(document.querySelector('.scroll-sentinel'));
```

### 12.3 Lazy Loader

```javascript
const imgObserver = new IntersectionObserver((entries) => {
  entries.forEach(e => {
    if (e.isIntersecting) {
      e.target.src = e.target.dataset.src;
      imgObserver.unobserve(e.target);
    }
  });
});
document.querySelectorAll('img[data-src]').forEach(img => imgObserver.observe(img));
```

### 12.4 Skeleton Screen `[FDE]`

```css
@layer custom {
  .skeleton { background: linear-gradient(90deg, var(--color-surface-hover) 25%, var(--color-border-light) 50%, var(--color-surface-hover) 75%); background-size: 200% 100%; animation: shimmer 1.5s infinite; border-radius: var(--radius-sm); }
  .skeleton--text { height: 16px; margin-bottom: var(--space-2); }
  .skeleton--title { height: 24px; width: 60%; margin-bottom: var(--space-3); }
  .skeleton--avatar { width: 48px; height: 48px; border-radius: 50%; }
  .skeleton--card { height: 200px; }
  @keyframes shimmer { 0% { background-position: -200% 0; } 100% { background-position: 200% 0; } }
}
```

### 12.5 Countdown Timer

```javascript
function countdown(targetEl, endTime) {
  function update() {
    const diff = endTime - Date.now();
    if (diff <= 0) { targetEl.textContent = '종료'; return; }
    const h = Math.floor(diff / 3600000);
    const m = Math.floor((diff % 3600000) / 60000);
    const s = Math.floor((diff % 60000) / 1000);
    targetEl.textContent = `${h}시간 ${m}분 ${s}초`;
    requestAnimationFrame(update);
  }
  update();
}
```

### 12.6 Drag & Drop List — Sortable.js (FDE _vendor/js)

### 12.7 Parallax Background

```javascript
window.addEventListener('scroll', () => {
  const scrolled = window.scrollY;
  document.querySelectorAll('.parallax').forEach(el => {
    const speed = parseFloat(el.dataset.speed || 0.5);
    el.style.transform = `translateY(${scrolled * speed}px)`;
  });
}, { passive: true });
```

### 12.8 Scroll-to-top Button

```css
@layer custom {
  .scroll-top { position: fixed; bottom: var(--space-6); right: var(--space-6); width: 40px; height: 40px; border-radius: var(--radius-full); background: var(--color-primary); color: #fff; border: none; cursor: pointer; box-shadow: var(--shadow-md); opacity: 0; transform: translateY(20px); transition: all 0.3s; z-index: 100; display: flex; align-items: center; justify-content: center; }
  .scroll-top.visible { opacity: 1; transform: translateY(0); }
}
```

### 12.9 Step Progress

```css
@layer custom {
  .steps { display: flex; align-items: center; gap: 0; }
  .step { display: flex; flex-direction: column; align-items: center; flex: 1; position: relative; }
  .step__circle { width: 32px; height: 32px; border-radius: 50%; background: var(--color-border-light); display: flex; align-items: center; justify-content: center; font-weight: 700; font-size: var(--text-sm); z-index: 1; transition: all 0.3s; }
  .step.active .step__circle { background: var(--color-primary); color: #fff; }
  .step.done .step__circle { background: var(--color-success); color: #fff; }
  .step__label { font-size: var(--text-xs); margin-top: var(--space-2); color: var(--color-text-muted); }
  .step::after { content: ''; position: absolute; top: 16px; left: 50%; width: 100%; height: 2px; background: var(--color-border-light); z-index: 0; }
  .step:last-child::after { display: none; }
  .step.done::after { background: var(--color-success); }
}
```

### 12.10 Comparison Slider (Before/After)

```css
@layer custom {
  .compare { position: relative; overflow: hidden; border-radius: var(--radius-lg); }
  .compare__after { position: absolute; inset: 0; overflow: hidden; }
  .compare__slider { position: absolute; top: 0; bottom: 0; width: 4px; background: #fff; cursor: ew-resize; z-index: 10; }
  .compare__slider::after { content: '⟷'; position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); width: 32px; height: 32px; background: #fff; border-radius: 50%; display: flex; align-items: center; justify-content: center; box-shadow: var(--shadow-md); }
}
```

---

## 13. 심화: 유틸리티 및 특수 UI

### 13.1 Context Menu

```css
@layer custom {
  .context-menu { position: fixed; background: var(--color-surface); border: 1px solid var(--color-border); border-radius: var(--radius-md); box-shadow: var(--shadow-lg); padding: var(--space-2) 0; z-index: 2000; min-width: 160px; }
  .context-menu__item { padding: var(--space-2) var(--space-4); font-size: var(--text-sm); cursor: pointer; display: flex; align-items: center; gap: var(--space-3); }
  .context-menu__item:hover { background: var(--color-surface-hover); }
  .context-menu__sep { height: 1px; background: var(--color-border-light); margin: var(--space-1) 0; }
}
```

### 13.2 Cookie Banner

```css
@layer custom {
  .cookie-banner { position: fixed; bottom: 0; left: 0; right: 0; background: var(--color-surface); border-top: 1px solid var(--color-border); padding: var(--space-4) var(--space-6); display: flex; align-items: center; justify-content: space-between; gap: var(--space-4); z-index: 1000; box-shadow: var(--shadow-lg); }
  @media (max-width: 480px) { .cookie-banner { flex-direction: column; text-align: center; } }
}
```

### 13.3 Dark Mode Toggle — `components/dark-mode.js` 사용

### 13.4 Draggable Window — interact.js (FDE _vendor/js)

### 13.5 Full Screen Overlay

```css
@layer custom {
  .overlay { position: fixed; inset: 0; background: var(--color-background); z-index: 1000; display: flex; flex-direction: column; opacity: 0; pointer-events: none; transition: opacity 0.3s; overflow-y: auto; }
  .overlay.open { opacity: 1; pointer-events: auto; }
  .overlay__close { position: absolute; top: var(--space-4); right: var(--space-4); }
}
```

### 13.6 Keyboard Shortcuts — Hotkeys.js (FDE _vendor/js)

### 13.7 Loading Overlay

```css
@layer custom {
  .loading-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.6); z-index: 2000; display: flex; align-items: center; justify-content: center; }
  .loading-overlay__content { background: var(--color-surface); border-radius: var(--radius-lg); padding: var(--space-8); text-align: center; box-shadow: var(--shadow-xl); }
}
```

### 13.8 Price Table

```css
@layer custom {
  .price-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: var(--space-4); }
  .price-card { background: var(--color-surface); border: 1px solid var(--color-border-light); border-radius: var(--radius-lg); padding: var(--space-6); text-align: center; transition: all 0.3s; }
  .price-card:hover { transform: translateY(-4px); box-shadow: var(--shadow-lg); }
  .price-card--featured { border-color: var(--color-primary); position: relative; }
  .price-card__amount { font-size: var(--text-4xl); font-weight: 800; margin: var(--space-4) 0; }
  .price-card__period { font-size: var(--text-sm); color: var(--color-text-muted); }
  .price-card__features { list-style: none; padding: 0; margin: var(--space-6) 0; text-align: left; }
  .price-card__features li { padding: var(--space-2) 0; border-bottom: 1px solid var(--color-border-light); font-size: var(--text-sm); }
}
```

### 13.9 Resizable Sidebar — FDE `.sidebar` + CSS `resize: horizontal`

### 13.10 Scroll Indicator — 진행률 표시바 (Part A 섹션 4.5 참조)

### 13.11 Skeleton Loader — 9.4 참조 (12.4와 동일)

### 13.12 Splash Screen

```css
@layer custom {
  .splash { position: fixed; inset: 0; background: var(--color-background); z-index: 3000; display: flex; align-items: center; justify-content: center; transition: opacity 0.5s; }
  .splash.fade-out { opacity: 0; pointer-events: none; }
  .splash__logo { font-size: var(--text-5xl); font-weight: 900; animation: pulse 1.5s ease-in-out infinite; }
  @keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: 0.5; } }
}
```

### 13.13 Split Pane

```css
@layer custom {
  .split-pane { display: flex; height: 100%; }
  .split-pane__left, .split-pane__right { overflow: auto; }
  .split-pane__divider { width: 6px; background: var(--color-border); cursor: col-resize; flex-shrink: 0; transition: background 0.2s; }
  .split-pane__divider:hover { background: var(--color-primary); }
}
```

### 13.14 Sticky Header

```css
@layer custom {
  .sticky-header { position: sticky; top: 0; z-index: 100; background: var(--color-surface); backdrop-filter: blur(8px); border-bottom: 1px solid var(--color-border-light); transition: box-shadow 0.3s; }
  .sticky-header.scrolled { box-shadow: var(--shadow-md); }
}
```

### 13.15 Tab System `[FDE]`

```css
@layer custom {
  .tabs__header { display: flex; border-bottom: 2px solid var(--color-border-light); gap: 0; }
  .tabs__btn { padding: var(--space-3) var(--space-4); border: none; background: none; font-weight: 600; font-size: var(--text-sm); color: var(--color-text-muted); cursor: pointer; border-bottom: 2px solid transparent; margin-bottom: -2px; transition: all 0.2s; }
  .tabs__btn:hover { color: var(--color-text); }
  .tabs__btn.active { color: var(--color-primary); border-bottom-color: var(--color-primary); }
  .tabs__content { display: none; padding: var(--space-4) 0; }
  .tabs__content.active { display: block; }
}
```

### 13.16 Typewriter Effect — Anime.js (Group Chat과 동일 기법)

### 13.17 Virtual List

```javascript
// 대량 데이터 효율적 렌더링
function virtualList(container, items, rowHeight, renderRow) {
  const totalHeight = items.length * rowHeight;
  const viewport = container.clientHeight;
  const buffer = 5;

  container.style.overflow = 'auto';
  container.style.position = 'relative';

  const spacer = document.createElement('div');
  spacer.style.height = totalHeight + 'px';
  container.appendChild(spacer);

  const content = document.createElement('div');
  content.style.position = 'absolute';
  content.style.width = '100%';
  container.appendChild(content);

  function render() {
    const scrollTop = container.scrollTop;
    const startIdx = Math.max(0, Math.floor(scrollTop / rowHeight) - buffer);
    const endIdx = Math.min(items.length, Math.ceil((scrollTop + viewport) / rowHeight) + buffer);

    content.style.top = (startIdx * rowHeight) + 'px';
    content.innerHTML = '';
    for (let i = startIdx; i < endIdx; i++) {
      content.appendChild(renderRow(items[i], i));
    }
  }

  container.addEventListener('scroll', () => requestAnimationFrame(render), { passive: true });
  render();
}
```

### 13.18~13.20 기타

- **Weather Widget**: fetch API + JSON 파싱 예제
- **Notification Bell**: Badge + Dropdown 조합
- **Pull to Refresh**: touchstart/touchmove/touchend 제스처

---

# 부록: FDE 컴포넌트 매핑

이미 FDE `components.css`에 포함된 컴포넌트 (`[FDE]` 표시된 것):

| FDE 클래스 | 카탈로그 번호 |
|-----------|-------------|
| `.btn`, `.btn--primary`, `.btn--ghost` | 9.5 Button |
| `.card`, `.card__header/__body/__footer` | 9.6 Card |
| `.badge`, `.badge--*` | 9.3 Badge |
| `.modal`, `.modal-overlay` | 9.12 Modal |
| `.topbar`, `.sidebar` | 9.13 Navbar |
| `.spinner`, `.spinner--sm` | 9.18 Spinner |
| `.form__input`, `.form__label` | 10.5 Input |
| `.callout`, `.callout--*` | 7 Callout |
| `.tabs__*` | 13.15 Tab System |

FDE에 없는 컴포넌트는 `course.css`의 `@layer custom`에 추가한다.
