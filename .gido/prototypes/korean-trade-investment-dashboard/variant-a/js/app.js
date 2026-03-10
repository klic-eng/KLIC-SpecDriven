$(function () {
  const data = window.dashboardData;
  const components = window.dashboardComponents;
  const interactions = window.dashboardInteractions;

  $('#news-feed').html(components.renderNewsCards(data.issueNews));
  $('#timeline-list').html(components.renderTimeline(data.timeline));
  $('#detail-evidence').html(components.renderEvidence(data.detailCompany.evidence));
  $('#api-status-grid').html(components.renderApiStatus(data.apiStatuses));

  $('#generated-at').text(data.meta.generatedAt);
  $('#total-companies').text(`${data.meta.totalCompanies}개 기업`);
  $('#trust-warning-count').text(`${data.meta.trustWarningCount}건 주의`);
  $('#detail-company-title').text(data.detailCompany.name);
  $('#detail-company-summary').text(data.detailCompany.summary);

  $('#compare-company-list').html(data.compareCompanies.map((item) => `
    <article class="comparison-card">
      <div class="meta-inline">
        <strong>${item.company}</strong>
        <span class="tag">${item.sector}</span>
      </div>
      <div class="drawer-metric-list">
        <div class="drawer-metric"><span>수출 연관도</span><strong>${item.exportExposure}점</strong></div>
        <div class="drawer-metric"><span>성장 델타</span><strong>+${item.growthDelta}%</strong></div>
        <div class="drawer-metric"><span>환율 민감도</span><strong>${item.usdSensitivity}</strong></div>
      </div>
      <p class="text-sm text-secondary">${item.view}</p>
      <p class="text-xs text-tertiary">핵심 이슈: ${item.newsHeat}</p>
    </article>
  `).join(''));

  $('#map-cells').html(data.mapCells.map((item) => `
    <article class="heat-cell" data-level="${item.level}" tabindex="0" aria-label="${item.market} ${item.sector} 무역 연계 ${item.tradeScore}점">
      <div>
        <strong>${item.market}</strong>
        <p class="text-sm text-secondary">${item.sector}</p>
      </div>
      <div>
        <strong>${item.tradeScore}점</strong>
        <p class="text-xs text-tertiary">성장 델타 ${item.delta}</p>
      </div>
    </article>
  `).join(''));

  $('#exposure-list').html(data.exposureBreakdown.map((item) => `
    <article class="signal-card">
      <div class="meta-inline">
        <strong>${item.company}</strong>
        <span class="signal-pill" data-tone="${item.exportVsImport.includes('수출') ? 'safe' : 'warn'}">${item.exportVsImport}</span>
      </div>
      <div class="progress-row">
        <div class="meta-inline text-sm text-secondary"><span>미국 ${item.us}%</span><span>중국 ${item.china}%</span><span>유럽 ${item.europe}%</span></div>
        <div class="progress-bar"><span style="width:${item.us + item.china + item.europe}%;"></span></div>
      </div>
      <p class="text-sm text-secondary">${item.insight}</p>
    </article>
  `).join(''));

  $('#fx-scenario-list').html(data.fxScenarios.map((item) => `
    <article class="workflow-card">
      <div class="meta-inline">
        <strong>${item.band}</strong>
        <span class="tag">구간 영향</span>
      </div>
      <p class="text-sm text-secondary">수출측: ${item.exporters}</p>
      <p class="text-sm text-secondary">수입측: ${item.importers}</p>
      <p class="text-xs text-tertiary">${item.highlight}</p>
    </article>
  `).join(''));

  $('#insight-note-list').html(data.insightNotes.map((item) => `
    <article class="memo-card">
      <strong>${item.title}</strong>
      <p class="text-sm text-secondary">${item.detail}</p>
    </article>
  `).join(''));

  $('#news-ops-list').html(data.newsOps.map((item) => `
    <article class="status-item" data-tone="${item.failed > 15 ? 'danger' : 'warn'}">
      <div class="meta-inline">
        <strong>${item.queue}</strong>
        <span class="tag">재시도 ${item.retry}건</span>
      </div>
      <div class="drawer-metric-list">
        <div class="drawer-metric"><span>처리 건수</span><strong>${item.processed}건</strong></div>
        <div class="drawer-metric"><span>실패 건수</span><strong>${item.failed}건</strong></div>
      </div>
      <p class="text-sm text-secondary">${item.note}</p>
    </article>
  `).join(''));

  interactions.initTooltips();
  interactions.initScreenerTable();
  interactions.initCharts();
  interactions.bindInteractions();
  interactions.updateDrawerFromRow(data.screenerRows[0]);
  interactions.navigateTo('page-screener');

  $(document).on('click', '#btn-tour', interactions.startTour);
  $(document).on('click', '#btn-copy-summary', function () {
    const summary = `${data.detailCompany.name} / 수출 연관도 83점 / 성장 델타 +11.7% / 환율 민감도 0.68`;
    navigator.clipboard.writeText(summary).then(() => {
      components.showToast('success', '근거 요약을 클립보드에 복사했습니다.');
    });
  });
});
