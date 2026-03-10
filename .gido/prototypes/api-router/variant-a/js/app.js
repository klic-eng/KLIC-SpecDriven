// API Router - App
// SPA 라우팅, 화면 초기화, 데이터 바인딩

const App = {
  currentPage: 'overview',
  charts: {},
  tabulatorInstance: null,

  init() {
    this.navigate('overview');
    Interactions.init();
    this.renderAlerts();
    this.initClipboard();
    this.initDarkModeToggle();
    this.initAddKeyButton();
  },

  // === 라우터 ===
  navigate(page, filter) {
    this.currentPage = page;

    // 사이드바 활성 상태
    $('.sidebar__item').removeClass('sidebar__item--active');
    $(`.sidebar__item[data-page="${page}"]`).addClass('sidebar__item--active');

    // 섹션 전환
    $('.page-section').removeClass('active');
    $(`#page-${page}`).addClass('active');

    // 각 페이지 렌더링
    switch(page) {
      case 'overview': this.renderOverview(); break;
      case 'keys': this.renderKeys(filter); break;
      case 'routing': this.renderRouting(); break;
      case 'console': this.renderConsole(); break;
      case 'compliance': this.renderCompliance(); break;
    }
  },

  refreshCurrentPage() {
    this.navigate(this.currentPage);
    Components.toast('success', '페이지가 새로고침되었습니다.');
  },

  // === SCR-01: 오버뷰 대시보드 ===
  renderOverview() {
    const s = AppData.summary;

    // KPI 카드 CountUp
    this.animateCountUp('kpi-total-keys', s.totalKeys);
    this.animateCountUp('kpi-active-keys', s.activeKeys);
    this.animateCountUp('kpi-inactive-keys', s.inactiveKeys + s.degradedKeys);
    this.animateCountUp('kpi-providers', s.activeProviders);
    this.animateCountUp('kpi-requests', s.totalRequestsToday);
    this.animateCountUp('kpi-latency', s.avgLatency);
    this.animateCountUp('kpi-error-rate', parseFloat(s.errorRate.toFixed(1)));

    // 프로바이더 상태 카드
    const providerGrid = $('#provider-status-grid');
    providerGrid.html(AppData.providers.map(p => `
      <div class="provider-status-card" data-provider-id="${p.id}"
        title="${p.name} 세부 보기" role="button" tabindex="0">
        <div class="provider-status-card__icon" style="background:${p.color}">
          ${p.shortName}
        </div>
        <div class="provider-status-card__name">${p.name}</div>
        <div class="provider-status-card__count">${p.keyCount}</div>
        <div class="provider-status-card__sub">${Components.statusBadge(p.status)}</div>
      </div>
    `).join(''));

    // 프로바이더 카드 클릭 → SCR-02로 이동
    $('#provider-status-grid').on('click', '.provider-status-card', function() {
      const providerId = $(this).data('provider-id');
      Interactions.selectedProviderId = providerId;
      App.navigate('keys');
    });

    // 요청 트렌드 차트
    this.renderRequestTrendChart();

    // 프로바이더별 요청 분포 파이차트
    this.renderProviderPieChart();

    // 최근 활동
    const feed = $('#activity-feed');
    feed.html(AppData.recentActivity.map(item => `
      <div class="activity-item">
        <div class="activity-item__dot activity-item__dot--${item.type}"></div>
        <div class="activity-item__body">
          <div class="activity-item__text">${item.text}</div>
          <div class="activity-item__time">${item.time} · ${item.provider}</div>
        </div>
      </div>
    `).join(''));
  },

  renderRequestTrendChart() {
    const el = document.getElementById('request-trend-chart');
    if (!el || !window.ApexCharts) return;

    if (this.charts.trend) {
      this.charts.trend.destroy();
    }

    // 지난 24시간 데이터 생성
    const categories = [];
    const seriesData = [];
    const errorData = [];
    for (let i = 23; i >= 0; i--) {
      const h = new Date();
      h.setHours(h.getHours() - i);
      categories.push(`${String(h.getHours()).padStart(2,'0')}:00`);
      const base = 18000 + Math.random() * 12000;
      seriesData.push(Math.round(base));
      errorData.push(Math.round(base * (0.005 + Math.random() * 0.02)));
    }

    this.charts.trend = new ApexCharts(el, {
      chart: {
        type: 'area',
        height: 180,
        background: 'transparent',
        toolbar: { show: false },
        animations: { enabled: true, speed: 600 },
        sparkline: { enabled: false }
      },
      series: [
        { name: '총 요청', data: seriesData },
        { name: '오류', data: errorData }
      ],
      colors: ['#38BDF8', '#F87171'],
      fill: {
        type: 'gradient',
        gradient: { opacityFrom: 0.3, opacityTo: 0.0, shadeIntensity: 1, type: 'vertical' }
      },
      stroke: { curve: 'smooth', width: 2 },
      xaxis: {
        categories,
        labels: { style: { colors: '#6B7280', fontSize: '11px' }, rotate: 0 },
        tickAmount: 6,
        axisBorder: { show: false }
      },
      yaxis: {
        labels: {
          style: { colors: '#6B7280', fontSize: '11px' },
          formatter: v => Components.formatNumber(v)
        }
      },
      grid: {
        borderColor: '#374151',
        strokeDashArray: 4,
        xaxis: { lines: { show: false } }
      },
      legend: { show: true, position: 'top', labels: { colors: '#D1D5DB' } },
      tooltip: {
        theme: 'dark',
        y: { formatter: v => Components.formatNumberFull(v) + '건' }
      }
    });

    this.charts.trend.render();
  },

  renderProviderPieChart() {
    const el = document.getElementById('provider-pie-chart');
    if (!el || !window.ApexCharts) return;

    if (this.charts.pie) this.charts.pie.destroy();

    const activeProviders = AppData.providers.filter(p => p.totalRequests > 0);

    this.charts.pie = new ApexCharts(el, {
      chart: {
        type: 'donut',
        height: 200,
        background: 'transparent',
        animations: { enabled: true, speed: 600 }
      },
      series: activeProviders.map(p => p.totalRequests),
      labels: activeProviders.map(p => p.name),
      colors: activeProviders.map(p => p.color),
      legend: { position: 'bottom', labels: { colors: '#D1D5DB' }, fontSize: '12px' },
      dataLabels: { enabled: false },
      plotOptions: {
        pie: {
          donut: {
            size: '65%',
            labels: {
              show: true,
              total: {
                show: true,
                label: '총 요청',
                color: '#6B7280',
                fontSize: '12px',
                formatter: () => Components.formatNumber(AppData.summary.totalRequestsToday)
              }
            }
          }
        }
      },
      tooltip: {
        theme: 'dark',
        y: { formatter: v => Components.formatNumberFull(v) + '건' }
      }
    });

    this.charts.pie.render();
  },

  // === SCR-02: 프로바이더 & 키 관리 ===
  renderKeys(filter) {
    // 프로바이더 카드 렌더링
    const providerCards = $('#provider-cards');
    providerCards.html(AppData.providers.map(p => Components.renderProviderCard(p)).join(''));

    // 선택된 프로바이더 하이라이트
    $(`.card--interactive[data-provider-id="${Interactions.selectedProviderId}"]`).addClass('selected');

    // 키 테이블 렌더링
    this.renderKeyTable(Interactions.selectedProviderId);

    // 필터 적용 (KPI에서 이동한 경우)
    if (filter) {
      Interactions.selectedProviderId = filter === 'active' ? 'openai' : null;
    }
  },

  renderKeyTable(providerId) {
    const keys = providerId
      ? AppData.keys.filter(k => k.providerId === providerId)
      : AppData.keys;

    const provider = AppData.providers.find(p => p.id === providerId);
    if (provider) {
      $('#key-panel-title').text(`${provider.name} API 키 (${keys.length}개)`);
    }

    // Tabulator 사용
    const tableEl = document.getElementById('key-tabulator');
    if (!tableEl) return;

    if (this.tabulatorInstance) {
      this.tabulatorInstance.destroy();
      this.tabulatorInstance = null;
    }

    if (keys.length === 0) {
      $('#key-tabulator').html(`
        <div class="empty-state">
          <i class="ri-key-2-line"></i>
          <div class="empty-state__title">등록된 키가 없습니다</div>
          <div class="empty-state__desc">이 프로바이더에 키를 추가해 주세요</div>
          <button class="btn btn--primary" id="add-key-btn-empty">
            <i class="ri-add-line"></i> 키 추가
          </button>
        </div>
      `);
      return;
    }

    this.tabulatorInstance = new Tabulator('#key-tabulator', {
      data: keys,
      layout: 'fitColumns',
      height: 'calc(100vh - 220px)',
      rowHeight: 44,
      selectable: true,
      selectableRangeMode: 'click',
      responsiveLayout: false,
      movableColumns: false,
      columns: [
        {
          title: '',
          field: 'id',
          width: 40,
          hozAlign: 'center',
          headerSort: false,
          formatter: (cell) => {
            const key = cell.getData();
            return `<input type="checkbox" class="key-row-checkbox" data-key-id="${key.id}" style="cursor:pointer;">`;
          }
        },
        {
          title: '키 이름',
          field: 'name',
          widthGrow: 2,
          headerSort: true,
          formatter: (cell) => {
            const key = cell.getData();
            return `<div>
              <div style="font-weight:600;color:var(--color-text);font-size:13px;">${key.name}</div>
              <div style="font-size:11px;color:var(--color-text-muted);">${key.model}</div>
            </div>`;
          }
        },
        {
          title: '키 값',
          field: 'keyMasked',
          widthGrow: 3,
          headerSort: false,
          formatter: (cell) => Components.keyCell(cell.getData())
        },
        {
          title: '환경',
          field: 'environment',
          width: 80,
          hozAlign: 'center',
          formatter: (cell) => Components.envBadge(cell.getValue())
        },
        {
          title: '상태',
          field: 'status',
          width: 100,
          hozAlign: 'center',
          formatter: (cell) => Components.statusBadge(cell.getValue()),
          sorter: 'string'
        },
        {
          title: '활성화',
          field: 'status',
          width: 70,
          hozAlign: 'center',
          headerSort: false,
          formatter: (cell) => {
            const key = cell.getData();
            const isOn = key.status === 'active';
            return Components.formSwitch(isOn, key.id);
          }
        },
        {
          title: '요청 수',
          field: 'requestCount',
          width: 100,
          hozAlign: 'right',
          sorter: 'number',
          formatter: (cell) => {
            const val = cell.getValue();
            return `<span style="font-family:var(--font-mono);font-size:12px;">${Components.formatNumberFull(val)}</span>`;
          }
        },
        {
          title: '마지막 사용',
          field: 'lastUsed',
          width: 150,
          sorter: 'string',
          formatter: (cell) => {
            const val = cell.getValue();
            return `<span style="font-size:12px;color:var(--color-text-muted);">${val}</span>`;
          }
        },
        {
          title: '만료',
          field: 'expiresAt',
          width: 100,
          sorter: 'string',
          formatter: (cell) => {
            const val = cell.getValue();
            if (!val) return '<span style="color:var(--color-text-muted);font-size:12px;">없음</span>';
            const expiryDate = new Date(val);
            const today = new Date();
            const daysLeft = Math.ceil((expiryDate - today) / (1000*60*60*24));
            const color = daysLeft < 30 ? 'var(--color-error)' : daysLeft < 90 ? 'var(--color-warning)' : 'var(--color-text-muted)';
            return `<span style="font-size:12px;color:${color};">${val}</span>`;
          }
        },
        {
          title: '',
          width: 40,
          hozAlign: 'center',
          headerSort: false,
          formatter: (cell) => {
            return `<button class="btn" style="padding:4px 6px;height:28px;" title="더보기">
              <i class="ri-more-line"></i>
            </button>`;
          }
        }
      ],
      rowContextMenu: [
        { label: '<i class="ri-eye-line"></i> 키 값 표시', action: (e, row) => Interactions.handleKeyAction('reveal-key', row.getData().id) },
        { label: '<i class="ri-file-copy-line"></i> 키 복사', action: (e, row) => Interactions.handleKeyAction('copy-key', row.getData().id) },
        { separator: true },
        { label: '<i class="ri-delete-bin-line"></i> <span style="color:var(--color-error)">키 삭제</span>', action: (e, row) => Interactions.handleKeyAction('delete-key', row.getData().id) }
      ]
    });
  },

  // === SCR-03: 라우팅 규칙 ===
  renderRouting() {
    this.renderRuleList();
    $('.rule-subpanel').removeClass('visible');
    Interactions.selectedRuleId = null;
    Interactions.initSortable();

    // 라우팅 요약 차트
    setTimeout(() => this.renderRoutingChart(), 100);
  },

  renderRuleList() {
    const list = $('#rules-list');
    const sortedRules = [...AppData.routingRules].sort((a, b) => a.priority - b.priority);
    list.html(sortedRules.map(r => Components.renderRuleRow(r)).join(''));
  },

  renderRuleSubpanel(ruleId) {
    const rule = AppData.routingRules.find(r => r.id === ruleId);
    if (!rule) return;

    const panel = $('.rule-subpanel');
    const targetProvider = AppData.providers.find(p => p.id === rule.targetProvider);
    const fallbackProvider = rule.fallbackProvider
      ? AppData.providers.find(p => p.id === rule.fallbackProvider)
      : null;

    const conditionsHtml = rule.conditions.length > 0
      ? rule.conditions.map(c => `
          <div class="chip chip--${c.type === 'model' ? 'model' : 'tag'}">
            ${c.type === 'model' ? 'model=' : '#'}${c.value}
            <button class="chip__remove" title="조건 삭제"><i class="ri-close-line"></i></button>
          </div>`).join('')
      : '<span style="color:var(--color-text-muted);font-size:12px;">모든 요청에 매칭</span>';

    panel.html(`
      <div class="rule-subpanel__header">
        <div class="rule-subpanel__title">${rule.name}</div>
        <button class="btn" style="padding:4px 8px;" data-action="close-subpanel" title="닫기">
          <i class="ri-close-line"></i>
        </button>
      </div>

      <div class="form-group">
        <label class="form-label">규칙 이름</label>
        <input type="text" class="form-input" value="${rule.name}" id="rule-name-input">
      </div>

      <div class="form-group">
        <label class="form-label">설명</label>
        <textarea class="form-input" rows="2" style="resize:vertical;">${rule.description}</textarea>
      </div>

      <div class="form-group">
        <label class="form-label">매칭 조건</label>
        <div style="display:flex;flex-wrap:wrap;gap:4px;margin-bottom:8px;">
          ${conditionsHtml}
        </div>
        <div style="display:flex;gap:6px;">
          <input type="text" class="form-input" id="new-condition-input" placeholder="model=gpt-4o 또는 #tag" style="flex:1;">
          <button class="btn btn--primary" id="add-condition-btn" style="padding:6px 12px;">추가</button>
        </div>
      </div>

      <div class="form-group">
        <label class="form-label">라우팅 전략</label>
        <select class="form-input">
          <option value="primary-with-fallback" ${rule.strategy === 'primary-with-fallback' ? 'selected' : ''}>Primary + 폴백</option>
          <option value="round-robin" ${rule.strategy === 'round-robin' ? 'selected' : ''}>라운드로빈</option>
          <option value="primary-only" ${rule.strategy === 'primary-only' ? 'selected' : ''}>Primary 전용</option>
          <option value="least-latency" ${rule.strategy === 'least-latency' ? 'selected' : ''}>최저 레이턴시</option>
        </select>
      </div>

      <div class="form-group">
        <label class="form-label">대상 프로바이더</label>
        <div style="display:flex;align-items:center;gap:8px;padding:8px;background:var(--color-surface);border-radius:6px;border:1px solid var(--color-border);">
          <div class="provider-card__logo" style="background:${targetProvider ? targetProvider.color : '#666'};width:28px;height:28px;font-size:11px;">
            ${targetProvider ? targetProvider.shortName : '?'}
          </div>
          <div>
            <div style="font-size:13px;font-weight:600;">${targetProvider ? targetProvider.name : rule.targetProvider}</div>
            ${rule.targetKey ? `<div style="font-size:11px;color:var(--color-text-muted);">${AppData.keys.find(k => k.id === rule.targetKey)?.keyMasked || rule.targetKey}</div>` : ''}
          </div>
        </div>
      </div>

      ${fallbackProvider ? `
      <div class="form-group">
        <label class="form-label">폴백 프로바이더</label>
        <div style="display:flex;align-items:center;gap:8px;padding:8px;background:var(--color-surface);border-radius:6px;border:1px solid var(--color-border);">
          <div class="provider-card__logo" style="background:${fallbackProvider.color};width:28px;height:28px;font-size:11px;">
            ${fallbackProvider.shortName}
          </div>
          <div>
            <div style="font-size:13px;font-weight:600;">${fallbackProvider.name}</div>
            ${rule.fallbackKey ? `<div style="font-size:11px;color:var(--color-text-muted);">${AppData.keys.find(k => k.id === rule.fallbackKey)?.keyMasked || rule.fallbackKey}</div>` : ''}
          </div>
        </div>
      </div>
      ` : ''}

      <div style="display:flex;align-items:center;justify-content:space-between;padding:8px 0;border-top:1px solid var(--color-border);margin-top:8px;">
        <div>
          <div style="font-size:12px;color:var(--color-text-muted);">매칭률: <strong style="color:var(--color-text);">${rule.matchRate}</strong></div>
          <div style="font-size:12px;color:var(--color-text-muted);">처리 요청: <strong style="color:var(--color-text);">${Components.formatNumberFull(rule.requestCount)}건</strong></div>
        </div>
        <div style="display:flex;gap:6px;">
          <button class="btn btn--danger" style="padding:6px 10px;font-size:12px;" data-rule-id="${rule.id}" id="delete-rule-btn">
            <i class="ri-delete-bin-line"></i>
          </button>
          <button class="btn btn--primary" style="padding:6px 12px;font-size:12px;" id="save-rule-btn" data-rule-id="${rule.id}">
            <i class="ri-save-line"></i> 저장
          </button>
        </div>
      </div>
    `);

    panel.addClass('visible');

    // 서브패널 이벤트
    panel.find('[data-action="close-subpanel"]').on('click', () => {
      panel.removeClass('visible');
      $('.rule-row').removeClass('active-rule');
      Interactions.selectedRuleId = null;
    });

    panel.find('#save-rule-btn').on('click', () => {
      const newName = panel.find('#rule-name-input').val().trim();
      if (newName) rule.name = newName;
      panel.removeClass('visible');
      App.renderRuleList();
      Components.toast('success', '라우팅 규칙이 저장되었습니다.');
    });

    panel.find('#delete-rule-btn').on('click', () => {
      Components.showDeleteConfirm(rule.name, '규칙', () => {
        const idx = AppData.routingRules.findIndex(r => r.id === ruleId);
        if (idx !== -1) AppData.routingRules.splice(idx, 1);
        panel.removeClass('visible');
        App.renderRuleList();
        Components.toast('success', '라우팅 규칙이 삭제되었습니다.');
      });
    });
  },

  renderRoutingChart() {
    const el = document.getElementById('routing-hit-chart');
    if (!el || !window.ApexCharts) return;

    if (this.charts.routing) this.charts.routing.destroy();

    const rules = AppData.routingRules.filter(r => r.requestCount > 0);

    this.charts.routing = new ApexCharts(el, {
      chart: {
        type: 'bar',
        height: 200,
        background: 'transparent',
        toolbar: { show: false }
      },
      series: [{ name: '처리 요청', data: rules.map(r => r.requestCount) }],
      xaxis: {
        categories: rules.map(r => r.name.length > 12 ? r.name.substring(0, 12) + '..' : r.name),
        labels: { style: { colors: '#6B7280', fontSize: '11px' } }
      },
      yaxis: { labels: { style: { colors: '#6B7280', fontSize: '11px' }, formatter: v => Components.formatNumber(v) } },
      colors: ['#38BDF8'],
      grid: { borderColor: '#374151', strokeDashArray: 4 },
      plotOptions: { bar: { borderRadius: 4, columnWidth: '60%' } },
      tooltip: { theme: 'dark', y: { formatter: v => Components.formatNumberFull(v) + '건' } },
      dataLabels: { enabled: false }
    });

    this.charts.routing.render();
  },

  // === SCR-04: API 테스트 콘솔 ===
  renderConsole() {
    // Split.js 패널 분할
    if (window.Split && !document.querySelector('.gutter')) {
      Split(['#console-left', '#console-right'], {
        sizes: [50, 50],
        minSize: 250,
        gutterSize: 6,
        gutter: (index, direction) => {
          const gutter = document.createElement('div');
          gutter.className = `split-gutter gutter gutter-${direction}`;
          return gutter;
        }
      });
    }

    // 기본 요청 바디 채우기
    if (!$('#request-body').val()) {
      $('#request-body').val(JSON.stringify({
        model: 'gpt-4o',
        messages: [
          { role: 'system', content: '당신은 도움이 되는 AI 어시스턴트입니다.' },
          { role: 'user', content: '안녕하세요! 오늘 날씨는 어떤가요?' }
        ],
        max_tokens: 1024,
        temperature: 0.7
      }, null, 2));
    }
  },

  sendTestRequest() {
    const btn = $('#send-request-btn');
    const model = $('#request-model').val();
    const tag = $('#request-tag').val();
    const body = $('#request-body').val();

    btn.prop('disabled', true).html('<i class="ri-loader-4-line" style="animation:spin 1s linear infinite;"></i> 전송 중...');

    // @keyframes spin 주입
    if (!document.getElementById('spin-style')) {
      const style = document.createElement('style');
      style.id = 'spin-style';
      style.textContent = '@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }';
      document.head.appendChild(style);
    }

    // 매칭 규칙 찾기
    const matchedRule = this.findMatchingRule(model, tag);

    setTimeout(() => {
      btn.prop('disabled', false).html('<i class="ri-send-plane-fill"></i> 요청 전송');

      const latency = matchedRule
        ? (AppData.providers.find(p => p.id === matchedRule.targetProvider)?.avgLatency || 300) + Math.round(Math.random() * 100)
        : 350 + Math.round(Math.random() * 200);

      const isError = matchedRule?.status === 'degraded' && Math.random() > 0.4;

      const mockResponse = isError
        ? { error: { message: 'The model is currently overloaded. Please try again later.', type: 'server_error', code: 'model_overloaded' }, status: 503 }
        : {
            id: `chatcmpl-${Math.random().toString(36).substring(2, 15)}`,
            object: 'chat.completion',
            created: Math.floor(Date.now() / 1000),
            model: model || 'gpt-4o',
            choices: [{
              index: 0,
              message: {
                role: 'assistant',
                content: '안녕하세요! 저는 AI 어시스턴트입니다. 오늘 날씨 정보는 실시간 데이터에 접근할 수 없어 정확히 알려드리기 어렵지만, 기상청 앱이나 웹사이트를 확인해보시는 것을 추천드립니다.'
              },
              finish_reason: 'stop'
            }],
            usage: { prompt_tokens: 48, completion_tokens: 67, total_tokens: 115 },
            status: 200
          };

      const statusCode = isError ? 503 : 200;
      const statusClass = statusCode < 300 ? '2xx' : statusCode < 500 ? '4xx' : '5xx';

      // 상태 바
      $('#response-status-bar').show().html(`
        <span class="status-badge status-badge--${statusClass}">${statusCode} ${isError ? 'Service Unavailable' : 'OK'}</span>
        <span class="latency-value latency-value--${latency < 400 ? 'good' : latency < 800 ? 'warn' : 'bad'}">${latency}ms</span>
        <span style="font-size:12px;color:var(--color-text-muted);">크기: ${JSON.stringify(mockResponse).length}B</span>
      `);

      // 응답 본문
      const responseJson = JSON.stringify(mockResponse, null, 2);
      if (window.Prism) {
        $('#response-output').html(`<code class="language-json">${Prism.highlight(responseJson, Prism.languages.json, 'json')}</code>`);
      } else {
        $('#response-output').text(responseJson);
      }

      // 응답 헤더
      const headersHtml = [
        ['x-request-id', `req-${Math.random().toString(36).substring(2, 11)}`],
        ['x-api-router-rule', matchedRule ? matchedRule.id : 'default'],
        ['x-api-router-provider', matchedRule ? matchedRule.targetProvider : 'openai'],
        ['x-api-router-key', matchedRule ? (AppData.keys.find(k => k.id === matchedRule.targetKey)?.keyMasked || 'N/A') : 'N/A'],
        ['content-type', 'application/json'],
        ['x-ratelimit-remaining-requests', '8,924'],
        ['x-processing-time', `${latency}ms`]
      ].map(([k, v]) => `
        <div class="response-header-item">
          <span class="response-header-key">${k}</span>
          <span class="response-header-value">${v}</span>
        </div>
      `).join('');
      $('#tab-headers').html(headersHtml);

      // 라우팅 추적
      const traceHtml = this.buildRoutingTrace(matchedRule, model, tag);
      $('#tab-trace').html(traceHtml);

      // 탭 활성화
      $('.tab-nav__item[data-tab="response"]').trigger('click');

    }, 800 + Math.random() * 600);
  },

  findMatchingRule(model, tag) {
    const sorted = [...AppData.routingRules].sort((a, b) => a.priority - b.priority);
    for (const rule of sorted) {
      if (rule.conditions.length === 0) return rule;
      const allMatch = rule.conditions.every(c => {
        if (c.type === 'model') return !model || model.includes(c.value) || c.value.includes(model);
        if (c.type === 'tag') return !tag || tag === c.value;
        return false;
      });
      if (allMatch) return rule;
    }
    return sorted[sorted.length - 1]; // 기본 폴백
  },

  buildRoutingTrace(rule, model, tag) {
    const allRules = [...AppData.routingRules].sort((a, b) => a.priority - b.priority);
    const steps = allRules.map(r => {
      const isMatch = r.id === (rule?.id);
      const cls = isMatch ? 'routing-trace__step--match' : 'routing-trace__step--pass';
      const icon = isMatch ? 'ri-checkbox-circle-fill' : 'ri-arrow-down-line';
      return `
        <div class="routing-trace__step ${cls}">
          <i class="${icon}"></i>
          <span>규칙 #${r.priority === 99 ? '∞' : r.priority}: ${r.name} ${isMatch ? '→ <strong>매칭됨</strong>' : '(통과)'}</span>
        </div>
      `;
    });

    const targetProvider = rule ? AppData.providers.find(p => p.id === rule.targetProvider) : null;

    return `
      <div class="routing-trace">
        <div style="font-size:12px;font-weight:600;color:var(--color-text-secondary);margin-bottom:8px;">라우팅 추적</div>
        ${steps.join('')}
        ${targetProvider ? `
          <div class="routing-trace__step routing-trace__step--target" style="margin-top:8px;border-top:1px solid var(--color-border);padding-top:8px;">
            <i class="ri-send-plane-fill"></i>
            <span>최종 대상: ${targetProvider.name} (${targetProvider.avgLatency}ms avg)</span>
          </div>
        ` : ''}
      </div>
    `;
  },

  // === SCR-05: 보안 & 컴플라이언스 ===
  renderCompliance() {
    const c = AppData.compliance;

    // 점수
    const scoreEl = document.getElementById('compliance-score-value');
    if (scoreEl && window.CountUp) {
      const cu = new CountUp.CountUp(scoreEl, c.score, { duration: 1.5, suffix: '' });
      cu.start();
    }

    // IP 화이트리스트
    const ipList = $('#allowed-ip-list');
    ipList.html(c.ipWhitelist.map(ip => `
      <div class="allowed-ip-item">
        <i class="ri-global-line" style="color:var(--color-text-muted);font-size:14px;"></i>
        <span>${ip}</span>
        <button class="allowed-ip-item__remove" aria-label="IP 삭제" title="삭제">
          <i class="ri-delete-bin-line"></i>
        </button>
      </div>
    `).join(''));

    // 설정 값 반영
    $('#rate-limit-max').val(c.rateLimitMax);
    $('#rate-limit-window').val(c.rateLimitWindow);
    $('#log-retention-days').val(c.logRetentionDays);
    $('#key-rotation-days').val(c.keyRotationDays);

    const switchMap = {
      'sw-rate-limit': c.rateLimitEnabled,
      'sw-encryption': c.encryptionEnabled,
      'sw-audit-log': c.auditLogEnabled,
      'sw-dlp': c.dlpEnabled,
      'sw-mask-pii': c.settings.maskResponsePII,
      'sw-prompt-injection': c.settings.blockPromptInjection,
      'sw-content-filter': c.settings.enforceContentFilter,
      'sw-request-sig': c.settings.requireRequestSignature
    };

    Object.entries(switchMap).forEach(([id, val]) => {
      const el = $(`#${id}`);
      el.toggleClass('on', val).attr('aria-checked', val);
    });

    // 컴플라이언스 점수 차트
    setTimeout(() => this.renderComplianceChart(), 100);
  },

  renderComplianceChart() {
    const el = document.getElementById('compliance-radar-chart');
    if (!el || !window.ApexCharts) return;

    if (this.charts.radar) this.charts.radar.destroy();

    this.charts.radar = new ApexCharts(el, {
      chart: {
        type: 'radar',
        height: 220,
        background: 'transparent',
        toolbar: { show: false }
      },
      series: [{ name: '컴플라이언스 점수', data: [95, 88, 75, 92, 80, 87] }],
      labels: ['암호화', '접근 제어', 'DLP', '감사 로그', 'IP 제한', 'API 보안'],
      colors: ['#38BDF8'],
      fill: { opacity: 0.2 },
      markers: { size: 4 },
      yaxis: { show: false },
      xaxis: { labels: { style: { colors: Array(6).fill('#9CA3AF'), fontSize: '11px' } } },
      plotOptions: { radar: { polygons: { strokeColors: '#374151', fill: { colors: ['transparent'] } } } },
      tooltip: { theme: 'dark' },
      legend: { show: false }
    });

    this.charts.radar.render();
  },

  // === 경보 렌더링 ===
  renderAlerts() {
    const alertsContainer = $('#alerts-container');
    alertsContainer.html(AppData.summary.alerts.map(alert => `
      <div class="alert-strip" data-alert-id="${alert.id}" role="alert" aria-live="polite">
        <i class="ri-alert-line"></i>
        <span class="alert-strip__text">${alert.message}</span>
        ${alert.dismissible ? `<button class="alert-strip__close" aria-label="경보 해제" title="해제">
          <i class="ri-close-line"></i>
        </button>` : ''}
      </div>
    `).join(''));
  },

  // === 프로바이더 통계 갱신 ===
  updateProviderStats() {
    AppData.providers.forEach(provider => {
      const keys = AppData.keys.filter(k => k.providerId === provider.id);
      provider.keyCount = keys.length;
      provider.activeKeys = keys.filter(k => k.status === 'active').length;
      const hasActive = provider.activeKeys > 0;
      const hasDegraded = keys.some(k => k.status === 'degraded');
      provider.status = !hasActive ? 'inactive' : hasDegraded ? 'degraded' : 'active';
    });

    AppData.summary.activeKeys = AppData.keys.filter(k => k.status === 'active').length;
    AppData.summary.inactiveKeys = AppData.keys.filter(k => k.status === 'inactive').length;
    AppData.summary.degradedKeys = AppData.keys.filter(k => k.status === 'degraded').length;
  },

  // === Clipboard.js 초기화 ===
  initClipboard() {
    if (window.ClipboardJS) {
      const cb = new ClipboardJS('[data-clipboard-text]');
      cb.on('success', () => Components.toast('success', '클립보드에 복사되었습니다.'));
      cb.on('error', () => Components.toast('error', '복사에 실패했습니다.'));
    }
  },

  // === 다크모드 토글 ===
  initDarkModeToggle() {
    // 초기 아이콘 동기화
    const isDarkNow = document.documentElement.getAttribute('data-theme') === 'dark';
    $('#dark-mode-toggle i').attr('class', isDarkNow ? 'ri-sun-line' : 'ri-moon-line');

    $(document).on('click', '#dark-mode-toggle', function() {
      const html = document.documentElement;
      const isDark = html.getAttribute('data-theme') === 'dark';
      if (isDark) {
        html.removeAttribute('data-theme');
        localStorage.setItem('fde-theme', 'light');
        $(this).find('i').attr('class', 'ri-moon-line');
      } else {
        html.setAttribute('data-theme', 'dark');
        localStorage.setItem('fde-theme', 'dark');
        $(this).find('i').attr('class', 'ri-sun-line');
      }
    });
  },

  // === CountUp 헬퍼 ===
  animateCountUp(elementId, value, decimals) {
    const el = document.getElementById(elementId);
    if (!el || !window.CountUp) {
      if (el) el.textContent = value;
      return;
    }
    const cu = new CountUp.CountUp(elementId, value, {
      duration: 1.2,
      decimalPlaces: decimals || 0,
      separator: ',',
      decimal: '.'
    });
    cu.start();
  },

  // === 키 추가 버튼 ===
  initAddKeyButton() {
    $(document).on('click', '#add-key-btn, #add-key-btn-empty', function() {
      Components.showAddKeyModal(Interactions.selectedProviderId, (data) => {
        const newKey = {
          id: `key-${Date.now()}`,
          providerId: data.providerId,
          name: data.name,
          keyValue: data.keyVal,
          keyMasked: data.keyVal.substring(0, 12) + '...' + data.keyVal.slice(-4),
          status: 'active',
          environment: data.env,
          createdAt: new Date().toISOString().split('T')[0],
          expiresAt: null,
          lastUsed: '-',
          requestCount: 0,
          errorCount: 0,
          rateLimit: 10000,
          tags: [data.env],
          model: 'gpt-4o'
        };
        AppData.keys.push(newKey);
        App.updateProviderStats();
        App.renderKeyTable(Interactions.selectedProviderId);
        Components.toast('success', `${data.name} 키가 추가되었습니다.`);
      });
    });

    // 규칙 추가 버튼
    $(document).on('click', '#add-rule-btn', function() {
      const newRule = {
        id: `rule-${Date.now()}`,
        name: '새 라우팅 규칙',
        priority: AppData.routingRules.filter(r => r.priority !== 99).length + 1,
        status: 'active',
        conditions: [],
        strategy: 'primary-only',
        targetProvider: 'openai',
        targetKey: 'key-001',
        requestCount: 0,
        matchRate: '0%',
        description: '새로 추가된 라우팅 규칙입니다.'
      };
      const defaultRule = AppData.routingRules.find(r => r.priority === 99);
      if (defaultRule) defaultRule.priority = 99;

      AppData.routingRules.push(newRule);
      App.renderRuleList();
      Interactions.selectedRuleId = newRule.id;
      $('.rule-row[data-rule-id="' + newRule.id + '"]').addClass('active-rule');
      App.renderRuleSubpanel(newRule.id);
      Components.toast('success', '새 라우팅 규칙이 추가되었습니다. 조건을 설정해 주세요.');
    });
  }
};

// DOM 준비 후 앱 시작
$(document).ready(function() {
  App.init();
});
