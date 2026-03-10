window.RouterComponents = (() => {
  const data = window.RouterMockData;

  function escapeHtml(value) {
    return DOMPurify.sanitize(String(value));
  }

  function renderStatusPill(state) {
    return `<span class="status-pill" data-state="${escapeHtml(state)}"><i class="ri-alarm-warning-line"></i>${escapeHtml(state)}</span>`;
  }

  function renderAlertStrip() {
    return `
      <div class="alert-strip pulse-ring" data-alert-level="${escapeHtml(data.alertStrip.level)}">
        <div class="flex items-center gap-3">
          <span class="status-pill" data-state="${escapeHtml(data.alertStrip.level)}"><i class="ri-error-warning-line"></i>${escapeHtml(data.alertStrip.level)}</span>
          <div>
            <p class="text-sm font-semibold mb-1">${escapeHtml(data.alertStrip.title)}</p>
            <p class="text-xs muted-text">${escapeHtml(data.alertStrip.description)}</p>
          </div>
        </div>
        <button class="btn btn--danger" id="btn-open-recovery">${escapeHtml(data.alertStrip.actionLabel)}</button>
      </div>
    `;
  }

  function renderStatusCards() {
    return data.statusCards.map((card) => `
      <article class="metric-card" data-id="${escapeHtml(card.id)}" data-status="${escapeHtml(card.status)}">
        <div class="flex items-start justify-between gap-3 mb-3">
          <div>
            <p class="text-xs muted-text mb-1">${escapeHtml(card.label)}</p>
            <p class="metric-card__value">${escapeHtml(card.value)}</p>
          </div>
          ${renderStatusPill(card.status)}
        </div>
        <p class="text-sm metric-card__delta" data-trend="${escapeHtml(card.trend)}">${escapeHtml(card.delta)}</p>
        <p class="text-xs muted-text mt-2">${escapeHtml(card.hint)}</p>
        <div class="health-bar mt-4" aria-hidden="true"><span style="width:${card.progress}%"></span></div>
      </article>
    `).join('');
  }

  function renderProviderMap() {
    return `
      <div class="provider-map__canvas" id="provider-map-canvas" aria-label="공급자 상태 맵"></div>
    `;
  }

  function renderOauthTiles() {
    return data.oauthTiles.map((tile) => `
      <article class="oauth-tile" data-status="${escapeHtml(tile.state)}" data-id="${escapeHtml(tile.id)}">
        <div class="flex items-start justify-between gap-3 mb-3">
          <div>
            <p class="text-sm font-semibold mb-1">${escapeHtml(tile.provider)}</p>
            <p class="text-xs muted-text">${escapeHtml(tile.agent)}</p>
          </div>
          ${renderStatusPill(tile.state)}
        </div>
        <p class="text-xs muted-text mb-2">담당: ${escapeHtml(tile.owner)}</p>
        <p class="text-sm mb-3">${escapeHtml(tile.note)}</p>
        <div class="oauth-tile__scope-list mb-3">
          ${tile.scopes.map((scope) => `<span class="risk-chip mono-text">${escapeHtml(scope)}</span>`).join('')}
        </div>
        <div class="oauth-tile__footer">
          <span class="text-xs muted-text">만료 예정 ${escapeHtml(tile.expiresAt)}</span>
          <button class="btn btn--secondary btn--sm btn-token-detail" data-token-id="${escapeHtml(tile.id)}">상세 보기</button>
        </div>
      </article>
    `).join('');
  }

  function renderRiskQueue() {
    return data.riskQueue.map((item, index) => `
      <article class="queue-item" data-level="${escapeHtml(item.level)}">
        <div class="flex items-start gap-3">
          <div class="queue-rank">${index + 1}</div>
          <div class="flex-1 min-w-0">
            <div class="flex items-center justify-between gap-3 mb-2">
              <p class="text-sm font-semibold">${escapeHtml(item.title)}</p>
              ${renderStatusPill(item.level)}
            </div>
            <p class="text-xs muted-text">담당 ${escapeHtml(item.owner)} · 마감 ${escapeHtml(item.due)}</p>
            <p class="text-sm mt-2">${escapeHtml(item.impact)}</p>
          </div>
        </div>
      </article>
    `).join('');
  }

  function renderRequestStream() {
    return data.requestStream.map((item) => `
      <article class="stream-item" data-status="${escapeHtml(item.status)}" tabindex="0">
        <div class="flex items-start justify-between gap-3">
          <div>
            <p class="text-sm font-semibold">${escapeHtml(item.agent)}</p>
            <p class="text-xs muted-text mono-text">${escapeHtml(item.id)} · ${escapeHtml(item.time)}</p>
          </div>
          ${renderStatusPill(item.status === '정상' ? '정상' : item.status === 'fallback' ? '경고' : '위험')}
        </div>
        <p class="text-sm">${escapeHtml(item.route)}</p>
        <p class="text-xs muted-text">${escapeHtml(item.detail)}</p>
        <div class="stream-meta">
          <span class="risk-chip">지연 ${escapeHtml(item.latency)}</span>
          <button class="btn btn--ghost btn--sm btn-trace-request" data-request-id="${escapeHtml(item.id)}">단계 추적</button>
        </div>
      </article>
    `).join('');
  }

  function renderTimeline() {
    return data.incidentTimeline.map((item) => `
      <article class="timeline-item" data-level="${escapeHtml(item.level)}">
        <div class="flex items-center justify-between gap-3">
          <p class="text-sm font-semibold">${escapeHtml(item.title)}</p>
          ${renderStatusPill(item.level)}
        </div>
        <p class="text-xs muted-text">${escapeHtml(item.id)} · ${escapeHtml(item.time)}</p>
        <p class="text-sm mt-2">${escapeHtml(item.description)}</p>
      </article>
    `).join('');
  }

  function renderFallbackCards() {
    return data.fallbackEvents.map((item) => `
      <article class="signal-card" data-status="${escapeHtml(item.state)}">
        <div class="flex items-start justify-between gap-3 mb-3">
          <div>
            <p class="text-xs muted-text mb-1">${escapeHtml(item.label)}</p>
            <p class="signal-card__value">${escapeHtml(String(item.value))}</p>
          </div>
          ${renderStatusPill(item.state)}
        </div>
        <div class="signal-card__footer">
          <span class="text-xs muted-text">변화율 ${escapeHtml(item.change)}</span>
          <button class="btn btn--ghost btn--sm btn-open-recovery" data-action-context="${escapeHtml(item.label)}">복구 연결</button>
        </div>
      </article>
    `).join('');
  }

  function renderFailureSteps() {
    return data.failureSteps.map((step, index) => `
      <div class="failure-step" data-state="${escapeHtml(step.state)}">
        <p class="text-xs muted-text mb-1">${index + 1}단계 · ${escapeHtml(step.step)}</p>
        <p class="text-sm font-semibold mb-1">${escapeHtml(step.detail)}</p>
      </div>
    `).join('');
  }

  function renderAuditLogs() {
    return data.auditLogs.map((item) => `
      <article class="history-item" data-level="${escapeHtml(item.level)}" data-status="${escapeHtml(item.status)}">
        <div class="flex items-center justify-between gap-3">
          <p class="text-sm font-semibold">${escapeHtml(item.action)}</p>
          ${renderStatusPill(item.level)}
        </div>
        <div class="history-meta">
          <span class="risk-chip mono-text">${escapeHtml(item.id)}</span>
          <span class="risk-chip">${escapeHtml(item.actor)}</span>
          <span class="risk-chip">${escapeHtml(item.status)}</span>
        </div>
        <p class="text-xs muted-text">${escapeHtml(item.time)} · ${escapeHtml(item.target)}</p>
      </article>
    `).join('');
  }

  function renderActionPanel() {
    return data.actionPanel.map((item) => `
      <article class="action-card" data-level="${escapeHtml(item.level)}" data-action-id="${escapeHtml(item.id)}">
        <div class="flex items-start justify-between gap-3">
          <div>
            <p class="text-sm font-semibold mb-1">${escapeHtml(item.title)}</p>
            <p class="text-xs muted-text">담당 ${escapeHtml(item.owner)}</p>
          </div>
          ${renderStatusPill(item.level)}
        </div>
        <p class="text-sm">${escapeHtml(item.description)}</p>
        <div class="action-card__footer">
          <span class="text-xs muted-text">${escapeHtml(item.impact)}</span>
          <button class="btn btn--danger btn--sm btn-run-action" data-action-id="${escapeHtml(item.id)}">${escapeHtml(item.actionLabel)}</button>
        </div>
      </article>
    `).join('');
  }

  function renderAgentHealth() {
    return data.agentHealth.map((item) => `
      <article class="agent-card" data-status="${escapeHtml(item.state)}">
        <div class="flex items-center justify-between gap-3 mb-3">
          <div>
            <p class="text-sm font-semibold">${escapeHtml(item.name)}</p>
            <p class="text-xs muted-text">${escapeHtml(item.provider)}</p>
          </div>
          ${renderStatusPill(item.state)}
        </div>
        <div class="flex items-center justify-between gap-3 text-xs">
          <span>성공률 ${escapeHtml(String(item.successRate))}%</span>
          <span>대기열 ${escapeHtml(item.queue)}</span>
        </div>
        <div class="health-bar mt-3"><span style="width:${item.successRate}%"></span></div>
      </article>
    `).join('');
  }

  return {
    renderAlertStrip,
    renderStatusCards,
    renderProviderMap,
    renderOauthTiles,
    renderRiskQueue,
    renderRequestStream,
    renderTimeline,
    renderFallbackCards,
    renderFailureSteps,
    renderAuditLogs,
    renderActionPanel,
    renderAgentHealth,
    renderStatusPill
  };
})();
