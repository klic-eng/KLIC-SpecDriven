window.renderVariantA = function renderVariantA() {
  const data = window.PROTOTYPE_DATA;
  const kpi = document.querySelector('[data-kpi-grid]');
  if (kpi) {
    kpi.innerHTML = [
      ['활성 라우트', data.summary.activeRoutes],
      ['인증 리스크', data.summary.authRisk],
      ['fallback 비율', data.summary.fallbackRate],
      ['월 예상 비용', data.summary.monthlyCost]
    ].map(([label, value]) => `<article class="card"><p class="text-muted">${label}</p><p class="metric-card__value">${value}</p></article>`).join('');
  }
};
