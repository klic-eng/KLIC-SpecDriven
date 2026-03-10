$(function () {
  const data = window.ControlPlaneData;
  const components = window.ControlPlaneComponents;

  $('#generated-at').text(data.generatedAt);
  $('#kpi-grid').html(data.kpis.map(components.metricCard).join(''));
  $('#provider-registry-rows').html(components.providerRows());
  $('#model-registry-rows').html(components.modelRows());
  $('#gateway-grid').html(components.gatewayCards());
  $('#compatibility-rows').html(components.compatibilityRows());
  $('#routing-rule-list').html(components.routeRuleCards());
  $('#fallback-list').html(components.fallbackSteps());
  $('#task-route-rows').html(components.taskRouteRows());
  $('#trace-list').html(components.traceItems());
  $('#timeline-list').html(components.timelineItems());
  $('#incident-grid').html(components.incidentCards());
  $('#knowledge-list').html(components.knowledgeItems());
  $('#playbook-list').html(components.playbookItems());
  $('#setup-grid').html(components.setupItems());
  $('#preset-grid').html(components.presetItems());
  $('#trust-surface-list').html(components.trustItems());
  $('#transform-diff').html([
    ...data.transforms.before.map((line) => `<div class="diff-line--before">- ${line}</div>`),
    ...data.transforms.after.map((line) => `<div class="diff-line--after">+ ${line}</div>`)
  ].join(''));

  const sidebarGroups = data.pages.reduce((acc, page) => {
    acc[page.section] = acc[page.section] || [];
    acc[page.section].push(page);
    return acc;
  }, {});

  $('#sidebar-nav').html(Object.entries(sidebarGroups).map(([section, pages]) => `
    <div class="sidebar-nav__group">
      <div class="sidebar-section__title text-xs text-tertiary mb-8">${section}</div>
      ${pages.map((page) => `
        <button class="sidebar-nav__item" type="button" data-nav="${page.id}">
          <i class="sidebar-nav__icon ${page.icon}"></i>
          <span class="sidebar-nav__label">${page.label}</span>
        </button>
      `).join('')}
    </div>
  `).join(''));

  $('#mobile-nav').html(data.pages.slice(0, 8).map((page) => `
    <button class="btn btn--secondary btn--sm" type="button" data-nav="${page.id}">${page.label}</button>
  `).join(''));

  window.ControlPlaneInteractions.init();
});
