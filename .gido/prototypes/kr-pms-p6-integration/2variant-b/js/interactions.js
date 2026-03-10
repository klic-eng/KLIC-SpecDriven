/**
 * interactions.js - KR PMS P6 Integration Variant B
 * 인터랙션: 호버, 클릭, 상태 전환, 차트, 테이블, 가이드 투어
 */

const PMS_INTERACTIONS = {

  /* ==========================================
   * 글로벌 알람바 초기화
   * ========================================== */
  initAlarmBar: function() {
    const hasOverdue = PMS_DATA.overdueApprovals.length > 0;
    const hasCritical = PMS_DATA.behindProjects.some(p => p.status === 'critical');

    const $bar = $('#global-alarm-bar');
    const $offset = $('#alarm-bar-offset');

    if (hasCritical && hasOverdue) {
      $bar.removeClass('is-warning').addClass('is-danger');
      $bar.find('.alarm-content').html(
        `<i class="ri ri-alarm-warning-line"></i>
         <strong>긴급:</strong> 미결재 기한초과 ${PMS_DATA.overdueApprovals.length}건 + 심각 부진공정 발생 중
         <button class="btn btn--sm" style="margin-left:auto;background:rgba(255,255,255,0.2);border-color:transparent;color:inherit;font-size:11.5px;"
           onclick="PMS_APP.navigate('scr-001')">관제 대시보드 확인</button>
         <button class="btn btn--sm btn--ghost" style="color:inherit;font-size:11px;" onclick="$('#global-alarm-bar').hide();$('#alarm-bar-offset').addClass('hidden')">
           <i class="ri ri-close-line"></i>
         </button>`
      );
      $offset.removeClass('hidden');
    } else if (hasOverdue) {
      $bar.removeClass('is-danger').addClass('is-warning');
      $bar.find('.alarm-content').html(
        `<i class="ri ri-time-line"></i>
         <strong>주의:</strong> 결재 기한초과 ${PMS_DATA.overdueApprovals.length}건 처리 필요
         <button class="btn btn--sm" style="margin-left:auto;background:rgba(255,255,255,0.2);border-color:transparent;color:inherit;font-size:11.5px;"
           onclick="PMS_APP.navigate('scr-005')">문서 결재 확인</button>
         <button class="btn btn--sm btn--ghost" style="color:inherit;font-size:11px;" onclick="$('#global-alarm-bar').hide();$('#alarm-bar-offset').addClass('hidden')">
           <i class="ri ri-close-line"></i>
         </button>`
      );
      $offset.removeClass('hidden');
    }
  },

  /* ==========================================
   * SCR-001: 대시보드 차트 초기화
   * ========================================== */
  initDashboardCharts: function() {
    // 공정 달성률 게이지 (ApexCharts)
    const gaugeOpts = {
      series: [42.3],
      chart: { type: 'radialBar', height: 160, sparkline: { enabled: true } },
      plotOptions: {
        radialBar: {
          startAngle: -135,
          endAngle: 135,
          track: { background: '#E2E8F0', strokeWidth: '97%', margin: 4 },
          dataLabels: {
            name: { show: true, offsetY: -4, fontSize: '11px', color: '#6B7280' },
            value: {
              offsetY: 4,
              fontSize: '22px',
              fontWeight: 700,
              color: '#111827',
              formatter: (v) => v + '%',
            },
          },
        },
      },
      fill: {
        type: 'gradient',
        gradient: {
          shade: 'dark',
          type: 'horizontal',
          gradientToColors: ['#DC2626'],
          stops: [0, 100],
        },
      },
      stroke: { lineCap: 'round' },
      labels: ['전체 공정률'],
      colors: ['#D97706'],
    };

    const $gaugeEl = document.getElementById('chart-progress-gauge');
    if ($gaugeEl && window.ApexCharts) {
      const chart = new ApexCharts($gaugeEl, gaugeOpts);
      chart.render();
    }

    // 기성 월별 트렌드 (ApexCharts)
    const trendOpts = {
      series: [
        { name: '기성지급액(억원)', data: [248, 312, 198, 427, 356, 514, 489, 623, 541, 712, 648, 520] },
        { name: '집행계획(억원)', data: [300, 300, 280, 450, 400, 500, 500, 600, 600, 700, 650, 600] },
      ],
      chart: {
        type: 'area',
        height: 160,
        toolbar: { show: false },
        sparkline: { enabled: false },
        animations: { enabled: true, easing: 'easeinout', speed: 600 },
      },
      colors: ['#1E3A5F', '#94A3B8'],
      fill: { type: 'gradient', gradient: { opacityFrom: 0.3, opacityTo: 0.05 } },
      stroke: { width: [2, 1.5], dashArray: [0, 4], curve: 'smooth' },
      xaxis: {
        categories: ['3월', '4월', '5월', '6월', '7월', '8월', '9월', '10월', '11월', '12월', '1월', '2월'],
        labels: { style: { fontSize: '10px', colors: '#9CA3AF' } },
      },
      yaxis: { labels: { style: { fontSize: '10px', colors: '#9CA3AF' }, formatter: (v) => v + '억' } },
      legend: { show: true, fontSize: '11px', position: 'top' },
      grid: { strokeDashArray: 3, borderColor: '#F3F4F6' },
      tooltip: { shared: true, intersect: false },
    };

    const $trendEl = document.getElementById('chart-gisang-trend');
    if ($trendEl && window.ApexCharts) {
      const chart = new ApexCharts($trendEl, trendOpts);
      chart.render();
    }

    // 사업별 공정률 바 차트
    const progressBarOpts = {
      series: [{ name: '실적', data: [49.1, 66.8, 30.2, 85.6, 37.9, 61.8, 19.0] }],
      chart: { type: 'bar', height: 200, toolbar: { show: false }, animations: { enabled: true } },
      colors: function({ value, seriesIndex, dataPointIndex }) {
        const gaps = [-9.1, -5.6, -4.5, -3.7, -3.3, -3.2, -3.1];
        const g = gaps[dataPointIndex];
        if (g <= -7) return '#DC2626';
        if (g <= -4) return '#EA580C';
        if (g <= -2) return '#D97706';
        return '#059669';
      },
      plotOptions: { bar: { horizontal: true, barHeight: '60%', borderRadius: 3 } },
      xaxis: {
        categories: ['수도권4호선', 'GTX-A', '신안산선', '경강선', '중부내륙', '동해선', '호남고속'],
        labels: { style: { fontSize: '10px', colors: '#9CA3AF' }, formatter: (v) => v + '%' },
        max: 100,
      },
      yaxis: { labels: { style: { fontSize: '10.5px', colors: '#374151' } } },
      dataLabels: {
        enabled: true,
        formatter: (val) => val + '%',
        style: { fontSize: '10px', colors: ['#374151'] },
      },
      grid: { strokeDashArray: 3, borderColor: '#F3F4F6' },
      tooltip: {
        y: { formatter: (val, { dataPointIndex }) => {
          const plans = [58.2, 72.4, 34.7, 89.3, 41.2, 65.0, 22.1];
          const gaps = [-9.1, -5.6, -4.5, -3.7, -3.3, -3.2, -3.1];
          return `실적 ${val}% (계획 ${plans[dataPointIndex]}%, 갭 ${gaps[dataPointIndex]}%p)`;
        }},
      },
    };

    const $progressEl = document.getElementById('chart-project-progress');
    if ($progressEl && window.ApexCharts) {
      const chart = new ApexCharts($progressEl, progressBarOpts);
      chart.render();
    }
  },

  /* ==========================================
   * SCR-001: KPI CountUp 애니메이션
   * ========================================== */
  initCountUp: function() {
    if (!window.CountUp) return;

    const targets = [
      { el: 'kpi-total', val: 42, opts: {} },
      { el: 'kpi-behind', val: 7, opts: {} },
      { el: 'kpi-overdue', val: 14, opts: {} },
    ];

    targets.forEach(({ el, val, opts }) => {
      const domEl = document.getElementById(el);
      if (domEl) {
        const cu = new CountUp.CountUp(domEl, val, { duration: 1.5, ...opts });
        cu.start();
      }
    });
  },

  /* ==========================================
   * SCR-002: 기성 테이블 (Tabulator)
   * ========================================== */
  initGisangTable: function() {
    const $el = document.getElementById('tabulator-gisang');
    if (!$el || !window.Tabulator) return;

    const columns = [
      { title: '기성번호', field: 'id', width: 130, frozen: true, formatter: (cell) => `<span style="font-size:11.5px;color:var(--color-text-muted)">${cell.getValue()}</span>` },
      { title: '사업명', field: 'projectName', minWidth: 200, tooltip: true },
      { title: '공구', field: 'section', width: 80 },
      { title: '계약업체', field: 'contractor', minWidth: 140 },
      { title: '기성월', field: 'gisangMonth', width: 90, hozAlign: 'center' },
      {
        title: '신청금액(만원)', field: 'applyAmount', width: 140, hozAlign: 'right',
        formatter: (cell) => {
          const v = cell.getValue();
          return `<span class="tabulator-row-amount">${v ? v.toLocaleString('ko-KR') : '-'}</span>`;
        },
      },
      {
        title: '상태', field: 'status', width: 110, hozAlign: 'center',
        formatter: (cell) => {
          const item = cell.getRow().getData();
          const info = PMS_DATA.getStatusBadge(item.statusCode);
          return `<span class="alert-badge-inline ${info.cls}">${info.label}</span>`;
        },
      },
      { title: '담당PM', field: 'pm', width: 80, hozAlign: 'center' },
      {
        title: '신청일', field: 'applyDate', width: 100, hozAlign: 'center',
        formatter: (cell) => `<span style="font-size:12px">${cell.getValue()}</span>`,
      },
      {
        title: '', width: 80, hozAlign: 'center',
        formatter: () => `<button class="btn btn--sm btn--ghost" style="font-size:11.5px;"><i class="ri ri-eye-line"></i> 상세</button>`,
        cellClick: (e, cell) => {
          const item = cell.getRow().getData();
          PMS_COMPONENTS.openSlideover(
            `기성 상세 — ${item.id}`,
            PMS_COMPONENTS.buildGisangDetail(item),
            `<button class="btn btn--ghost btn--sm" onclick="PMS_COMPONENTS.closeSlideover()">닫기</button>
             <button class="btn btn--primary btn--sm" onclick="PMS_INTERACTIONS.confirmGisang('${item.id}')">기성 확정</button>`
          );
        },
      },
    ];

    new Tabulator($el, {
      data: PMS_DATA.gisangList,
      columns: columns,
      layout: 'fitColumns',
      responsiveLayout: false,
      selectable: true,
      placeholder: '데이터가 없습니다',
      pagination: 'local',
      paginationSize: 10,
      paginationSizeSelector: [5, 10, 20],
      langs: {
        default: { pagination: { first: '처음', first_title: '처음', last: '마지막', last_title: '마지막', prev: '이전', prev_title: '이전', next: '다음', next_title: '다음', all: '전체', counter: { showing: '', of: '/', rows: '건', pages: '페이지' } } },
      },
    });
  },

  /* ==========================================
   * SCR-004: 설계변경 테이블 (Tabulator)
   * ========================================== */
  initDesignChangeTable: function() {
    const $el = document.getElementById('tabulator-designchange');
    if (!$el || !window.Tabulator) return;

    const columns = [
      { title: '변경번호', field: 'id', width: 120 },
      { title: '사업명', field: 'projectName', minWidth: 180, tooltip: true },
      { title: '차수', field: 'changeNo', width: 60, hozAlign: 'center' },
      { title: '변경사유', field: 'changeReason', minWidth: 200, tooltip: true },
      {
        title: '증감액(만원)', field: 'changeAmount', width: 130, hozAlign: 'right',
        formatter: (cell) => {
          const v = cell.getValue();
          const color = v > 0 ? '#DC2626' : (v < 0 ? '#059669' : 'inherit');
          const sign = v > 0 ? '+' : '';
          return `<span style="font-weight:700;color:${color}">${sign}${v.toLocaleString('ko-KR')}</span>`;
        },
      },
      { title: '증감률', field: 'changeRate', width: 80, hozAlign: 'center' },
      {
        title: '상태', field: 'status', width: 110, hozAlign: 'center',
        formatter: (cell) => {
          const item = cell.getRow().getData();
          const info = PMS_DATA.getStatusBadge(item.statusCode);
          return `<span class="alert-badge-inline ${info.cls}">${info.label}</span>`;
        },
      },
      { title: '신청일', field: 'reqDate', width: 100, hozAlign: 'center' },
    ];

    new Tabulator($el, {
      data: PMS_DATA.designChangeList,
      columns: columns,
      layout: 'fitColumns',
      selectable: true,
      placeholder: '데이터가 없습니다',
    });
  },

  /* ==========================================
   * SCR-005: 사업자료 테이블 (Tabulator)
   * ========================================== */
  initDocTable: function() {
    const $el = document.getElementById('tabulator-docs');
    if (!$el || !window.Tabulator) return;

    const columns = [
      { title: '문서번호', field: 'id', width: 150 },
      { title: '제목', field: 'title', minWidth: 220, tooltip: true },
      { title: '유형', field: 'type', width: 90, hozAlign: 'center' },
      { title: '사업명', field: 'project', minWidth: 140, tooltip: true },
      { title: '기안자', field: 'submitter', width: 75, hozAlign: 'center' },
      { title: '기안일', field: 'submitDate', width: 100, hozAlign: 'center' },
      {
        title: '결재라인', field: 'pipeline', minWidth: 220, hozAlign: 'center',
        formatter: (cell) => {
          const item = cell.getRow().getData();
          return PMS_COMPONENTS.renderApprovalPipeline(item.pipeline);
        },
      },
      {
        title: '상태', field: 'status', width: 100, hozAlign: 'center',
        formatter: (cell) => {
          const v = cell.getValue();
          const cls = v === '결재완료' ? 'alert-badge-inline--green' :
                     v === '기한초과' ? 'alert-badge-inline--red' : 'alert-badge-inline--yellow';
          return `<span class="alert-badge-inline ${cls}">${v}</span>`;
        },
      },
    ];

    new Tabulator($el, {
      data: PMS_DATA.docList,
      columns: columns,
      layout: 'fitColumns',
      selectable: true,
      placeholder: '데이터가 없습니다',
    });
  },

  /* ==========================================
   * SCR-010: 계약대장 테이블 (Tabulator)
   * ========================================== */
  initContractTable: function() {
    const $el = document.getElementById('tabulator-contract');
    if (!$el || !window.Tabulator) return;

    const columns = [
      { title: '계약번호', field: 'id', width: 150 },
      { title: '사업명', field: 'projectName', minWidth: 180, tooltip: true },
      { title: '계약유형', field: 'contractType', width: 100, hozAlign: 'center' },
      { title: '계약업체', field: 'contractor', minWidth: 140 },
      {
        title: '원계약금액(만원)', field: 'originalAmount', width: 150, hozAlign: 'right',
        formatter: (cell) => `<span style="font-weight:600">${cell.getValue().toLocaleString('ko-KR')}</span>`,
      },
      {
        title: '현계약금액(만원)', field: 'currentAmount', width: 150, hozAlign: 'right',
        formatter: (cell) => {
          const item = cell.getRow().getData();
          const diff = item.currentAmount - item.originalAmount;
          const color = diff > 0 ? '#DC2626' : (diff < 0 ? '#059669' : 'inherit');
          return `<span style="font-weight:700;color:${color}">${cell.getValue().toLocaleString('ko-KR')}</span>`;
        },
      },
      { title: '변경차수', field: 'changeCount', width: 80, hozAlign: 'center' },
      {
        title: 'KR전자조달', field: 'krSyncStatus', width: 120, hozAlign: 'center',
        formatter: (cell) => PMS_COMPONENTS.renderSyncBadge(cell.getValue()),
      },
      { title: '계약일', field: 'contractDate', width: 100, hozAlign: 'center' },
      {
        title: '', width: 80, hozAlign: 'center',
        formatter: () => `<button class="btn btn--sm btn--ghost" style="font-size:11.5px;"><i class="ri ri-file-diff-line"></i> 비교</button>`,
        cellClick: (e, cell) => {
          const item = cell.getRow().getData();
          PMS_INTERACTIONS.showContractDiff(item);
        },
      },
    ];

    new Tabulator($el, {
      data: PMS_DATA.contractList,
      columns: columns,
      layout: 'fitColumns',
      selectable: true,
      placeholder: '데이터가 없습니다',
    });
  },

  /* ==========================================
   * SCR-011: 하도급 테이블 (Tabulator)
   * ========================================== */
  initSubcontractTable: function() {
    const $el = document.getElementById('tabulator-subcontract');
    if (!$el || !window.Tabulator) return;

    const columns = [
      { title: '하도급번호', field: 'id', width: 120 },
      { title: '사업명', field: 'project', minWidth: 160, tooltip: true },
      { title: '원도급', field: 'mainContractor', minWidth: 130 },
      { title: '하도급', field: 'subContractor', minWidth: 130 },
      { title: '공종', field: 'workType', width: 90 },
      {
        title: '하도급금액(만원)', field: 'amount', width: 150, hozAlign: 'right',
        formatter: (cell) => `<span style="font-weight:600">${cell.getValue().toLocaleString('ko-KR')}</span>`,
      },
      {
        title: '기한', field: 'paymentDue', width: 110, hozAlign: 'center',
        formatter: (cell) => {
          const item = cell.getRow().getData();
          return PMS_COMPONENTS.renderDdayCounter(item.ddayValue);
        },
      },
      {
        title: '상태', field: 'status', width: 110, hozAlign: 'center',
        formatter: (cell) => {
          const v = cell.getValue();
          const cls = v === '정상' ? 'alert-badge-inline--green' : 'alert-badge-inline--red';
          return `<span class="alert-badge-inline ${cls}">${v}</span>`;
        },
      },
    ];

    new Tabulator($el, {
      data: PMS_DATA.subcontractList,
      columns: columns,
      layout: 'fitColumns',
      selectable: true,
    });
  },

  /* ==========================================
   * SCR-013: 준공도서 테이블 (Tabulator)
   * ========================================== */
  initCompletionDocTable: function() {
    const $el = document.getElementById('tabulator-completion-docs');
    if (!$el || !window.Tabulator) return;

    const columns = [
      { title: 'ID', field: 'id', width: 80 },
      { title: '도서명', field: 'title', minWidth: 180, tooltip: true },
      { title: '분류', field: 'classification', minWidth: 150, tooltip: true },
      { title: '페이지', field: 'pages', width: 70, hozAlign: 'center' },
      { title: '업로드일', field: 'uploadDate', width: 100, hozAlign: 'center' },
      {
        title: 'OCR', field: 'ocrStatus', width: 90, hozAlign: 'center',
        formatter: (cell) => {
          const v = cell.getValue();
          if (v === 'success') return `<span class="alert-badge-inline alert-badge-inline--green"><i class="ri ri-check-line"></i> 완료</span>`;
          if (v === 'failed') return `<span class="alert-badge-inline alert-badge-inline--red"><i class="ri ri-close-line"></i> 실패</span>`;
          if (v === 'loading') return `<span class="alert-badge-inline alert-badge-inline--yellow"><i class="ri ri-loader-line"></i> 처리중</span>`;
          return '-';
        },
      },
      {
        title: '정확도', field: 'ocrConfidence', width: 80, hozAlign: 'right',
        formatter: (cell) => {
          const v = cell.getValue();
          return v ? `<span style="font-weight:600">${v}%</span>` : '-';
        },
      },
      {
        title: '확인', field: 'status', width: 90, hozAlign: 'center',
        formatter: (cell) => {
          const v = cell.getValue();
          if (v === 'confirmed') return `<span class="alert-badge-inline alert-badge-inline--green">확인완료</span>`;
          if (v === 'pending') return `<button class="btn btn--sm btn--primary" style="font-size:11px;padding:2px 8px;">확인</button>`;
          return '-';
        },
        cellClick: (e, cell) => {
          if (cell.getRow().getData().status === 'pending') {
            PMS_INTERACTIONS.confirmOCR(cell.getRow().getData().id);
          }
        },
      },
    ];

    new Tabulator($el, {
      data: PMS_DATA.completionDocList,
      columns: columns,
      layout: 'fitColumns',
      selectable: true,
      rowClick: (e, row) => {
        PMS_INTERACTIONS.showOCRPreview(row.getData());
      },
    });
  },

  /* ==========================================
   * SCR-017: 계정 테이블 (Tabulator)
   * ========================================== */
  initAccountTable: function() {
    const $el = document.getElementById('tabulator-accounts');
    if (!$el || !window.Tabulator) return;

    const columns = [
      { title: '계정ID', field: 'id', width: 130 },
      { title: '이름', field: 'name', width: 80, hozAlign: 'center' },
      { title: '부서', field: 'dept', width: 120 },
      { title: '역할', field: 'role', width: 120 },
      { title: '이메일', field: 'email', minWidth: 160 },
      {
        title: '상태', field: 'status', width: 90, hozAlign: 'center',
        formatter: (cell) => {
          const v = cell.getValue();
          const cls = v === 'active' ? 'account-status-chip--active' :
                     v === 'preserved' ? 'account-status-chip--preserved' : 'account-status-chip--inactive';
          const label = v === 'active' ? '활성' : v === 'preserved' ? '준공유지' : '비활성';
          return `<span class="account-status-chip ${cls}">${label}</span>`;
        },
      },
      { title: '담당사업수', field: 'assignedProjects', width: 90, hozAlign: 'center' },
      { title: '최근접속', field: 'lastLogin', width: 140, hozAlign: 'center' },
    ];

    new Tabulator($el, {
      data: PMS_DATA.accountList,
      columns: columns,
      layout: 'fitColumns',
      selectable: true,
    });
  },

  /* ==========================================
   * SCR-008: P6 공정 차트 (ApexCharts)
   * ========================================== */
  initProgressChart: function() {
    const $el = document.getElementById('chart-p6-progress');
    if (!$el || !window.ApexCharts) return;

    const opts = {
      series: [
        { name: '계획 공정률', data: [5, 12, 20, 28, 36, 42, 48, 53, 58] },
        { name: '실제 공정률', data: [5, 11, 18, 25, 30, 35, 39, 43, 49] },
      ],
      chart: {
        type: 'line',
        height: 220,
        toolbar: { show: false },
        animations: { enabled: true },
      },
      colors: ['#94A3B8', '#1E3A5F'],
      stroke: { width: [2, 3], dashArray: [4, 0], curve: 'smooth' },
      xaxis: {
        categories: ['23.04', '23.07', '23.10', '24.01', '24.04', '24.07', '24.10', '25.01', '25.04'],
        labels: { style: { fontSize: '10px', colors: '#9CA3AF' } },
      },
      yaxis: {
        max: 100,
        labels: { style: { fontSize: '10px', colors: '#9CA3AF' }, formatter: (v) => v + '%' },
      },
      legend: { show: true, fontSize: '11px' },
      grid: { strokeDashArray: 3, borderColor: '#F3F4F6' },
      annotations: {
        points: [{
          x: '25.04', y: 49.1,
          marker: { size: 6, fillColor: '#DC2626', strokeColor: '#fff', strokeWidth: 2 },
          label: {
            borderColor: '#DC2626',
            style: { color: '#fff', background: '#DC2626', fontSize: '10px', padding: { left: 4, right: 4, top: 2, bottom: 2 } },
            text: '실적 49.1% (갭 -9.1%p)',
          },
        }],
      },
    };

    new ApexCharts($el, opts).render();
  },

  /* ==========================================
   * SCR-015: 민자 운영 차트 (ApexCharts)
   * ========================================== */
  initMinjaOpsChart: function() {
    const $el = document.getElementById('chart-minja-ops');
    if (!$el || !window.ApexCharts) return;

    const opts = {
      series: [
        { name: '이용객수(천명)', data: [1240, 1380, 1520, 1610, 1740, 1820, 1950, 2040] },
      ],
      chart: { type: 'area', height: 160, toolbar: { show: false }, sparkline: { enabled: false } },
      colors: ['#1E3A5F'],
      fill: { type: 'gradient', gradient: { opacityFrom: 0.4, opacityTo: 0.05 } },
      stroke: { width: 2, curve: 'smooth' },
      xaxis: {
        categories: ['2025.6', '2025.7', '2025.8', '2025.9', '2025.10', '2025.11', '2025.12', '2026.1'],
        labels: { style: { fontSize: '10px', colors: '#9CA3AF' } },
      },
      yaxis: { labels: { style: { fontSize: '10px', colors: '#9CA3AF' }, formatter: (v) => v + '천명' } },
      grid: { strokeDashArray: 3, borderColor: '#F3F4F6' },
    };

    new ApexCharts($el, opts).render();
  },

  /* ==========================================
   * 기성 확정 이중 확인
   * ========================================== */
  confirmGisang: async function(id) {
    const item = PMS_DATA.gisangList.find(g => g.id === id);
    if (!item) return;

    const confirmed = await PMS_COMPONENTS.confirmDialog({
      title: '기성 확정 실행',
      html: `
        <div style="text-align:left;font-size:13.5px;">
          <p style="margin-bottom:12px;color:#4B5563">이 기성 신청을 확정 처리합니다. <strong>법적 효력이 발생합니다.</strong></p>
          <div style="background:#F8FAFC;border:1px solid #E5E7EB;border-radius:6px;padding:12px;font-size:12.5px;">
            <div style="display:flex;justify-content:space-between;margin-bottom:6px;">
              <span style="color:#6B7280">기성번호</span><span style="font-weight:600">${item.id}</span>
            </div>
            <div style="display:flex;justify-content:space-between;margin-bottom:6px;">
              <span style="color:#6B7280">사업명</span><span style="font-weight:600">${item.projectName}</span>
            </div>
            <div style="display:flex;justify-content:space-between;">
              <span style="color:#6B7280">신청금액</span><span style="font-weight:700;color:#1E3A5F">${PMS_DATA.formatAmount(item.applyAmount)}</span>
            </div>
          </div>
          <p style="margin-top:12px;font-size:12px;color:#DC2626"><i class="ri ri-error-warning-line"></i> 확정 후에는 취소할 수 없습니다.</p>
        </div>
      `,
      confirmText: '기성 확정',
      type: 'warning',
    });

    if (confirmed) {
      PMS_COMPONENTS.closeSlideover();
      PMS_COMPONENTS.toast(`${item.id} 기성 확정 처리되었습니다.`, 'success');
    }
  },

  /* ==========================================
   * 계약 비교 슬라이드오버
   * ========================================== */
  showContractDiff: function(item) {
    const diffRows = [
      { field: '계약금액', original: item.originalAmount.toLocaleString('ko-KR') + '만원', current: item.currentAmount.toLocaleString('ko-KR') + '만원', changed: item.originalAmount !== item.currentAmount },
      { field: '변경차수', original: '0차', current: item.changeCount + '차', changed: item.changeCount > 0 },
      { field: 'KR 계약번호', original: item.krContractNo || '미등록', current: item.krContractNo || '미등록', changed: false },
    ];

    const tableHtml = `
      <table class="diff-table" style="width:100%">
        <thead>
          <tr>
            <th style="width:25%">항목</th>
            <th style="width:37.5%">원계약</th>
            <th style="width:37.5%">현재</th>
          </tr>
        </thead>
        <tbody>
          ${diffRows.map(r => `
            <tr class="${r.changed ? 'diff-row--changed' : ''}">
              <td style="font-weight:600">${r.field}</td>
              <td>${r.changed ? `<span class="diff-del">${r.original}</span>` : r.original}</td>
              <td>${r.changed ? `<span class="diff-add">${r.current}</span>` : r.current}</td>
            </tr>
          `).join('')}
        </tbody>
      </table>
    `;

    PMS_COMPONENTS.openSlideover(
      `계약 비교 — ${item.projectName}`,
      `<div>
        <div class="warning-banner warning-banner--info" style="margin-bottom:14px">
          <i class="ri ri-information-line"></i> 원계약 대비 현재 계약 변경 내역을 표시합니다.
        </div>
        ${tableHtml}
        <div style="margin-top:14px;">
          <div class="card-panel-title" style="font-size:13px;margin-bottom:8px;font-weight:600">KR전자조달 연계</div>
          ${PMS_COMPONENTS.renderSyncBadge(item.krSyncStatus)}
          ${item.krSyncStatus === 'mismatch' ? `
            <div class="warning-banner warning-banner--warning" style="margin-top:10px">
              <i class="ri ri-error-warning-line"></i> KR 전자조달 금액과 PMS 금액이 일치하지 않습니다. 확인 후 동기화하세요.
            </div>
          ` : ''}
        </div>
      </div>`,
      `<button class="btn btn--ghost btn--sm" onclick="PMS_COMPONENTS.closeSlideover()">닫기</button>
       <button class="btn btn--primary btn--sm" onclick="PMS_INTERACTIONS.syncContract('${item.id}')">동기화 요청</button>`
    );
  },

  /* ==========================================
   * OCR 미리보기
   * ========================================== */
  showOCRPreview: function(item) {
    const statusLabel = { success: 'OCR 완료', failed: 'OCR 실패', loading: '처리중', confirmed: '확인완료' };
    const html = `
      <div class="ocr-preview" style="min-height:400px">
        <div class="ocr-preview-header">
          <div style="font-size:13px;font-weight:600">${item.title}</div>
          <span class="alert-badge-inline ${item.status === 'confirmed' ? 'alert-badge-inline--green' : (item.ocrStatus === 'failed' ? 'alert-badge-inline--red' : 'alert-badge-inline--yellow')}">
            ${statusLabel[item.status] || item.status}
          </span>
        </div>
        <div class="ocr-preview-body">
          <div class="ocr-pdf-area">
            <div style="text-align:center">
              <i class="ri ri-file-pdf-line" style="font-size:40px;display:block;margin-bottom:8px;opacity:0.5"></i>
              ${item.ocrStatus === 'loading' ? 'OCR 처리 중...' : 'PDF 미리보기'}
              <div style="font-size:11px;margin-top:4px;opacity:0.5">${item.pages} 페이지</div>
            </div>
          </div>
          <div class="ocr-meta-area">
            <div class="ocr-meta-item">
              <div class="ocr-meta-label">분류체계</div>
              <div class="ocr-meta-value">${item.classL1} > ${item.classL2}</div>
            </div>
            <div class="ocr-meta-item">
              <div class="ocr-meta-label">OCR 정확도</div>
              <div class="ocr-meta-value" style="${item.ocrConfidence && item.ocrConfidence < 90 ? 'color:#D97706' : 'color:#059669'}">${item.ocrConfidence ? item.ocrConfidence + '%' : '-'}</div>
            </div>
            <div class="ocr-meta-item">
              <div class="ocr-meta-label">업로드일</div>
              <div class="ocr-meta-value">${item.uploadDate}</div>
            </div>
            <div class="ocr-meta-item">
              <div class="ocr-meta-label">확인자</div>
              <div class="ocr-meta-value">${item.confirmedBy || '미확인'}</div>
            </div>
          </div>
        </div>
      </div>
    `;

    PMS_COMPONENTS.openSlideover(`준공도서 OCR 미리보기`, html,
      `<button class="btn btn--ghost btn--sm" onclick="PMS_COMPONENTS.closeSlideover()">닫기</button>
       ${item.status === 'pending' ? `<button class="btn btn--primary btn--sm" onclick="PMS_INTERACTIONS.confirmOCR('${item.id}')">OCR 확인</button>` : ''}`
    );
  },

  /* ==========================================
   * OCR 확인
   * ========================================== */
  confirmOCR: async function(id) {
    const confirmed = await PMS_COMPONENTS.confirmDialog({
      title: 'OCR 데이터 확인',
      html: '<p style="font-size:13.5px">이 도서의 OCR 추출 데이터를 최종 확인 처리합니다. 확인 후에는 수정이 제한됩니다.</p>',
      confirmText: '확인 완료',
      type: 'info',
    });
    if (confirmed) {
      PMS_COMPONENTS.closeSlideover();
      PMS_COMPONENTS.toast(`도서 OCR 확인이 완료되었습니다.`, 'success');
    }
  },

  /* ==========================================
   * 계약 동기화
   * ========================================== */
  syncContract: async function(id) {
    PMS_COMPONENTS.closeSlideover();
    PMS_COMPONENTS.toast('KR 전자조달 시스템 동기화를 요청했습니다...', 'info');
    setTimeout(() => {
      PMS_COMPONENTS.toast('동기화가 완료되었습니다.', 'success');
    }, 2000);
  },

  /* ==========================================
   * Driver.js 가이드 투어
   * ========================================== */
  startTour: function() {
    if (!window.driver || !window.driver.js) {
      PMS_COMPONENTS.toast('가이드 투어를 시작합니다.', 'info');
      return;
    }

    const { driver } = window.driver.js;

    // 첫 화면 확실히 보이도록
    PMS_APP.navigate('scr-001');

    const tour = driver({
      showProgress: true,
      animate: true,
      overlayOpacity: 0.6,
      stagePadding: 6,
      allowClose: true,
      steps: [
        // === 관제 계층 ===
        {
          element: '#global-alarm-bar',
          popover: {
            title: '글로벌 경보 바',
            description: '미결재 기한초과 및 심각 부진공정 발생 시 화면 상단에 실시간으로 경보가 표시됩니다. 즉시 액션을 위한 링크도 제공됩니다.',
            side: 'bottom',
          },
        },
        {
          element: '.topbar',
          popover: {
            title: '탑바 메가메뉴 네비게이션',
            description: 'Variant B의 핵심: 사이드바 없이 탑바 메가메뉴로 모든 모듈에 접근합니다. 각 메뉴 버튼에 마우스를 올리면 세부 화면 목록이 표시됩니다.',
            side: 'bottom',
          },
        },
        {
          element: '#nav-module-progress',
          popover: {
            title: '공정관리 모듈',
            description: 'P6 연계 공정현황 및 휴일공사 승인 관리 화면으로 바로 이동할 수 있습니다.',
            side: 'bottom',
          },
        },
        {
          element: '#btn-guide-tour',
          popover: {
            title: '가이드 투어 버튼',
            description: '언제든 이 버튼을 클릭하면 가이드 투어를 다시 시작할 수 있습니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-001 .dashboard-hero',
          popover: {
            title: '관제 히어로 배너',
            description: '현재 시점의 전체 사업 공정률과 계획 대비 갭이 한눈에 표시됩니다. 전체 42개 사업 중 실적 42.3%로 계획 대비 -5.7%p 부진 상태입니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-001 .widget-grid',
          popover: {
            title: 'KPI 위젯 그리드',
            description: '4가지 핵심 지표를 카드 형태로 확인합니다. 경고/위험 카드는 상단 컬러 바로 즉시 구분됩니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-001 #chart-p6-gauge-wrap',
          popover: {
            title: '공정률 게이지',
            description: '전체 사업의 공정 달성률을 방사형 게이지로 시각화합니다.',
            side: 'top',
          },
        },
        {
          element: '#scr-001 .behind-projects-panel',
          popover: {
            title: '부진공정 목록',
            description: '계획 대비 실적 갭이 있는 사업들이 심각도 순으로 정렬됩니다. 갭 수치와 지속 기간이 alert-badge로 표시됩니다.',
            side: 'top',
          },
        },
        {
          element: '#scr-001 .pipeline-summary',
          popover: {
            title: '기성 파이프라인 요약',
            description: '기성 신청 → 확정 → 지급의 3단계 파이프라인 현황을 보여줍니다. 각 단계 클릭 시 기성관리 내역으로 이동합니다.',
            side: 'top',
          },
        },
        // === 기성관리 ===
        {
          element: '#nav-module-gisang',
          popover: {
            title: '기성관리 모듈',
            description: '기성 신청·확정·지급 내역 관리와 상세 폼을 포함합니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-002');
              tour.moveNext();
            },
          },
        },
        {
          element: '#scr-002',
          popover: {
            title: '기성관리 내역 (SCR-002)',
            description: '기성 신청·확정·지급을 탭으로 구분하여 조회합니다. Tabulator 테이블로 정렬/필터/페이지네이션이 가능합니다.',
            side: 'top',
          },
        },
        {
          element: '#scr-002 .inline-tab',
          popover: {
            title: '기성 단계별 탭',
            description: '기성 신청 / 기성 확정 / 기성 지급 3단계를 탭으로 전환합니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-002 .filter-bar',
          popover: {
            title: '다중 필터 바',
            description: '사업명, 계약업체, 상태, 기간 등 다중 조건으로 목록을 필터링합니다.',
            side: 'bottom',
          },
        },
        // === 공정관리 ===
        {
          element: '#nav-module-progress',
          popover: {
            title: '공정관리 모듈',
            description: 'P6 연계 공정현황과 휴일공사 승인 프로세스를 포함합니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-008');
              tour.moveNext();
            },
          },
        },
        {
          element: '#scr-008 .p6-sync-banner',
          popover: {
            title: 'P6 동기화 배너',
            description: '전체 공정률과 P6 마지막 동기화 시각이 표시됩니다. 동기화 버튼으로 즉시 갱신할 수 있습니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-008 #p6-gap-indicator',
          popover: {
            title: '부진공정 갭 인디케이터',
            description: '실적 42.3%에 계획 대비 -5.7%p 갭이 3주 연속으로 부진함을 즉시 파악할 수 있습니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-008 .split-container',
          popover: {
            title: '간트 + 부진공정 분할 패널',
            description: '좌측 60%는 WBS L2 기준 간트 바, 우측 40%는 부진공정 필터 패널로 분리됩니다.',
            side: 'top',
          },
        },
        // === 계약관리 ===
        {
          element: '#nav-module-contract',
          popover: {
            title: '계약관리 모듈',
            description: '계약 대장(KR전자조달 연계), 설계변경 대장, 하도급 관리를 포함합니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-010');
              tour.moveNext();
            },
          },
        },
        {
          element: '#scr-010',
          popover: {
            title: '계약 대장 (SCR-010)',
            description: 'KR 전자조달 시스템과 연계된 계약 현황입니다. 동기화 불일치 시 경고 배너가 표시됩니다.',
            side: 'top',
          },
        },
        {
          element: '#scr-010 #sync-mismatch-banner',
          popover: {
            title: '동기화 불일치 경고',
            description: 'KR 전자조달과 PMS 데이터가 다른 계약이 있을 때 경고 배너가 표시됩니다. 일괄 동기화 버튼으로 한번에 갱신할 수 있습니다.',
            side: 'bottom',
          },
        },
        // === 문서관리 ===
        {
          element: '#nav-module-doc',
          popover: {
            title: '문서관리 모듈',
            description: '사업자료관리, 문서 결재, 준공도서 OCR을 포함합니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-005');
              tour.moveNext();
            },
          },
        },
        {
          element: '#scr-005 .tabulator-rows-holder',
          popover: {
            title: '결재라인 추적',
            description: '사업자료관리 테이블 내 인라인 approval-pipeline으로 결재 진행 상황을 실시간 파악합니다.',
            side: 'top',
          },
        },
        // === 민자관리 ===
        {
          element: '#nav-module-minja',
          popover: {
            title: '민자관리 모듈',
            description: '민자사업 생애주기, 시공관리, 운영관리를 포함합니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-006');
              tour.moveNext();
            },
          },
        },
        {
          element: '#scr-006 .lifecycle-stepper',
          popover: {
            title: '민자사업 5단계 스테퍼',
            description: '사업계획→협약체결→시공관리→준공→운영관리의 5단계 진행 상황을 시각화합니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-006 .lifecycle-timeline-wrap',
          popover: {
            title: '30년 수평 타임라인',
            description: '민자 협약기간 30년을 수평 타임라인으로 표시합니다. 현재 시점 마커로 잔여 기간을 즉시 파악합니다.',
            side: 'top',
          },
        },
        // === 시스템 관리 ===
        {
          element: '#nav-module-admin',
          popover: {
            title: '시스템 관리 모듈',
            description: '준공 후 계정유지 정책, 코드체계 관리, 권한/계정 관리를 포함합니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-017');
              tour.moveNext();
            },
          },
        },
        {
          element: '#scr-017',
          popover: {
            title: '권한/계정 관리 (SCR-017)',
            description: '계정 목록, 역할 권한, 접근제어 매트릭스를 3탭으로 관리합니다.',
            side: 'top',
          },
        },
        {
          element: '#scr-017 .inline-tab',
          popover: {
            title: '접근제어 매트릭스',
            description: '"접근제어매트릭스" 탭에서 역할별 기능 접근 권한을 격자 형태로 한눈에 확인하고 수정할 수 있습니다.',
            side: 'bottom',
            onNextClick: () => {
              // 매트릭스 탭 활성화
              $('#scr-017 .inline-tab-btn[data-tab="matrix"]').trigger('click');
              tour.moveNext();
            },
          },
        },
        // === 기성 신청 상세 ===
        {
          element: '#nav-module-gisang',
          popover: {
            title: '기성 신청 작성',
            description: '기성관리 모듈에서 신규 기성 신청서를 작성합니다. 필수 첨부서류 미첨부 시 결재 상신이 차단됩니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-003');
              tour.moveNext();
            },
          },
        },
        {
          element: '#attachment-area',
          popover: {
            title: 'Attachment Guard (첨부 강제)',
            description: '퇴직자 고용현황 서류가 미첨부 상태이면 빨간 경고 박스가 표시되고 결재 상신 버튼이 차단됩니다. 법적 필수 서류를 첨부해야만 다음 단계로 진행 가능합니다.',
            side: 'bottom',
          },
        },
        // === 하도급 관리 ===
        {
          element: '#nav-module-contract',
          popover: {
            title: '하도급 관리',
            description: '원도급+15일 기한 이내 대금지급 현황을 D-Day 카운터로 표시합니다. 기한 초과 시 즉시 빨간 경고가 표시됩니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-011');
              tour.moveNext();
            },
          },
        },
        {
          element: '#subcontract-kpi',
          popover: {
            title: '하도급 KPI 카드',
            description: '전체 하도급 업체 수, 대금지급 지연 건수, 임박 기한(7일 이내) 건수를 KPI 카드로 한눈에 파악합니다.',
            side: 'bottom',
          },
        },
        // === 준공도서 OCR ===
        {
          element: '#nav-module-doc',
          popover: {
            title: '준공도서 OCR 데이터화',
            description: '준공도서를 L1→L2→L3 분류체계 트리로 구성하고 OCR로 자동 추출합니다. 60일 기한 카운터로 마감을 관리합니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-013');
              tour.moveNext();
            },
          },
        },
        {
          element: '#scr-013 .split-container',
          popover: {
            title: '분류체계 + OCR 분할 패널',
            description: '좌측 55%는 분류체계 브라우저 + 도서 목록, 우측 45%는 OCR 미리보기 패널로 분리됩니다. 도서 클릭 시 OCR 결과가 우측에 표시됩니다.',
            side: 'top',
          },
        },
        // === 다크모드 ===
        {
          element: '#btn-darkmode',
          popover: {
            title: '다크모드 전환',
            description: '시스템을 다크 테마로 전환합니다. 야간 관제 환경에서 눈의 피로를 줄여줍니다.',
            side: 'bottom',
            onNextClick: () => {
              PMS_APP.navigate('scr-001');
              tour.moveNext();
            },
          },
        },
        {
          element: '#btn-notifications',
          popover: {
            title: '알림 센터',
            description: '미결재, 부진공정, 하도급 기한 등 중요 이벤트가 실시간 알림으로 표시됩니다. 빨간 점이 미확인 알림을 나타냅니다.',
            side: 'bottom',
          },
        },
        {
          element: '#scr-001',
          popover: {
            title: '투어 완료',
            description: '철도공단 PMS 통합 플랫폼 Variant B 가이드 투어를 완료했습니다. 탑바 메가메뉴로 원하는 모듈에 바로 접근하세요. 슬라이드오버로 상세 정보를 확인하고, SweetAlert2 이중 확인으로 법적 행위를 안전하게 처리합니다.',
            side: 'top',
          },
        },
      ],
    });

    tour.drive();
  },

  /* ==========================================
   * 인라인 탭 초기화
   * ========================================== */
  initInlineTabs: function(sectionId) {
    const $section = $(`#${sectionId}`);
    $section.find('.inline-tab-btn').on('click', function() {
      const tab = $(this).data('tab');
      $section.find('.inline-tab-btn').removeClass('is-active');
      $(this).addClass('is-active');
      $section.find('.tab-content').hide();
      $section.find(`.tab-content[data-tab="${tab}"]`).show();
    });
    // 첫 번째 탭 활성화
    $section.find('.inline-tab-btn').first().trigger('click');
  },

  /* ==========================================
   * P6 공정 동기화 애니메이션
   * ========================================== */
  syncP6: function() {
    const $btn = $('#btn-p6-sync');
    const $badge = $('#p6-sync-badge');

    $btn.prop('disabled', true);
    $badge.removeClass().addClass('sync-badge sync-badge--syncing').html('<i class="ri ri-refresh-line"></i> 동기화중');

    setTimeout(() => {
      $badge.removeClass().addClass('sync-badge sync-badge--synced').html('<i class="ri ri-check-line"></i> 동기화됨');
      $btn.prop('disabled', false);
      PMS_COMPONENTS.toast('P6 공정 데이터 동기화가 완료되었습니다.', 'success');
      $('#p6-last-sync-time').text(dayjs().format('YYYY-MM-DD HH:mm'));
    }, 2500);
  },

  /* ==========================================
   * 알림 패널 토글
   * ========================================== */
  toggleNotificationPanel: function() {
    const $panel = $('#notification-panel');
    if ($panel.hasClass('is-open')) {
      $panel.removeClass('is-open');
    } else {
      $panel.find('.notification-list').html(PMS_COMPONENTS.renderNotifications());
      $panel.addClass('is-open');
    }
  },

  /* ==========================================
   * 사용자 드롭다운 토글
   * ========================================== */
  toggleUserDropdown: function() {
    const $dd = $('#user-dropdown');
    $dd.toggleClass('is-open');
  },
};
