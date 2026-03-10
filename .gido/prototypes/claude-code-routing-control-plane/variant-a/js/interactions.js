window.ControlPlaneInteractions = (() => {
  let notyf;
  let currentPage = 'overview';
  let table;
  const charts = {};

  function createNotifier() {
    const NotyfCtor = window.Notyf;
    if (typeof NotyfCtor === 'function') {
      return new NotyfCtor({
        duration: 2800,
        position: { x: 'right', y: 'top' }
      });
    }

    return {
      success(message) {
        window.console?.warn?.('[Notyf missing]', message);
      },
      error(message) {
        window.console?.warn?.('[Notyf missing]', message);
      },
      open(options) {
        window.console?.warn?.('[Notyf missing]', options?.message || options);
      }
    };
  }

  function initFeedback() {
    notyf = createNotifier();
  }

  function getPage(id) {
    return window.ControlPlaneData.pages.find((page) => page.id === id);
  }

  function navigateTo(pageId) {
    currentPage = pageId;
    $('.page-section').removeClass('is-active').attr('aria-hidden', 'true');
    $(`.page-section[data-page="${pageId}"]`).addClass('is-active').attr('aria-hidden', 'false');
    $('.sidebar-nav__item, .mobile-nav [data-nav]').removeClass('is-active').attr('aria-current', 'false');
    $(`[data-nav="${pageId}"]`).addClass('is-active').attr('aria-current', 'page');

    const page = getPage(pageId);
    $('#current-screen-label').text(page ? page.label : 'Routing Overview');
    $('#command-palette-input').val('');
    window.location.hash = pageId;
    refreshContext(pageId);
    updateCharts(pageId);
  }

  function refreshContext(pageId) {
    const notes = {
      overview: '같은 요청이 어떤 경로를 거치는지 전체 흐름을 즉시 파악합니다.',
      compatibility: '연결 가능성과 기능 호환성을 구분해 리스크를 줄입니다.',
      'support-boundary': '공식 지원과 현장 패턴을 분리해 운영 오판을 막습니다.',
      'provider-registry': 'provider별 인증 패턴과 지연을 함께 검토합니다.',
      'model-registry': 'alias drift와 pinning 상태를 빠르게 확인합니다.',
      'gateway-registry': 'gateway hop이 trust surface를 어떻게 넓히는지 확인합니다.',
      'routing-rules': 'task type별 primary / fallback 규칙을 설계합니다.',
      'fallback-chain': '실패 후 graceful recovery 흐름을 편집합니다.',
      'task-router': '업무 유형에 따라 다른 모델로 보내는 기준을 검토합니다.',
      'transform-lab': 'transform 전후 diff로 예기치 않은 변환을 차단합니다.',
      'protocol-check': '프로토콜 계약 위반을 출시 전에 탐지합니다.',
      'alias-translator': '모델 별칭을 실제 provider 모델명으로 안정적으로 번역합니다.',
      'debug-trace': '실제 결정 근거를 trace 단위로 확인합니다.',
      'route-timeline': '장애와 복구의 시간을 순서대로 검토합니다.',
      'health-latency': '실시간 health와 지연을 한 화면에서 봅니다.',
      'incident-classifier': '문제를 class별로 나눠 대응 속도를 높입니다.',
      'error-kb': '반복 오류를 즉시 playbook으로 연결합니다.',
      'recovery-playbook': '장애 대응 절차를 팀 단위로 표준화합니다.',
      'setup-activation': '설정 활성화 전 필수 체크를 점검합니다.',
      'presets-rollout': '권장 preset을 팀별로 일관되게 배포합니다.'
    };

    $('#trust-panel-note').text(notes[pageId] || notes.overview);
  }

  function initTooltips() {
    if (typeof window.tippy !== 'function') {
      return;
    }

    const targets = document.querySelectorAll('[data-tippy-content]');
    if (!targets.length) {
      return;
    }

    try {
      window.tippy(targets, {
        theme: 'light-border',
        delay: [120, 40],
        appendTo: document.body
      });
    } catch (error) {
      window.console?.warn?.('Tippy initialization skipped:', error);
    }
  }

  function initCharts() {
    if (typeof window.ApexCharts !== 'function') {
      return;
    }

    charts.overview = new window.ApexCharts(document.querySelector('#overview-chart'), {
      chart: { type: 'area', height: 280, toolbar: { show: false } },
      series: [
        { name: 'primary route', data: [91, 94, 92, 95, 93, 96, 97] },
        { name: 'fallback route', data: [7, 4, 6, 3, 5, 2, 2] }
      ],
      xaxis: { categories: ['월', '화', '수', '목', '금', '토', '일'] },
      stroke: { curve: 'smooth', width: 3 },
      dataLabels: { enabled: false },
      legend: { position: 'top' },
      fill: { opacity: 0.18 }
    });
    charts.overview.render();

    charts.health = new window.ApexCharts(document.querySelector('#health-chart'), {
      chart: { type: 'line', height: 300, toolbar: { show: false } },
      series: [
        { name: 'P95 latency', data: [820, 790, 780, 840, 910, 760, 740, 730] },
        { name: 'error rate', data: [1.2, 0.8, 0.9, 1.7, 3.4, 1.1, 0.7, 0.5] }
      ],
      xaxis: { categories: ['09:00', '10:00', '11:00', '12:00', '13:00', '14:00', '15:00', '16:00'] },
      stroke: { curve: 'smooth', width: [3, 2] },
      yaxis: [
        { title: { text: 'Latency (ms)' } },
        { opposite: true, title: { text: 'Error (%)' } }
      ],
      dataLabels: { enabled: false }
    });
    charts.health.render();

    charts.incident = new window.ApexCharts(document.querySelector('#incident-chart'), {
      chart: { type: 'donut', height: 280 },
      labels: ['기능 불일치', '헤더 손실', 'Auth skip 실패', 'Alias drift', '지원 범위 외'],
      series: [6, 3, 2, 5, 4],
      legend: { position: 'bottom' }
    });
    charts.incident.render();

    charts.trust = new window.ApexCharts(document.querySelector('#trust-chart'), {
      chart: { type: 'bar', height: 260, toolbar: { show: false } },
      series: [{ name: 'route count', data: window.ControlPlaneData.trustSurface.map((item) => item.value) }],
      xaxis: { categories: window.ControlPlaneData.trustSurface.map((item) => item.label) },
      dataLabels: { enabled: false }
    });
    charts.trust.render();
  }

  function updateCharts(pageId) {
    if (pageId === 'overview' && charts.overview) charts.overview.updateOptions({});
    if (pageId === 'health-latency' && charts.health) charts.health.updateOptions({});
    if (pageId === 'incident-classifier' && charts.incident) charts.incident.updateOptions({});
    if (pageId === 'support-boundary' && charts.trust) charts.trust.updateOptions({});
  }

  function initTable() {
    if (typeof window.Tabulator !== 'function') {
      return;
    }

    table = new window.Tabulator('#provider-table', {
      data: window.ControlPlaneData.providers,
      layout: 'fitColumns',
      pagination: true,
      paginationSize: 5,
      columns: [
        { title: 'Provider', field: 'name' },
        { title: '지원 상태', field: 'status' },
        { title: '인증 패턴', field: 'auth' },
        { title: '리전', field: 'region' },
        { title: 'P95', field: 'p95', formatter: (cell) => `${cell.getValue()}ms` },
        { title: '비고', field: 'note' }
      ]
    });
  }

  function runCompatibilityCheck() {
    if (!window.Swal || typeof window.Swal.fire !== 'function') {
      notyf.error('호환성 검증 모듈을 불러오지 못했습니다.');
      return;
    }

    window.Swal.fire({
      title: '호환성 검증을 실행할까요?',
      text: '연결 가능성과 기능 호환성을 분리해 다시 계산합니다.',
      icon: 'question',
      showCancelButton: true,
      confirmButtonText: '검증 실행',
      cancelButtonText: '취소'
    }).then((result) => {
      if (result.isConfirmed) {
        notyf.success('호환성 검증이 완료되었습니다. 경고 2건이 새로 분류되었습니다.');
        triggerAlert('연결 성공과 기능 호환을 별도 경고로 분리했습니다.', 'danger');
      }
    });
  }

  function triggerAlert(message, tone) {
    const html = `
      <article class="card alert-card alert-strip__item">
        <div class="card__body flex items-center justify-between gap-12">
          <div>
            <div class="text-sm text-secondary">운영 알림</div>
            <div>${message}</div>
          </div>
          <span class="status-pill" data-tone="${tone}">${tone.toUpperCase()}</span>
        </div>
      </article>
    `;
    const $node = $(html);
    $('#alert-strip').prepend($node);
    setTimeout(() => $node.fadeOut(240, () => $node.remove()), 3600);
  }

  function initClipboard() {
    const Clipboard = window.ClipboardJS;
    if (typeof Clipboard !== 'function') {
      return;
    }

    new Clipboard('[data-copy-target]', {
      text: (trigger) => $(trigger).data('copyTarget')
    }).on('success', () => {
      notyf.success('명령이 클립보드에 복사되었습니다.');
    });
  }

  function initSearchPalette() {
    if (typeof window.Fuse !== 'function') {
      return;
    }

    const fuse = new window.Fuse(window.ControlPlaneData.pages, {
      keys: ['label', 'section'],
      threshold: 0.35
    });

    function searchAndRender(value) {
      const results = value ? fuse.search(value).map((item) => item.item) : window.ControlPlaneData.pages.slice(0, 6);
      const html = results.slice(0, 6).map((item) => `
        <button class="sidebar-nav__item" data-nav="${item.id}" type="button">
          <i class="sidebar-nav__icon ${item.icon}"></i>
          <span class="sidebar-nav__label">${item.label}</span>
          <span class="sidebar-nav__meta">${item.section}</span>
        </button>
      `).join('');
      $('#command-results').html(html);
    }

    $(document).on('input', '#command-palette-input', function () {
      searchAndRender($(this).val());
    });

    searchAndRender('');
  }

  function simulateFallback() {
    notyf.open({ type: 'warning', message: '1차 provider 실패를 감지했습니다. fallback chain을 실행합니다.' });
    navigateTo('fallback-chain');
    setTimeout(() => {
      triggerAlert('Anthropic provider 장애로 OpenAI fallback이 활성화되었습니다.', 'warn');
    }, 250);
  }

  function translateAlias() {
    const alias = ($('#alias-input').val() || '').trim();
    const match = window.ControlPlaneData.models.find((item) => item.alias === alias);
    const result = match
      ? `Resolved: ${match.resolved}\nProvider: ${match.provider}\nCapability: ${match.slot}\nSupport: ${match.support}`
      : '등록된 alias를 찾지 못했습니다. registry pinning 또는 translator preset을 확인하세요.';
    $('#translator-result').text(result);
    if (match) {
      notyf.success('모델 alias 번역이 완료되었습니다.');
    } else {
      notyf.error('모델 alias 번역에 실패했습니다.');
    }
  }

  function toggleSidebar() {
    $('.app-shell').toggleClass('is-sidebar-collapsed');
  }

  function initTour() {
    $(document).on('click', '#btn-tour', startTour);
  }

  function startTour() {
    const driver = window.driver.js.driver;
    const tour = driver({
      showProgress: true,
      showButtons: ['previous', 'next', 'close'],
      steps: [
        { element: '.app-sidebar', popover: { title: '운영 내비게이션', description: '20개 화면을 좌측 탐색에서 바로 오가며 라우팅 제어면을 시연합니다.' } },
        { element: '.kpi-grid', popover: { title: '핵심 지표', description: '활성 라우트와 복구율을 함께 보여주어 운영 안정성을 빠르게 설명합니다.' } },
        { element: '[data-nav="compatibility"]', popover: { title: '호환성 요약', description: '연결 가능과 기능 호환을 분리해 고객의 기대치를 정확히 맞춥니다.' }, onNextClick: () => { navigateTo('compatibility'); setTimeout(() => tour.moveNext(), 320); } },
        { element: '#compatibility-matrix', popover: { title: '호환성 매트릭스', description: '같은 연결이라도 기능별 지원 수준이 다르다는 점을 표로 설득력 있게 보여줍니다.' } },
        { element: '[data-nav="support-boundary"]', popover: { title: '지원 범위 선언', description: '공식 지원과 현장 패턴을 분리해 운영 책임 경계를 명확히 합니다.' }, onNextClick: () => { navigateTo('support-boundary'); setTimeout(() => tour.moveNext(), 320); } },
        { element: '#support-boundary-card', popover: { title: 'Boundary 카드', description: 'Connectable과 Compatible을 같은 의미로 보지 않도록 강하게 안내합니다.' } },
        { element: '[data-nav="routing-rules"]', popover: { title: '라우팅 규칙 설계', description: '업무 유형별로 어느 모델을 우선 쓸지 정책 수준에서 합의할 수 있습니다.' }, onNextClick: () => { navigateTo('routing-rules'); setTimeout(() => tour.moveNext(), 320); } },
        { element: '#routing-rule-list', popover: { title: 'Rules Studio', description: 'task type별 primary와 fallback을 비교해 비용과 품질의 균형을 설명합니다.' } },
        { element: '[data-nav="transform-lab"]', popover: { title: 'Transform Lab', description: '요청 변환 전후 차이를 눈으로 확인해 protocol drift를 줄입니다.' }, onNextClick: () => { navigateTo('transform-lab'); setTimeout(() => tour.moveNext(), 320); } },
        { element: '#transform-diff', popover: { title: 'Diff 비교', description: 'header preservation과 alias 변환이 실제로 어떻게 적용되는지 증거를 남깁니다.' } },
        { element: '[data-nav="debug-trace"]', popover: { title: 'Debug Trace', description: '왜 그 경로가 선택되었는지 실제 결정 근거를 그대로 보여줍니다.' }, onNextClick: () => { navigateTo('debug-trace'); setTimeout(() => tour.moveNext(), 320); } },
        { element: '#trace-list', popover: { title: '결정 근거', description: '추정이 아니라 trace 기록으로 장애 원인과 우회 판단을 설명할 수 있습니다.' } },
        { element: '[data-nav="incident-classifier"]', popover: { title: '장애 분류', description: '장애를 유형별로 나눠 대응 팀과 우선순위를 즉시 정렬합니다.' }, onNextClick: () => { navigateTo('incident-classifier'); setTimeout(() => tour.moveNext(), 320); } },
        { element: '#incident-chart', popover: { title: 'Incident Dashboard', description: '연결 성공이 곧 운영 성공이 아니라는 점을 장애 통계로 설득합니다.' } },
        { element: '[data-nav="presets-rollout"]', popover: { title: '팀 Rollout', description: '검증된 설정을 팀 preset으로 배포해 재현성과 온보딩 속도를 높입니다.' }, onNextClick: () => { navigateTo('presets-rollout'); setTimeout(() => tour.moveNext(), 320); } },
        { element: '#preset-grid', popover: { title: 'Preset 배포', description: '시연을 마칩니다. 궁금한 점이 있으시면 말씀해주세요.' } }
      ]
    });
    tour.drive();
  }

  function bindEvents() {
    $(document).on('click', '[data-nav]', function () {
      navigateTo($(this).data('nav'));
    });

    $(document).on('click', '#btn-check-compatibility', runCompatibilityCheck);
    $(document).on('click', '#btn-simulate-fallback', simulateFallback);
    $(document).on('click', '#btn-translate-alias', translateAlias);
    $(document).on('click', '#btn-toggle-sidebar', toggleSidebar);
    $(document).on('click', '#btn-copy-curl', function () {
      notyf.success('검증용 curl 명령을 복사했습니다.');
    });

    $(document).on('click', '#btn-setup-save', function () {
      if (!window.Swal || typeof window.Swal.fire !== 'function') {
        notyf.success('설정을 저장했습니다. Setup preset이 staging 환경에 반영되었습니다.');
        return;
      }

      window.Swal.fire({
        title: '설정을 저장했습니다',
        text: 'Setup preset이 staging 환경에 반영되었습니다.',
        icon: 'success',
        confirmButtonText: '확인'
      });
    });

    $(document).on('keydown', function (event) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        $('#command-palette-input').trigger('focus');
        notyf.success('검색 팔레트를 열었습니다.');
      }
      if (event.key === 'Escape') {
        $('#command-palette-input').val('');
      }
    });
  }

  function init() {
    initFeedback();
    initTooltips();
    initCharts();
    initTable();
    initClipboard();
    initSearchPalette();
    initTour();
    bindEvents();

    const initialHash = window.location.hash.replace('#', '');
    navigateTo(initialHash || 'overview');
    refreshContext(initialHash || 'overview');
  }

  return {
    init,
    navigateTo,
    startTour
  };
})();
