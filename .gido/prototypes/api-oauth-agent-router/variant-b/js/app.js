window.RouterApp = (() => {
  function mountContent() {
    $('#critical-alert-strip').html(window.RouterComponents.renderAlertStrip());
    $('#status-card-grid').html(window.RouterComponents.renderStatusCards());
    $('#provider-map-slot').html(window.RouterComponents.renderProviderMap());
    $('#oauth-tile-grid').html(window.RouterComponents.renderOauthTiles());
    const riskQueueHtml = window.RouterComponents.renderRiskQueue();
    const streamHtml = window.RouterComponents.renderRequestStream();
    $('#risk-queue').html(riskQueueHtml);
    $('#risk-queue-rail').html(riskQueueHtml);
    $('#stream-feed').html(streamHtml);
    $('#stream-feed-rail').html(streamHtml);
    $('#incident-timeline').html(window.RouterComponents.renderTimeline());
    $('#fallback-card-grid').html(window.RouterComponents.renderFallbackCards());
    $('#failure-step-list').html(window.RouterComponents.renderFailureSteps());
    $('#audit-history-list').html(window.RouterComponents.renderAuditLogs());
    $('#recovery-action-list').html(window.RouterComponents.renderActionPanel());
    const agentHealthHtml = window.RouterComponents.renderAgentHealth();
    $('#agent-health-grid').html(agentHealthHtml);
    $('#agent-health-grid-secondary').html(agentHealthHtml);
    $('#token-alert-queue').html(riskQueueHtml);
    $('#failure-step-list-secondary').html(window.RouterComponents.renderFailureSteps());
  }

  function renderSummary() {
    const summary = window.RouterMockData.summary;
    $('#summary-generated-at').text(summary.generatedAt);
    $('#live-updated-at').text(dayjs().format('HH:mm:ss'));
    $('#hero-request-rate').attr('data-countup', summary.totalRequestsPerMin).text('0');
    $('#hero-auth-rate').attr('data-countup', summary.authSuccessRate).attr('data-decimals', '1').text('0');
    $('#hero-expiring-tokens').attr('data-countup', summary.expiringTokens).text('0');
    $('#hero-critical-alerts').attr('data-countup', summary.criticalAlerts).text('0');
  }

  function initDefaultPage() {
    window.RouterInteractions.navigateTo('dashboard');
  }

  function init() {
    mountContent();
    renderSummary();
    window.RouterInteractions.init();
    initDefaultPage();
  }

  return { init };
})();

$(function onReady() {
  window.RouterApp.init();
});
