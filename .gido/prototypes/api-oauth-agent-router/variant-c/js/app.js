window.RouterPrototypeApp = (() => {
  const data = window.RouterPrototypeData;
  const components = window.RouterPrototypeComponents;
  const interactions = window.RouterPrototypeInteractions;

  let state = {
    ...data.defaultState
  };

  const providerName = () => data.providers.find((item) => item.id === state.selectedProvider)?.name || '-';
  const planName = () => data.plans.find((item) => item.id === state.selectedPlan)?.name || '-';

  const renderShared = () => {
    $('#progress-rail').html(components.renderProgress(state));
    $('#provider-grid').html(components.renderProviders(state));
    $('#plan-grid').html(components.renderPlans(state));
    $('#scope-grid').html(components.renderScopes());
    $('#routing-presets').html(components.renderRoutingPresets());
    $('#review-checklist').html(components.renderChecklist());
    $('#simulation-log-list').html(components.renderSimulationLogs());
    $('#launch-tip-list').html(components.renderLaunchTips());

    $('.router-page').removeClass('is-active').attr('aria-hidden', 'true');
    $(`.router-page[data-page="${state.currentPage}"]`).addClass('is-active').attr('aria-hidden', 'false');

    $('#selected-provider-name').text(providerName());
    $('#selected-plan-name').text(planName());
    $('#route-summary').text(`${state.routeName} · ${state.routeTrigger} · ${state.routeFallback}`);
    $('#review-provider').text(providerName());
    $('#review-plan').text(planName());
    $('#review-publish-status').text(state.publishReady ? '게시 준비 완료' : '검토 진행 중');
    $('#launch-status').text(state.publishReady ? '운영 시작 가능' : '검토를 마치면 운영 시작이 가능합니다');
    $('#api-key-label').val(state.apiKeyLabel);
    $('#api-key-value').val(state.apiKeyMasked);
    $('#route-name').val(state.routeName);
    $('#route-trigger').val(state.routeTrigger);
    $('#route-condition').val(state.routeCondition);
    $('#route-fallback').val(state.routeFallback);
    $('#publish-banner-badge').attr('class', components.statusBadgeClass(state.publishReady ? '게시 준비 완료' : '권한 확인 필요')).text(state.publishReady ? '게시 준비 완료' : '권한 확인 필요');
  };

  const navigateTo = (pageId) => {
    state = {
      ...state,
      currentPage: pageId
    };
    renderShared();
    window.scrollTo({ top: 0, behavior: 'smooth' });
  };

  const updateState = (partial) => {
    state = {
      ...state,
      ...partial
    };
    renderShared();
  };

  const initDatePicker = () => {
    if (window.flatpickr) {
      flatpickr('#planned-go-live', {
        locale: 'ko',
        defaultDate: dayjs().add(3, 'day').format('YYYY-MM-DD')
      });
    }
  };

  const initMasks = () => {
    if (window.IMask) {
      IMask(document.getElementById('ops-phone'), {
        mask: '000-0000-0000'
      });
    }
  };

  const init = () => {
    dayjs.locale('ko');
    renderShared();
    interactions.bindEvents();
    interactions.initTooltips();
    initDatePicker();
    initMasks();
  };

  $(init);

  return {
    navigateTo,
    updateState,
    getState: () => ({ ...state })
  };
})();
