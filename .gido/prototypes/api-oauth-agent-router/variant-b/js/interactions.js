window.RouterInteractions = (() => {
  const state = {
    currentPage: 'dashboard',
    currentActionId: null,
    searchKeyword: ''
  };

  let notyf;
  let fallbackChart;
  let errorChart;
  let healthChart;
  let streamInterval;
  let tabulatorTable;

  function initUtilities() {
    dayjs.locale('ko');
    notyf = new Notyf({
      duration: 2800,
      position: { x: 'right', y: 'top' }
    });
  }

  function bindTooltips() {
    tippy('[data-tippy-content]', {
      theme: 'light-border',
      arrow: true,
      delay: [120, 60]
    });
  }

  function initCounts() {
    $('[data-countup]').each(function initCount() {
      const target = Number($(this).data('countup'));
      const decimals = Number($(this).data('decimals') || 0);
      const counter = new countUp.CountUp(this, target, { duration: 1.4, decimalPlaces: decimals });
      if (!counter.error) counter.start();
    });
  }

  function buildProviderMap() {
    const { providers, providerLinks } = window.RouterMockData;
    const $canvases = $('#provider-map-canvas, #provider-map-canvas-shadow');
    if (!$canvases.length) return;

    const nodeMap = Object.fromEntries(providers.map((provider) => [provider.id, provider]));

    $canvases.each(function renderCanvas() {
      const $canvas = $(this);
      $canvas.empty();

      providerLinks.forEach((link) => {
        const from = nodeMap[link.from];
        const to = nodeMap[link.to];
        if (!from || !to) return;

        const x1 = from.x;
        const y1 = from.y;
        const x2 = to.x;
        const y2 = to.y;
        const length = Math.hypot(x2 - x1, y2 - y1);
        const angle = Math.atan2(y2 - y1, x2 - x1) * (180 / Math.PI);

        $('<div>', {
          class: 'provider-link',
          'data-level': link.level,
          css: {
            left: `${x1}%`,
            top: `${y1}%`,
            width: `${length}%`,
            transform: `rotate(${angle}deg)`
          }
        }).appendTo($canvas);
      });

      providers.forEach((provider) => {
        const $node = $(
          `<button class="provider-node" type="button" data-provider-id="${provider.id}" data-state="${provider.state}" data-tippy-content="${provider.name} · ${provider.latency} · ${provider.qps}">
            <div class="text-xs muted-text mb-1">${provider.type}</div>
            <div class="text-sm font-semibold"><span class="provider-node__dot"></span>${provider.name}</div>
            <div class="text-xs muted-text mt-1">${provider.latency} · ${provider.qps}</div>
          </button>`
        );
        $node.css({ left: `calc(${provider.x}% - 54px)`, top: `calc(${provider.y}% - 36px)` });
        $canvas.append($node);
      });
    });

    bindTooltips();

    const tourButton = document.querySelector('#btn-tour');
    if (tourButton) {
      tourButton.setAttribute('data-tippy-content', 'Driver.js 가이드 투어를 시작합니다');
    }

    const recoveryButton = document.querySelector('#btn-open-recovery');
    if (recoveryButton) {
      recoveryButton.setAttribute('data-tippy-content', '치명 경보에 연결된 복구 액션 패널을 엽니다');
    }

    bindTooltips();
  }

  function initCharts() {
    const fallbackTarget = document.querySelector('#fallback-chart');
    const errorTarget = document.querySelector('#error-chart');
    const healthTarget = document.querySelector('#health-chart');
    const data = window.RouterMockData;

    if (fallbackTarget) {
      fallbackChart = new ApexCharts(fallbackTarget, {
        chart: { type: 'line', height: 240, toolbar: { show: false }, background: 'transparent' },
        series: [
          { name: 'Fallback 전환', data: [24, 31, 29, 42, 48, 51, 44] },
          { name: '복구 성공', data: [18, 22, 21, 26, 32, 35, 30] }
        ],
        stroke: { curve: 'smooth', width: 3 },
        colors: ['#38bdf8', '#22c55e'],
        xaxis: { categories: ['10분전', '8분전', '6분전', '4분전', '2분전', '1분전', '지금'] },
        grid: { borderColor: 'rgba(148,163,184,0.12)' },
        legend: { labels: { colors: '#cbd5e1' } },
        theme: { mode: 'dark' }
      });
      fallbackChart.render();
    }

    if (errorTarget) {
      errorChart = echarts.init(errorTarget);
      errorChart.setOption({
        backgroundColor: 'transparent',
        tooltip: { trigger: 'item' },
        series: [{
          type: 'pie',
          radius: ['45%', '72%'],
          label: { color: '#e2e8f0' },
          data: data.errorBreakdown.map((item) => ({ value: item.count, name: item.type }))
        }]
      });
    }

    if (healthTarget) {
      healthChart = new ApexCharts(healthTarget, {
        chart: { type: 'bar', height: 240, toolbar: { show: false }, background: 'transparent' },
        series: [{ name: '성공률', data: data.agentHealth.map((item) => item.successRate) }],
        colors: ['#0ea5e9'],
        xaxis: { categories: data.agentHealth.map((item) => item.name), labels: { style: { colors: '#94a3b8', fontSize: '11px' } } },
        yaxis: { max: 100, labels: { style: { colors: '#94a3b8' } } },
        plotOptions: { bar: { borderRadius: 6, columnWidth: '42%' } },
        grid: { borderColor: 'rgba(148,163,184,0.12)' },
        dataLabels: { enabled: false },
        theme: { mode: 'dark' }
      });
      healthChart.render();
    }
  }

  function initAuditTable() {
    const target = document.querySelector('#audit-table');
    if (!target) return;

    tabulatorTable = new Tabulator(target, {
      data: window.RouterMockData.auditLogs,
      layout: 'fitColumns',
      pagination: true,
      paginationSize: 5,
      movableColumns: false,
      columns: [
        { title: '시간', field: 'time', width: 150 },
        { title: '담당자', field: 'actor', width: 90 },
        { title: '액션', field: 'action', widthGrow: 2 },
        { title: '대상', field: 'target', widthGrow: 2 },
        { title: '상태', field: 'status', hozAlign: 'center' }
      ]
    });
  }

  function openRecoveryModal(contextLabel) {
    const actions = window.RouterMockData.actionPanel;
    const html = actions.map((item) => `
      <div class="action-card" style="text-align:left; margin-bottom:12px;">
        <div class="flex items-center justify-between gap-2 mb-2">
          <strong>${item.title}</strong>
          <span class="status-pill" data-state="${item.level}">${item.level}</span>
        </div>
        <div class="text-xs muted-text" style="margin-bottom:6px;">${item.owner}</div>
        <div class="text-sm">${item.description}</div>
      </div>
    `).join('');

    Swal.fire({
      title: contextLabel ? `${contextLabel} 복구 액션` : '복구 액션 패널',
      html,
      width: 720,
      background: '#0f172a',
      color: '#e2e8f0',
      confirmButtonText: '확인',
      customClass: { popup: 'swal-dark' }
    });
  }

  function confirmRiskAction(actionId) {
    const action = window.RouterMockData.actionPanel.find((item) => item.id === actionId);
    if (!action) return;

    Swal.fire({
      title: action.title,
      text: '이 액션은 라우팅 우선순위 또는 인증 상태를 변경합니다. 계속 진행하시겠습니까?',
      icon: 'warning',
      showCancelButton: true,
      confirmButtonText: '네, 실행합니다',
      cancelButtonText: '취소',
      reverseButtons: true,
      background: '#0f172a',
      color: '#e2e8f0'
    }).then((result) => {
      if (result.isConfirmed) {
        notyf.success(`${action.title} 실행이 승인되었습니다.`);
        if (typeof confetti === 'function') {
          confetti({ particleCount: 80, spread: 72, origin: { y: 0.18 } });
        }
      }
    });
  }

  function focusFailureTrace(requestId) {
    const request = window.RouterMockData.requestStream.find((item) => item.id === requestId);
    if (!request) return;

    navigateTo('request-stream');
    $('#trace-request-id').text(request.id);
    $('#trace-request-route').text(request.route);
    $('#trace-request-detail').text(request.detail);
    notyf.open({ type: 'success', message: `${request.id} 단계별 추적을 표시했습니다.` });
  }

  function initRealtimeFeed() {
    const $stamp = $('#live-updated-at');
    const $stream = $('#stream-feed');
    const $streamRail = $('#stream-feed-rail');
    if (!$stamp.length || !$stream.length) return;

    const rotateItems = () => {
      const list = window.RouterMockData.requestStream;
      const first = list.shift();
      list.push(first);
      const streamHtml = window.RouterComponents.renderRequestStream();
      $stream.html(streamHtml);
      $streamRail.html(streamHtml);
      bindTooltips();
      $stamp.text(dayjs().format('HH:mm:ss'));
    };

    streamInterval = window.setInterval(rotateItems, 6000);
  }

  function stopRealtimeFeed() {
    if (streamInterval) {
      window.clearInterval(streamInterval);
      streamInterval = null;
    }
  }

  function applySearch(keyword) {
    state.searchKeyword = keyword.trim();
    const normalized = state.searchKeyword.toLowerCase();

    $('[data-searchable]').each(function filterBlock() {
      const text = $(this).text().toLowerCase();
      $(this).toggle(!normalized || text.includes(normalized));
    });
  }

  function navigateTo(pageId) {
    state.currentPage = pageId;
    $('.page-view').removeClass('is-active').attr('aria-hidden', 'true');
    $(`.page-view[data-page="${pageId}"]`).addClass('is-active').attr('aria-hidden', 'false');
    $('.sidebar-nav__item').removeClass('is-active').attr('aria-current', 'false');
    $(`.sidebar-nav__item[data-page="${pageId}"]`).addClass('is-active').attr('aria-current', 'page');
    $('#current-screen-label').text($(`.sidebar-nav__item[data-page="${pageId}"] .nav-label`).text());
  }

  function startTour() {
    const driver = window.driver.js.driver;
    const tour = driver({
      showProgress: true,
      showButtons: ['previous', 'next', 'close'],
      allowClose: true,
      steps: [
        { element: '.sidebar-nav', popover: { title: '화면 탐색', description: '장애 점검부터 복구 승인까지 한 흐름으로 이동하며 확인할 수 있습니다.' } },
        { element: '.alert-strip', popover: { title: '치명 경보', description: '지금 즉시 대응이 필요한 인증 및 경보 누락 리스크를 가장 먼저 보여줍니다.' } },
        { element: '.metric-grid', popover: { title: '실시간 상태 카드', description: '요청량, OAuth 성공률, fallback 비중, 만료 예정 토큰을 한눈에 비교합니다.' } },
        { element: '.sidebar-nav__item[data-page="provider-map"]', popover: { title: '공급자 상태 맵으로 이동', description: '어느 공급자 구간에서 장애가 시작되는지 단계별로 확인합니다.' }, onNextClick: () => { navigateTo('provider-map'); setTimeout(() => tour.moveNext(), 250); } },
        { element: '#provider-map-canvas', popover: { title: '공급자 상태 맵', description: 'API와 OAuth 공급자의 연결 건강도를 관제형 맵으로 빠르게 파악합니다.' } },
        { element: '.agent-grid', popover: { title: '에이전트 영향 범위', description: '장애가 어떤 코딩 에이전트의 성공률과 대기열에 영향을 주는지 바로 확인합니다.' } },
        { element: '.sidebar-nav__item[data-page="oauth-board"]', popover: { title: 'OAuth 상태판으로 이동', description: '토큰 만료, 스코프 부족, 재인증 필요 상태를 공급자별로 검토합니다.' }, onNextClick: () => { navigateTo('oauth-board'); setTimeout(() => tour.moveNext(), 250); } },
        { element: '.oauth-grid', popover: { title: 'OAuth 연결 상태판', description: '누가 어떤 스코프를 보유했고 언제 재인증이 필요한지 운영 판단에 필요한 정보만 모아둡니다.' } },
        { element: '.queue-list', popover: { title: '리스크 우선순위 큐', description: '가장 큰 운영 손실을 만드는 항목부터 대응 순서를 제안합니다.' } },
        { element: '.sidebar-nav__item[data-page="request-stream"]', popover: { title: '실시간 요청 추적으로 이동', description: '개별 실패 요청의 단계별 실패 지점을 추적해 원인 파악 시간을 줄입니다.' }, onNextClick: () => { navigateTo('request-stream'); setTimeout(() => tour.moveNext(), 250); } },
        { element: '#stream-feed', popover: { title: '실시간 요청 스트림', description: '정상, 실패, fallback 흐름을 시간순으로 감시하여 이상 징후를 빠르게 감지합니다.' } },
        { element: '#failure-trace-card', popover: { title: '단계별 실패 추적', description: '인증, 라우팅, 재발급, fallback 각 단계에서 어디서 막혔는지 바로 확인합니다.' } },
        { element: '.sidebar-nav__item[data-page="recovery-actions"]', popover: { title: '복구 액션으로 이동', description: '탐지한 리스크를 즉시 복구 작업으로 이어서 처리합니다.' }, onNextClick: () => { navigateTo('recovery-actions'); setTimeout(() => tour.moveNext(), 250); } },
        { element: '.action-list', popover: { title: '복구 액션 패널', description: '위험 액션은 이중 확인을 거쳐 승인되며 예상 복구 효과도 함께 보여줍니다.' } },
        { element: '#btn-tour', popover: { title: '시연 종료', description: '시연을 마칩니다. 궁금한 점이 있으시면 말씀해주세요.' } }
      ]
    });
    tour.drive();
  }

  function bindEvents() {
    $(document).on('click', '.sidebar-nav__item', function onNavClick() {
      navigateTo($(this).data('page'));
    });

    $(document).on('click', '#btn-tour', startTour);
    $(document).on('click', '#btn-open-recovery, .btn-open-recovery', function onRecoveryOpen() {
      openRecoveryModal($(this).data('action-context'));
    });

    $(document).on('click', '.btn-run-action', function onActionRun() {
      confirmRiskAction($(this).data('action-id'));
    });

    $(document).on('click', '.btn-trace-request', function onTraceRequest() {
      focusFailureTrace($(this).data('request-id'));
    });

    $(document).on('click', '.btn-token-detail', function onTokenDetail() {
      const tokenId = $(this).data('token-id');
      const item = window.RouterMockData.oauthTiles.find((tile) => tile.id === tokenId);
      if (!item) return;
      Swal.fire({
        title: `${item.provider} 상태 상세`,
        html: `<div style="text-align:left"><p>${item.note}</p><p style="margin-top:8px" class="muted-text">만료 예정 ${item.expiresAt} · 담당 ${item.owner}</p></div>`,
        confirmButtonText: '확인',
        background: '#0f172a',
        color: '#e2e8f0'
      });
    });

    $(document).on('click', '.provider-node', function onProviderClick() {
      const providerId = $(this).data('provider-id');
      const provider = window.RouterMockData.providers.find((item) => item.id === providerId);
      if (!provider) return;
      notyf.open({ type: 'success', message: `${provider.name} 지연 ${provider.latency}, 처리량 ${provider.qps}` });
    });

    $(document).on('input', '#global-search', function onSearchInput() {
      applySearch($(this).val());
    });

    $(document).on('click', '#btn-copy-summary', function onCopySummary() {
      const summary = `요청량 ${window.RouterMockData.summary.totalRequestsPerMin}rpm, OAuth 성공률 ${window.RouterMockData.summary.authSuccessRate}%, 만료 예정 토큰 ${window.RouterMockData.summary.expiringTokens}건`;
      navigator.clipboard.writeText(summary).then(() => {
        notyf.success('운영 요약을 복사했습니다.');
      });
    });

    $(document).on('keydown', function onKeydown(event) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        $('#global-search').trigger('focus');
      }
      if (event.key === 'Escape') {
        $('.dropdown-menu').attr('hidden', true);
      }
    });

    $(document).on('click', '#profile-menu-button', function onProfileMenuToggle() {
      const $menu = $('#profile-menu');
      const expanded = $(this).attr('aria-expanded') === 'true';
      $(this).attr('aria-expanded', String(!expanded));
      $menu.attr('hidden', expanded);
    });
  }

  function init() {
    initUtilities();
    bindEvents();
    buildProviderMap();
    bindTooltips();
    initCounts();
    initCharts();
    initAuditTable();
    initRealtimeFeed();
  }

  return {
    init,
    navigateTo,
    startTour,
    stopRealtimeFeed
  };
})();

window.navigateTo = window.RouterInteractions.navigateTo;
window.startTour = window.RouterInteractions.startTour;
