# Interactive Elements Reference — v2

4대 시각화 요소 + 코드 번역 + 용어집 툴팁의 구현 패턴.
퀴즈는 v2에서 삭제됨.

## Table of Contents
1. [Vis-network 아키텍처 맵](#1-vis-network-아키텍처-맵)
2. [Group Chat 시뮬레이션](#2-group-chat-시뮬레이션)
3. [ApexCharts 데이터 차트](#3-apexcharts-데이터-차트)
4. [Fullpage.js 섹션](#4-fullpagejs-섹션)
5. [코드↔한국어 번역 블록](#5-코드한국어-번역-블록)
6. [용어집 Tippy 툴팁](#6-용어집-tippy-툴팁)
7. [콜아웃 박스](#7-콜아웃-박스)
8. [Reduced Motion 대응](#8-reduced-motion-대응)

---

## 1. Vis-network 아키텍처 맵

### HTML

```html
<div class="arch-map-container" aria-label="아키텍처 맵: 코어 4개, 인프라 2개, 외부 1개 노드">
  <div class="arch-map-controls">
    <label><input type="checkbox" data-group="core" checked> 코어</label>
    <label><input type="checkbox" data-group="infra" checked> 인프라</label>
    <label><input type="checkbox" data-group="external" checked> 외부</label>
    <label><input type="checkbox" data-group="test" checked> 테스트</label>
  </div>
  <div id="arch-map-m2" class="arch-map" style="height: 500px;"></div>
</div>
```

### JS (components.js)

```javascript
function renderArchMap(containerId, moduleId) {
  const mapData = APP_DATA.archMap;
  const groups = mapData.groups;

  const nodes = new vis.DataSet(
    mapData.nodes
      .filter(n => !n.modules || n.modules.includes(moduleId))
      .map(n => ({
        id: n.id,
        label: n.label,
        group: n.group,
        color: {
          background: groups[n.group].color + '20',
          border: groups[n.group].color,
          highlight: { background: groups[n.group].color + '40', border: groups[n.group].color }
        },
        font: { color: '#e2e8f0', size: 14 },
        shape: 'box',
        borderWidth: 2,
        margin: 10
      }))
  );

  const edges = new vis.DataSet(
    mapData.edges
      .filter(e => nodes.get(e.from) && nodes.get(e.to))
      .map(e => ({
        from: e.from, to: e.to,
        label: e.label,
        width: e.weight,
        arrows: 'to',
        color: { color: '#64748b', highlight: '#94a3b8' },
        font: { color: '#94a3b8', size: 11, align: 'middle' }
      }))
  );

  const container = document.getElementById(containerId);
  const network = new vis.Network(container, { nodes, edges }, {
    layout: { hierarchical: { direction: 'UD', sortMethod: 'directed', levelSeparation: 120 } },
    physics: { enabled: false },
    interaction: { hover: true, zoomView: true, dragView: true }
  });

  // 노드 클릭 → 팝업
  network.on('click', function(params) {
    if (params.nodes.length > 0) {
      const nodeData = mapData.nodes.find(n => n.id === params.nodes[0]);
      if (nodeData) showNodePopup(container, params.pointer.DOM, nodeData);
    }
  });

  return network;
}

function showNodePopup(container, pos, nodeData) {
  document.querySelectorAll('.node-popup-wrap').forEach(e => e.remove());

  const rect = container.getBoundingClientRect();
  const el = document.createElement('div');
  el.className = 'node-popup-wrap';
  el.style.cssText = `position:fixed;left:${rect.left + pos.x}px;top:${rect.top + pos.y - 10}px;z-index:1000;`;
  el.innerHTML = `
    <div class="node-popup card">
      <strong>${nodeData.label}</strong>
      ${nodeData.file ? `<div style="font-family:var(--font-mono);font-size:var(--text-xs)">${nodeData.file}</div>` : ''}
      ${nodeData.lines ? `<div>${nodeData.lines}줄</div>` : ''}
      <div>${nodeData.role}</div>
    </div>
  `;
  document.body.appendChild(el);
  setTimeout(() => el.remove(), 3000);
  document.addEventListener('click', () => el.remove(), { once: true });
}
```

### 레이어 토글 (interactions.js)

```javascript
function initArchMapFilters(containerId) {
  const wrap = document.getElementById(containerId).closest('.arch-map-container');
  wrap.querySelectorAll('[data-group]').forEach(cb => {
    cb.addEventListener('change', () => {
      const active = Array.from(wrap.querySelectorAll('[data-group]:checked')).map(c => c.dataset.group);
      APP_DATA.archMap.nodes.forEach(node => {
        network.body.data.nodes.update({ id: node.id, hidden: !active.includes(node.group) });
      });
    });
  });
}
```

---

## 2. Group Chat 시뮬레이션

### HTML

```html
<div class="module-chat" data-chat-id="auth-flow">
  <div class="chat-header">
    <span class="chat-title">로그인 요청이 들어오면</span>
  </div>
  <div class="chat-messages"></div>
  <div class="chat-controls">
    <button class="btn btn--sm btn--ghost chat-replay">▶ 다시 재생</button>
    <button class="btn btn--sm btn--ghost chat-pause">⏸ 일시정지</button>
  </div>
</div>
```

### CSS (course.css)

```css
@layer custom {
  .module-chat {
    background: var(--color-surface);
    border-radius: var(--radius-lg);
    padding: var(--space-6);
    box-shadow: var(--shadow-md);
    max-width: 600px;
    margin: var(--space-8) auto;
  }
  .chat-messages {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-height: 200px;
  }
  .chat-bubble {
    max-width: 80%;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
    opacity: 0;
    transform: translateY(10px);
    transition: opacity 0.3s, transform 0.3s;
  }
  .chat-bubble.visible { opacity: 1; transform: translateY(0); }
  .chat-bubble.left { align-self: flex-start; }
  .chat-bubble.right { align-self: flex-end; }
  .chat-actor {
    font-weight: 700;
    font-size: var(--text-xs);
    font-family: var(--font-mono);
  }
  .chat-controls {
    margin-top: var(--space-4);
    display: flex;
    gap: var(--space-2);
    justify-content: center;
  }
}
```

### JS (components.js)

```javascript
function renderChat(containerEl, chatId) {
  const chat = APP_DATA.chats.find(c => c.id === chatId);
  if (!chat) return;

  const messagesEl = containerEl.querySelector('.chat-messages');
  let currentIndex = 0;
  let paused = false;

  function playMessages() {
    if (currentIndex >= chat.messages.length || paused) return;
    const msg = chat.messages[currentIndex];
    const isLeft = currentIndex % 2 === 0;

    const bubble = document.createElement('div');
    bubble.className = `chat-bubble ${isLeft ? 'left' : 'right'}`;
    bubble.style.borderLeft = `3px solid ${msg.color}`;
    bubble.style.background = msg.color + '15';
    bubble.innerHTML = `
      <div class="chat-actor" style="color:${msg.color}">${msg.actor}</div>
      <div class="chat-text"></div>
      <div style="font-size:var(--text-xs);opacity:.5;font-family:var(--font-mono)">${msg.file || ''}</div>
    `;
    messagesEl.appendChild(bubble);

    if (msg.file) tippy(bubble, { content: '📁 ' + msg.file, theme: 'dark' });

    requestAnimationFrame(() => {
      bubble.classList.add('visible');
      const textEl = bubble.querySelector('.chat-text');
      const chars = msg.msg.split('');
      let idx = 0;

      anime({
        targets: {},
        duration: chars.length * 50,
        easing: 'linear',
        update: (anim) => {
          const p = Math.floor((anim.progress / 100) * chars.length);
          if (p > idx) { textEl.textContent = chars.slice(0, p).join(''); idx = p; }
        },
        complete: () => {
          textEl.textContent = msg.msg;
          currentIndex++;
          setTimeout(playMessages, 600);
        }
      });
    });
  }

  containerEl.querySelector('.chat-replay').onclick = () => {
    currentIndex = 0; paused = false; messagesEl.innerHTML = ''; playMessages();
  };
  containerEl.querySelector('.chat-pause').onclick = () => {
    paused = !paused; if (!paused) playMessages();
  };

  return { play: playMessages };
}
```

---

## 3. ApexCharts 데이터 차트

### HTML

```html
<div class="chart-container" data-chart-id="code-volume">
  <div style="font-weight:700;margin-bottom:var(--space-3)">기능별 코드량</div>
  <div id="chart-code-volume" style="height:300px"></div>
  <table class="sr-only" aria-label="기능별 코드량"><thead><tr><th>컴포넌트</th><th>줄수</th></tr></thead><tbody></tbody></table>
</div>
```

### JS (components.js)

```javascript
function renderChart(containerId, chartId) {
  const cd = APP_DATA.charts.find(c => c.id === chartId);
  if (!cd) return;

  const isDark = document.documentElement.getAttribute('data-theme') === 'dark';
  const base = {
    chart: { background: 'transparent', toolbar: { show: false } },
    theme: { mode: isDark ? 'dark' : 'light' },
    grid: { borderColor: 'rgba(255,255,255,0.06)' }
  };

  const types = {
    bar:   { chart: { type: 'bar', height: 300 }, plotOptions: { bar: { horizontal: true, borderRadius: 4 } }, xaxis: { categories: cd.data.categories }, series: cd.data.series },
    line:  { chart: { type: 'line', height: 300 }, xaxis: { categories: cd.data.categories }, series: cd.data.series, stroke: { curve: 'smooth', width: 2 } },
    donut: { chart: { type: 'donut', height: 300 }, labels: cd.data.categories, series: cd.data.series[0].data },
    radar: { chart: { type: 'radar', height: 350 }, xaxis: { categories: cd.data.categories }, series: cd.data.series }
  };

  const opts = { ...base, ...types[cd.type] };
  opts.chart = { ...base.chart, ...types[cd.type].chart };

  const chart = new ApexCharts(document.getElementById(containerId), opts);
  chart.render();
  return chart;
}
```

---

## 4. Fullpage.js 섹션

### app.js 초기화

```javascript
document.addEventListener('DOMContentLoaded', function() {
  new fullpage('#fullpage', {
    autoScrolling: true,
    scrollOverflow: true,
    navigation: true,
    navigationPosition: 'right',
    scrollingSpeed: 700,
    fitToSection: false,
    css3: true,
    anchors: APP_DATA.modules.map(m => m.id),
    navigationTooltips: APP_DATA.modules.map(m => m.title),
    afterLoad: function(origin, destination) {
      initModuleVisualizations(destination.anchor);
    }
  });

  tippy('[data-tippy-content]', {
    placement: 'top', theme: 'light-border', maxWidth: 280,
    appendTo: document.body, delay: [200, 0], touch: ['hold', 300]
  });
});

function initModuleVisualizations(moduleId) {
  // 차트
  APP_DATA.charts.filter(c => c.module === moduleId).forEach(c => {
    const el = document.getElementById('chart-' + c.id);
    if (el && !el.dataset.init) { renderChart('chart-' + c.id, c.id); el.dataset.init = '1'; }
  });
  // 맵
  const map = document.getElementById('arch-map-' + moduleId);
  if (map && !map.dataset.init) { renderArchMap('arch-map-' + moduleId, moduleId); map.dataset.init = '1'; }
  // 채팅
  document.querySelectorAll(`[data-anchor="${moduleId}"] .module-chat`).forEach(el => {
    if (!el.dataset.init) { renderChat(el, el.dataset.chatId).play(); el.dataset.init = '1'; }
  });
}
```

---

## 5. 코드↔한국어 번역 블록

### HTML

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

### CSS (course.css)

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
<span data-tippy-content="API: 두 프로그램이 대화하는 규칙. 식당의 메뉴판처럼 어떤 요청이 가능한지 정의">API</span>
```

초기화는 app.js에서 전역:
```javascript
tippy('[data-tippy-content]', {
  placement: 'top',
  theme: 'light-border',
  maxWidth: 280,
  appendTo: document.body,    // 클리핑 방지 필수
  delay: [200, 0],
  touch: ['hold', 300]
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
}
```

JS:
```javascript
const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
if (prefersReducedMotion) {
  // 타이핑 효과 없이 즉시 텍스트 표시
  // Fullpage scrollingSpeed를 0으로
}
```
