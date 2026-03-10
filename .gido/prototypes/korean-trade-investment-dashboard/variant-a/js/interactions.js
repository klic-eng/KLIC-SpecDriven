window.dashboardInteractions = (() => {
  let mainTrendChart;
  let sectorHeatChart;
  let compareChart;
  let exposureChart;
  let fxChart;
  let issueChart;
  let apiChart;

  function navigateTo(pageId) {
    $('.page-section').removeClass('is-active').attr('aria-hidden', 'true');
    $(`.page-section[data-page="${pageId}"]`).addClass('is-active').attr('aria-hidden', 'false');
    $('.sidebar__item').removeClass('is-active').attr('aria-expanded', 'false');
    $(`.sidebar__item[data-page="${pageId}"]`).addClass('is-active').attr('aria-expanded', 'true');
    $('[data-current-page]').text($(`.sidebar__item[data-page="${pageId}"] strong`).text());
    window.scrollTo({ top: 0, behavior: 'smooth' });
  }

  function initTooltips() {
    const tippyFn = window.tippy;
    if (typeof tippyFn !== 'function') {
      console.warn('tippy is not available on window');
      return;
    }

    tippyFn('[data-tippy-content]', {
      allowHTML: true,
      theme: 'light-border',
      animation: 'shift-away-subtle'
    });
  }

  function initScreenerTable() {
    new Tabulator('#screener-table', {
      data: window.dashboardData.screenerRows,
      layout: 'fitColumns',
      height: 520,
      selectableRows: true,
      pagination: true,
      paginationSize: 7,
      initialSort: [{ column: 'growthDelta', dir: 'desc' }],
      columns: [
        { title: '시장', field: 'market', width: 92 },
        { title: '기업명', field: 'company', minWidth: 140 },
        { title: '업종', field: 'sector', minWidth: 130 },
        { title: '수출 연관도', field: 'exportExposure', hozAlign: 'right', formatter: (cell) => `${cell.getValue()}점` },
        { title: '수입 연관도', field: 'importExposure', hozAlign: 'right', formatter: (cell) => `${cell.getValue()}점` },
        { title: '성장 델타', field: 'growthDelta', hozAlign: 'right', formatter: (cell) => `${cell.getValue()}%` },
        { title: '환율 민감도', field: 'usdSensitivity', hozAlign: 'right' },
        { title: '뉴스 증감', field: 'newsMomentum', hozAlign: 'right', formatter: (cell) => `+${cell.getValue()}` },
        { title: '신뢰 상태', field: 'trust', width: 110 }
      ],
      rowClick: (_, row) => {
        updateDrawerFromRow(row.getData());
        window.dashboardComponents.showToast('success', `${row.getData().company} 근거 상세를 우측 드로어에 반영했습니다.`);
      }
    });
  }

  function updateDrawerFromRow(row) {
    $('#drawer-company-name').text(row.company);
    $('#drawer-company-sector').text(`${row.market} · ${row.sector}`);
    $('#drawer-export').text(`${row.exportExposure}점`);
    $('#drawer-growth').text(`+${row.growthDelta}%`);
    $('#drawer-usd').text(row.usdSensitivity);
    $('#drawer-source').text(row.source);
    $('#drawer-basedate').text(row.baseDate);
    $('#drawer-score-label').text(`판단 참고 ${row.score}`);
    $('#drawer-summary').text(`${row.company}은(는) ${row.sector} 내에서 무역 노출과 성장 델타를 함께 확인해야 하는 종목입니다.`);
  }

  function chartBase() {
    return {
      chart: {
        toolbar: { show: false },
        background: 'transparent',
        fontFamily: 'Pretendard Variable, Pretendard, sans-serif'
      },
      theme: { mode: document.documentElement.getAttribute('data-theme') === 'dark' ? 'dark' : 'light' },
      dataLabels: { enabled: false },
      grid: { borderColor: 'rgba(148,163,184,0.15)' },
      stroke: { curve: 'smooth', width: 3 },
      legend: { labels: { colors: ['#94a3b8'] } },
      xaxis: { labels: { style: { colors: '#94a3b8' } } },
      yaxis: { labels: { style: { colors: '#94a3b8' } } }
    };
  }

  function initCharts() {
    mainTrendChart = new ApexCharts(document.querySelector('#main-trend-chart'), {
      ...chartBase(),
      chart: { ...chartBase().chart, type: 'line', height: 320 },
      series: [
        { name: '무역 연계 상위 20종목 평균', data: [54, 56, 58, 61, 62, 65, 68] },
        { name: '성장 델타 상위 20종목 평균', data: [3.8, 4.2, 5.4, 6.1, 7.4, 8.8, 9.6] }
      ],
      colors: ['#38bdf8', '#22c55e'],
      xaxis: { categories: ['2/29', '3/1', '3/2', '3/3', '3/4', '3/5', '3/7'] }
    });
    mainTrendChart.render();

    sectorHeatChart = new ApexCharts(document.querySelector('#sector-heat-chart'), {
      ...chartBase(),
      chart: { ...chartBase().chart, type: 'bar', height: 260 },
      series: [{ name: '업종별 평균 무역 연계', data: [87, 83, 79, 74, 67, 61] }],
      colors: ['#60a5fa'],
      xaxis: { categories: ['반도체', '자동차', '조선', '방산', '소부장', '화학'] }
    });
    sectorHeatChart.render();

    compareChart = new ApexCharts(document.querySelector('#compare-chart'), {
      ...chartBase(),
      chart: { ...chartBase().chart, type: 'radar', height: 320 },
      series: window.dashboardData.compareCompanies.slice(0, 3).map((item) => ({
        name: item.company,
        data: [item.exportExposure, item.growthDelta * 5, item.usdSensitivity * 100, item.company === '삼성전자' ? 74 : item.company === 'SK하이닉스' ? 82 : 64]
      })),
      labels: ['수출 연관도', '성장 델타', '환율 민감도', '뉴스 열도'],
      colors: ['#38bdf8', '#a78bfa', '#22c55e']
    });
    compareChart.render();

    exposureChart = new ApexCharts(document.querySelector('#exposure-chart'), {
      ...chartBase(),
      chart: { ...chartBase().chart, type: 'bar', stacked: true, height: 320 },
      series: [
        { name: '미국', data: window.dashboardData.exposureBreakdown.map((item) => item.us) },
        { name: '중국', data: window.dashboardData.exposureBreakdown.map((item) => item.china) },
        { name: '유럽', data: window.dashboardData.exposureBreakdown.map((item) => item.europe) }
      ],
      colors: ['#38bdf8', '#f59e0b', '#34d399'],
      xaxis: { categories: window.dashboardData.exposureBreakdown.map((item) => item.company) }
    });
    exposureChart.render();

    fxChart = new ApexCharts(document.querySelector('#fx-chart'), {
      ...chartBase(),
      chart: { ...chartBase().chart, type: 'rangeBar', height: 280 },
      series: [{
        data: [
          { x: '자동차', y: [1300, 1380] },
          { x: '반도체', y: [1290, 1370] },
          { x: '이차전지 소재', y: [1310, 1360] },
          { x: '조선', y: [1280, 1390] }
        ]
      }],
      colors: ['#818cf8']
    });
    fxChart.render();

    issueChart = new ApexCharts(document.querySelector('#issue-chart'), {
      ...chartBase(),
      chart: { ...chartBase().chart, type: 'donut', height: 280 },
      series: [28, 22, 18, 15, 17],
      labels: ['미국 수요', '유럽 규제', '환율', '원자재', '중국 회복'],
      colors: ['#38bdf8', '#6366f1', '#f59e0b', '#ef4444', '#22c55e']
    });
    issueChart.render();

    apiChart = new ApexCharts(document.querySelector('#api-chart'), {
      ...chartBase(),
      chart: { ...chartBase().chart, type: 'line', height: 260 },
      series: [
        { name: '평균 응답시간(ms)', data: [180, 190, 620, 240, 128, 184] },
        { name: '오류 건수', data: [1, 0, 4, 2, 0, 1] }
      ],
      colors: ['#60a5fa', '#ef4444'],
      xaxis: { categories: ['08:10', '08:20', '08:30', '08:40', '08:50', '09:00'] }
    });
    apiChart.render();
  }

  function bindInteractions() {
    $(document).on('click', '.sidebar__item[data-page]', function () {
      navigateTo($(this).data('page'));
    });

    $(document).on('click', '[data-nav-target]', function () {
      navigateTo($(this).data('nav-target'));
    });

    $(document).on('click', '#btn-drawer-toggle', function () {
      $('.app-shell').toggleClass('is-drawer-collapsed');
    });

    $(document).on('click', '#btn-refresh', function () {
      window.dashboardComponents.showToast('success', '기준일과 API 상태를 최신 목업 데이터 기준으로 갱신했습니다.');
    });

    $(document).on('click', '#btn-risk-check', async function () {
      const result = await window.dashboardComponents.showConfirm({
        title: '운영 경고를 확인하시겠습니까?',
        text: '무역 데이터 지연과 뉴스 태그 재시도 상태를 함께 점검합니다.',
        icon: 'warning',
        confirmButtonText: '경고 확인'
      });
      if (result.isConfirmed) {
        navigateTo('page-api-status');
        window.dashboardComponents.showToast('warning', '운영 화면으로 이동하여 지연 원인을 확인하세요.');
      }
    });

    $(document).on('click', '#btn-save-memo', function () {
      const value = $('#memo-input').val().trim();
      if (!value) {
        window.dashboardComponents.showToast('error', '메모 내용을 입력해 주세요.');
        return;
      }
      window.dashboardComponents.showToast('success', '판단 참고 메모를 로컬 상태에 저장했습니다.');
    });

    $(document).on('keydown', function (event) {
      if (event.ctrlKey && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        $('#global-search').trigger('focus');
        window.dashboardComponents.showToast('success', '빠른 검색 입력창으로 이동했습니다.');
      }
      if (event.key === 'Escape') {
        $('.app-shell').removeClass('is-drawer-collapsed');
      }
    });
  }

  function startTour() {
    const driver = window.driver.js.driver;
    const tour = driver({
      showProgress: true,
      showButtons: ['previous', 'next', 'close'],
      steps: [
        { element: '.prototype-sidebar', popover: { title: '내비게이션 허브', description: '투자 판단 화면과 데이터 운영 화면을 분리해 3분 내 탐색 흐름을 안정적으로 안내합니다.' } },
        { element: '.topbar', popover: { title: '상단 상태바', description: '기준일, API 상태, 빠른 검색을 한 줄에서 확인해 분석 리듬을 유지합니다.' } },
        { element: '#page-screener .kpi-grid', popover: { title: '시장 스크리너 KPI', description: '100개 기업 중 지금 좁혀봐야 할 변화 구간을 핵심 수치로 먼저 보여줍니다.' } },
        { element: '#screener-table', popover: { title: '기업 스크리너', description: '시장, 업종, 무역 연관도, 성장 델타를 한 테이블에서 비교해 바로 후보군을 압축합니다.' } },
        { element: '.sidebar__item[data-page="page-map"]', popover: { title: '시장·업종 맵으로 이동', description: '시장과 업종 차원의 분포를 보면 개별 종목보다 먼저 큰 흐름을 읽을 수 있습니다.' }, onNextClick: () => { navigateTo('page-map'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#page-map .heatmap-grid', popover: { title: '맵 뷰 히트 셀', description: '무역 연계 강도와 성장 델타를 업종 단위로 확인해 어디가 과열인지 빠르게 파악합니다.' } },
        { element: '#sector-heat-chart', popover: { title: '업종 평균 비교', description: '평균값 비교로 특정 종목 강세가 업종 전반의 흐름인지 분리해 볼 수 있습니다.' } },
        { element: '.sidebar__item[data-page="page-compare"]', popover: { title: '기업 비교로 이동', description: '후보군이 좁혀지면 동일 업종 내 상대 비교로 가설의 밀도를 높입니다.' }, onNextClick: () => { navigateTo('page-compare'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#compare-chart', popover: { title: '비교 워크벤치', description: '노출도, 성장률, 환율 민감도, 뉴스 열도를 동시에 비교해 상대 강약을 보여줍니다.' } },
        { element: '#page-detail .panel-card', popover: { title: '기업 근거 상세', description: '출처, 기준일, 산식을 명시해 판단 참고 수치의 신뢰 근거를 바로 열람하게 합니다.' }, onNextClick: () => { navigateTo('page-detail'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#page-detail .evidence-list', popover: { title: '근거 데이터', description: '근거 없는 추천이 아니라 어떤 데이터가 어떤 방식으로 계산됐는지를 설명합니다.' } },
        { element: '.sidebar__item[data-page="page-exposure"]', popover: { title: '수출입 노출 분석으로 이동', description: '국가와 권역별 노출을 보면 같은 업종 안에서도 다른 민감도가 드러납니다.' }, onNextClick: () => { navigateTo('page-exposure'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#exposure-chart', popover: { title: '권역별 노출도', description: '미국, 중국, 유럽 노출을 겹쳐 보면서 수혜와 부담이 어디에서 오는지 분해합니다.' } },
        { element: '.sidebar__item[data-page="page-fx"]', popover: { title: '환율 민감도 분석으로 이동', description: '환율 구간별로 수출 수혜와 수입 원가 부담이 달라지는 지점을 보여줍니다.' }, onNextClick: () => { navigateTo('page-fx'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#fx-chart', popover: { title: '환율 영향 구간', description: '달러/원 레벨에 따라 어떤 업종이 유리한지 범위 단위로 설명합니다.' } },
        { element: '.sidebar__item[data-page="page-news"]', popover: { title: '이슈·뉴스 뷰어로 이동', description: '뉴스는 보조 증거로만 활용하며, 어떤 맥락과 연결되는지 중심으로 봅니다.' }, onNextClick: () => { navigateTo('page-news'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#page-news .news-feed', popover: { title: '뉴스 통합 뷰어', description: '기사량보다 태그와 기업 연관 맥락을 함께 보여줘 해석의 방향을 잡습니다.' } },
        { element: '.sidebar__item[data-page="page-insight"]', popover: { title: '판단 보조 센터로 이동', description: '최종 판단은 추천이 아니라 관찰 포인트와 메모 중심으로 남깁니다.' }, onNextClick: () => { navigateTo('page-insight'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#memo-input', popover: { title: '판단 메모', description: '회의나 투자 검토 전후로 관찰 포인트를 축적해 반복 판단의 일관성을 높입니다.' } },
        { element: '.sidebar__item[data-page="page-api-status"]', popover: { title: 'API 운영 화면으로 이동', description: '투자 화면의 신뢰 배지가 어디서 왔는지 운영 지표에서 근거를 확인합니다.' }, onNextClick: () => { navigateTo('page-api-status'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#page-api-status .ops-grid', popover: { title: '실데이터 연동 현황', description: '호출 상태와 지연을 수치화해 데이터 제품의 실제 운영성을 보여줍니다.' } },
        { element: '.sidebar__item[data-page="page-news-ops"]', popover: { title: '뉴스 운영 화면으로 이동', description: '수집과 정제 파이프라인을 보여주면 뉴스 화면의 신뢰성이 더 분명해집니다.' }, onNextClick: () => { navigateTo('page-news-ops'); setTimeout(() => tour.moveNext(), 260); } },
        { element: '#page-news-ops .status-matrix', popover: { title: '뉴스 수집·정제 운영', description: '실패 건과 재시도 흐름을 노출해 데이터 관리가 실제로 돌아가고 있음을 보여줍니다.' } },
        { element: '.right-drawer', popover: { title: '근거 드로어', description: '화면을 이동해도 핵심 종목의 근거를 고정해두어 비교 맥락이 끊기지 않습니다.' } },
        { element: '#btn-tour', popover: { title: '시연 마무리', description: '시연을 마칩니다. 궁금한 점이 있으시면 말씀해주세요.' } }
      ]
    });
    tour.drive();
  }

  return {
    navigateTo,
    initTooltips,
    initScreenerTable,
    initCharts,
    bindInteractions,
    startTour,
    updateDrawerFromRow
  };
})();
