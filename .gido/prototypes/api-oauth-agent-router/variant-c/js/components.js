window.RouterPrototypeComponents = (() => {
  const data = window.RouterPrototypeData;

  const statusBadgeClass = (status) => {
    if (/완료|준비/.test(status)) return 'badge badge--success';
    if (/주의|확인 필요/.test(status)) return 'badge badge--warning';
    if (/연결 필요|입력 필요/.test(status)) return 'badge badge--danger';
    return 'badge badge--neutral';
  };

  const renderProgress = (state) => data.pages.map((page, index) => {
    const currentIndex = data.pages.findIndex((item) => item.id === state.currentPage);
    const isActive = state.currentPage === page.id;
    const isComplete = index < currentIndex;

    return `
      <button class="router-progress__item ${isActive ? 'is-active' : ''} ${isComplete ? 'is-complete' : ''}" type="button" data-page-target="${page.id}" aria-label="${page.step}단계 ${page.title}">
        <span class="router-progress__number">${page.step}</span>
        <div>
          <strong class="text-md">${page.short}</strong>
          <p class="text-sm text-muted mt-4">${page.status}</p>
        </div>
      </button>
    `;
  }).join('');

  const renderProviders = (state) => data.providers.map((provider) => `
    <article class="router-choice ${state.selectedProvider === provider.id ? 'is-selected' : ''}" tabindex="0" role="button" aria-pressed="${state.selectedProvider === provider.id}" data-provider-id="${provider.id}">
      <div class="router-choice__header">
        <span class="router-provider-logo"><i class="${provider.icon}"></i></span>
        <span class="${statusBadgeClass(provider.status)}">${provider.status}</span>
      </div>
      <div class="grid gap-8">
        <h3 class="text-lg font-semibold">${provider.name}</h3>
        <p class="text-sm text-muted">${provider.summary}</p>
      </div>
      <ul class="router-list text-sm">
        <li><i class="ri-checkbox-circle-line"></i><span>연결 방식: ${provider.type}</span></li>
        <li><i class="ri-route-line"></i><span>대표 흐름: ${provider.testRoute}</span></li>
        <li><i class="ri-customer-service-2-line"></i><span>${provider.support}</span></li>
      </ul>
    </article>
  `).join('');

  const renderPlans = (state) => data.plans.map((plan) => `
    <article class="router-plan ${state.selectedPlan === plan.id ? 'router-choice is-selected' : ''}" data-plan-id="${plan.id}" tabindex="0" role="button" aria-pressed="${state.selectedPlan === plan.id}">
      <div class="router-plan__header">
        <div>
          <h3 class="text-lg font-semibold">${plan.name}</h3>
          <p class="text-sm text-muted mt-4">${plan.fit}</p>
        </div>
        <span class="badge badge--info">${plan.status}</span>
      </div>
      <strong class="text-xl mt-16 d-block">${plan.monthly}</strong>
      <p class="text-sm text-muted mt-8">${plan.summary}</p>
    </article>
  `).join('');

  const renderScopes = () => data.scopes.map((scope) => `
    <article class="router-scope" data-status="${scope.status}">
      <div class="router-scope__row">
        <div>
          <h3 class="text-md font-semibold">${scope.title}</h3>
          <p class="text-sm text-muted mt-4">${scope.description}</p>
        </div>
        <div class="flex gap-8 items-center">
          <span class="badge badge--neutral">${scope.level}</span>
          <span class="${statusBadgeClass(scope.status)}">${scope.status}</span>
        </div>
      </div>
      <div class="router-inline-note">
        <i class="ri-information-line"></i> ${scope.guide}
      </div>
    </article>
  `).join('');

  const renderRoutingPresets = () => data.routingPresets.map((route) => `
    <article class="router-rule-card">
      <div class="router-rule-card__header">
        <div>
          <h3 class="text-md font-semibold">${route.name}</h3>
          <p class="text-sm text-muted mt-4">${route.trigger}</p>
        </div>
        <span class="badge badge--info">${route.status}</span>
      </div>
      <ul class="router-list text-sm mt-16">
        <li><i class="ri-arrow-right-up-line"></i><span>기본 공급자: ${route.provider}</span></li>
        <li><i class="ri-arrow-go-back-line"></i><span>예비 경로: ${route.fallback}</span></li>
      </ul>
    </article>
  `).join('');

  const renderChecklist = () => data.reviewChecklist.map((item) => `
    <li class="${item.done ? 'is-done' : 'is-pending'}" data-check-id="${item.id}">
      <i class="${item.done ? 'ri-checkbox-circle-fill' : 'ri-time-line'}"></i>
      <span>${item.text}</span>
    </li>
  `).join('');

  const renderSimulationLogs = () => data.simulationLogs.map((log) => `
    <li>
      <i class="${log.status === '성공' ? 'ri-checkbox-circle-fill' : 'ri-alert-line'}"></i>
      <div>
        <strong class="text-sm">${log.time} · ${log.title}</strong>
        <p class="text-sm text-muted mt-4">${log.detail}</p>
      </div>
    </li>
  `).join('');

  const renderLaunchTips = () => data.launchTips.map((tip) => `
    <li><i class="ri-lightbulb-flash-line"></i><span>${tip}</span></li>
  `).join('');

  return {
    statusBadgeClass,
    renderProgress,
    renderProviders,
    renderPlans,
    renderScopes,
    renderRoutingPresets,
    renderChecklist,
    renderSimulationLogs,
    renderLaunchTips
  };
})();
