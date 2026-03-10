window.ControlPlaneComponents = (() => {
  const data = window.ControlPlaneData;

  function badge(label, tone = 'safe') {
    return `<span class="status-pill" data-tone="${tone}">${label}</span>`;
  }

  function metricCard(item) {
    return `
      <article class="card metric-card">
        <div class="card__body">
          <div class="flex items-center justify-between mb-8">
            <span class="text-secondary">${item.label}</span>
            ${badge(item.delta, item.tone)}
          </div>
          <div class="metric-card__value">${item.value}</div>
          <p class="text-tertiary mt-8">최근 24시간 기준 운영 경로 집계</p>
        </div>
      </article>
    `;
  }

  function providerRows() {
    return data.providers.map((item) => `
      <tr>
        <td>${item.name}</td>
        <td>${item.status}</td>
        <td>${item.auth}</td>
        <td>${item.region}</td>
        <td>${item.p95}ms</td>
        <td>${item.models}</td>
        <td>${item.note}</td>
      </tr>
    `).join('');
  }

  function modelRows() {
    return data.models.map((item) => `
      <tr>
        <td><span class="code-inline">${item.alias}</span></td>
        <td>${item.resolved}</td>
        <td>${item.provider}</td>
        <td>${item.slot}</td>
        <td>${item.pinning}</td>
        <td>${item.support}</td>
      </tr>
    `).join('');
  }

  function gatewayCards() {
    return data.gateways.map((item) => `
      <article class="registry-item">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.name}</strong>
          ${badge(item.compatibility, item.compatibility === '완전' ? 'safe' : item.compatibility === '부분' || item.compatibility === '조건부' ? 'warn' : 'danger')}
        </div>
        <div class="grid gap-8 text-secondary">
          <div>유형: ${item.type}</div>
          <div>Trust surface: ${item.trust}</div>
          <div>Provider-native auth skip: ${item.authSkip}</div>
          <div>${item.note}</div>
        </div>
      </article>
    `).join('');
  }

  function compatibilityRows() {
    return data.compatibilityMatrix.map((row) => {
      const state = row[4].includes('지원') ? 'supported' : row[4].includes('부분') || row[4].includes('검증') ? 'partial' : 'unsupported';
      return `
        <tr>
          <td>${row[0]}</td>
          <td>${row[1]}</td>
          <td>${row[2]}</td>
          <td>${row[3]}</td>
          <td><span class="matrix-state" data-state="${state}">${row[4]}</span></td>
          <td>${row[5]}</td>
          <td>${row[6]}</td>
        </tr>
      `;
    }).join('');
  }

  function routeRuleCards() {
    return data.routeRules.map((item) => `
      <article class="trace-step">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.task}</strong>
          ${badge(item.confidence, 'safe')}
        </div>
        <div class="grid gap-6 text-secondary">
          <div>Primary: ${item.primary}</div>
          <div>Fallback: ${item.fallback}</div>
          <div>Transform: <span class="code-inline">${item.transform}</span></div>
        </div>
      </article>
    `).join('');
  }

  function fallbackSteps() {
    return data.fallbackChain.map((item) => `
      <article class="playbook-step">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>Step ${item.step}</strong>
          ${badge(item.trigger, item.step < 3 ? 'warn' : 'danger')}
        </div>
        <div class="text-primary mb-6">${item.route}</div>
        <div class="text-secondary">${item.action}</div>
      </article>
    `).join('');
  }

  function taskRouteRows() {
    return data.taskRoutes.map((item) => `
      <tr>
        <td>${item.type}</td>
        <td>${item.model}</td>
        <td>${item.reason}</td>
        <td>${item.latency}</td>
      </tr>
    `).join('');
  }

  function traceItems() {
    return data.traces.map((item) => `
      <article class="trace-step" data-highlight="${item.highlight}">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.title}</strong>
          <span class="tag-pill">${item.time}</span>
        </div>
        <p class="text-secondary">${item.desc}</p>
      </article>
    `).join('');
  }

  function timelineItems() {
    return data.timeline.map((item) => `
      <article class="timeline-event" data-highlight="${item.highlight}">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.time}</strong>
          ${badge(item.state, item.state === '정상' ? 'safe' : item.state === '변환' ? 'warn' : 'danger')}
        </div>
        <div class="text-primary mb-6">${item.route}</div>
        <div class="text-secondary">${item.summary}</div>
      </article>
    `).join('');
  }

  function incidentCards() {
    return data.incidents.map((item) => `
      <article class="incident-item">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.class}</strong>
          ${badge(item.count + '건', item.severity)}
        </div>
        <div class="text-secondary">담당: ${item.owner}</div>
      </article>
    `).join('');
  }

  function knowledgeItems() {
    return data.knowledgeBase.map((item) => `
      <article class="knowledge-item">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.title}</strong>
          <span class="tag-pill">${item.code}</span>
        </div>
        <p class="text-secondary mb-8">${item.summary}</p>
        <div class="text-primary">권장 조치: ${item.action}</div>
      </article>
    `).join('');
  }

  function playbookItems() {
    return data.playbook.map((item) => `
      <article class="playbook-step">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.step}</strong>
          <span class="tag-pill">${item.eta}</span>
        </div>
        <div class="text-secondary mb-6">담당: ${item.owner}</div>
        <div>${item.detail}</div>
      </article>
    `).join('');
  }

  function setupItems() {
    return data.setupChecklist.map((item) => `
      <article class="setup-item">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.item}</strong>
          ${badge(item.state, item.state === '완료' ? 'safe' : item.state === '진행 중' ? 'warn' : 'danger')}
        </div>
        <div class="text-secondary">${item.note}</div>
      </article>
    `).join('');
  }

  function presetItems() {
    return data.presets.map((item) => `
      <article class="preset-item">
        <div class="flex items-center justify-between gap-8 mb-8">
          <strong>${item.team}</strong>
          ${badge(item.adoption, 'safe')}
        </div>
        <div class="grid gap-6 text-secondary">
          <div>Preset: <span class="code-inline">${item.preset}</span></div>
          <div>Rollout: ${item.rollout}</div>
          <div>${item.note}</div>
        </div>
      </article>
    `).join('');
  }

  function trustItems() {
    return data.trustSurface.map((item) => `
      <div class="mini-stat">
        <span>${item.label}</span>
        <strong>${item.value}</strong>
      </div>
    `).join('');
  }

  return {
    badge,
    metricCard,
    providerRows,
    modelRows,
    gatewayCards,
    compatibilityRows,
    routeRuleCards,
    fallbackSteps,
    taskRouteRows,
    traceItems,
    timelineItems,
    incidentCards,
    knowledgeItems,
    playbookItems,
    setupItems,
    presetItems,
    trustItems
  };
})();
