window.dashboardComponents = (() => {
  let notyf;

  function getNotyf() {
    if (!notyf) {
      notyf = new window.Notyf({
        duration: 2800,
        position: { x: 'right', y: 'top' },
        dismissible: true,
        types: [
          { type: 'success', background: '#16a34a', icon: false },
          { type: 'error', background: '#dc2626', icon: false },
          { type: 'warning', background: '#f59e0b', icon: false }
        ]
      });
    }
    return notyf;
  }

  function showToast(type, message) {
    const notifier = getNotyf();
    if (type === 'error') {
      notifier.error(message);
      return;
    }
    if (type === 'warning') {
      notifier.open({ type: 'warning', message });
      return;
    }
    notifier.success(message);
  }

  function showConfirm(options) {
    return Swal.fire({
      title: options.title,
      text: options.text,
      icon: options.icon || 'question',
      confirmButtonText: options.confirmButtonText || '확인',
      cancelButtonText: options.cancelButtonText || '취소',
      showCancelButton: true,
      reverseButtons: true,
      focusCancel: true
    });
  }

  function renderNewsCards(items) {
    return items.map((item) => `
      <article class="news-card" data-tone="${item.tone}" data-id="${item.id}">
        <div class="meta-inline">
          <span class="signal-pill" data-tone="${item.tone}">${item.company}</span>
          <span class="text-caption text-tertiary">${item.publishedAt} · ${item.source}</span>
        </div>
        <h3 class="text-lg">${item.title}</h3>
        <p class="text-sm text-secondary">${item.summary}</p>
        <div class="news-card__tags">
          ${item.tags.map((tag) => `<span class="tag">${tag}</span>`).join('')}
        </div>
      </article>
    `).join('');
  }

  function renderTimeline(items) {
    return items.map((item) => `
      <article class="timeline-item" data-tone="${item.tone}">
        <div class="meta-inline">
          <strong>${item.time}</strong>
          <span class="signal-pill" data-tone="${item.tone}">${item.tone === 'safe' ? '정상' : item.tone === 'warn' ? '주의' : '조치 필요'}</span>
        </div>
        <strong>${item.title}</strong>
        <p class="text-sm text-secondary">${item.detail}</p>
      </article>
    `).join('');
  }

  function renderEvidence(items) {
    return items.map((item) => `
      <article class="evidence-item">
        <div class="meta-inline">
          <strong>${item.label}</strong>
          <span class="tag tooltip-meta" data-tippy-content="산식: ${item.formula}">산식</span>
        </div>
        <div class="text-2xl font-semibold">${item.value}</div>
        <p class="text-sm text-secondary">출처: ${item.source}</p>
        <p class="text-xs text-tertiary">기준 시각: ${item.updatedAt}</p>
      </article>
    `).join('');
  }

  function renderApiStatus(items) {
    return items.map((item) => {
      const tone = item.status === '정상' ? 'safe' : item.status === '주의' ? 'warn' : 'danger';
      return `
        <article class="ops-card">
          <div class="meta-inline">
            <strong>${item.name}</strong>
            <span class="signal-pill" data-tone="${tone}">${item.status}</span>
          </div>
          <div class="drawer-metric-list">
            <div class="drawer-metric"><span>평균 지연</span><strong>${item.latency}</strong></div>
            <div class="drawer-metric"><span>성공률</span><strong>${item.successRate}%</strong></div>
            <div class="drawer-metric"><span>최근 동기화</span><strong>${item.syncAt}</strong></div>
          </div>
          <p class="text-sm text-secondary">${item.issue}</p>
        </article>
      `;
    }).join('');
  }

  return {
    showToast,
    showConfirm,
    renderNewsCards,
    renderTimeline,
    renderEvidence,
    renderApiStatus
  };
})();
