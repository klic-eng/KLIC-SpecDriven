/**
 * app.js - KR PMS P6 Integration Variant B
 * SPA 라우팅, 화면 전환, 초기화
 */

const PMS_APP = {

  currentPage: 'scr-001',
  _tablesInit: {},

  /* ==========================================
   * 앱 초기화
   * ========================================== */
  init: function() {
    this.renderBehindProjects();
    this.renderOverdueApprovals();
    this.renderNotificationCount();

    PMS_INTERACTIONS.initAlarmBar();
    PMS_INTERACTIONS.initDashboardCharts();
    PMS_INTERACTIONS.initCountUp();

    this.initNavigation();
    this.initSlideOver();
    this.initGlobalEvents();
    this.initDayjs();

    // 초기 화면 활성화
    this.navigate('scr-001');

    // Tippy 초기화
    setTimeout(() => PMS_COMPONENTS.initTooltips(), 300);

    console.log('%c[KR PMS] Variant B 관제센터 초기화 완료', 'color:#1E3A5F;font-weight:700');
  },

  /* ==========================================
   * Day.js 초기화
   * ========================================== */
  initDayjs: function() {
    if (window.dayjs && window.dayjs_plugin_ko) {
      dayjs.locale('ko');
    }
    // 현재 날짜 표시
    const today = dayjs ? dayjs().format('YYYY년 MM월 DD일 (ddd)') : new Date().toLocaleDateString('ko-KR');
    $('.current-date-display').text(today);
  },

  /* ==========================================
   * 네비게이션 초기화
   * ========================================== */
  initNavigation: function() {
    // 메가메뉴 아이템 클릭
    $(document).on('click', '.mega-menu-item', function() {
      const page = $(this).data('page');
      if (page) {
        PMS_APP.navigate(page);
        // 해당 모듈 버튼 active 처리
        const $moduleBtn = $(this).closest('.nav-module').find('.nav-module-btn');
        $('.nav-module-btn').removeClass('is-active');
        $moduleBtn.addClass('is-active');
      }
    });

    // 브레드크럼 홈 클릭
    $(document).on('click', '.breadcrumb-home', function(e) {
      e.preventDefault();
      PMS_APP.navigate('scr-001');
    });

    // 파이프라인 스테이지 클릭 → 기성 화면
    $(document).on('click', '.pipeline-stage', function() {
      PMS_APP.navigate('scr-002');
    });

    // 부진공정 항목 클릭 → 공정관리 화면
    $(document).on('click', '.behind-project-row', function() {
      PMS_APP.navigate('scr-008');
    });

    // 미결재 항목 클릭 → 문서결재 화면
    $(document).on('click', '.overdue-approval-row', function() {
      PMS_APP.navigate('scr-012');
    });
  },

  /* ==========================================
   * SPA 화면 전환
   * ========================================== */
  navigate: function(pageId) {
    // 현재 화면 비활성화
    $('.page-section').removeClass('is-active');

    // 새 화면 활성화
    const $page = $(`#${pageId}`);
    if ($page.length) {
      $page.addClass('is-active');
      this.currentPage = pageId;
      this.updateBreadcrumb(pageId);
      this.updateNavActive(pageId);

      // 화면 진입 시 테이블/차트 초기화 (한 번만)
      if (!this._tablesInit[pageId]) {
        this._tablesInit[pageId] = true;
        this.onPageEnter(pageId);
      }

      // 스크롤 최상단
      $('.content-area').scrollTop(0);
    }
  },

  /* ==========================================
   * 화면 진입 이벤트
   * ========================================== */
  onPageEnter: function(pageId) {
    switch(pageId) {
      case 'scr-002':
        PMS_INTERACTIONS.initGisangTable();
        PMS_INTERACTIONS.initInlineTabs('scr-002');
        break;

      case 'scr-004':
        PMS_INTERACTIONS.initDesignChangeTable();
        this.renderDesignChangeDelta();
        this.renderDesignChangeTimeline();
        break;

      case 'scr-005':
        PMS_INTERACTIONS.initDocTable();
        break;

      case 'scr-006':
        this.renderLifecycleData();
        break;

      case 'scr-008':
        PMS_INTERACTIONS.initProgressChart();
        this.renderGanttChart();
        this.renderBehindProjectsFilter();
        break;

      case 'scr-009':
        this.renderHolidayWorkList();
        PMS_INTERACTIONS.initInlineTabs('scr-009');
        break;

      case 'scr-010':
        PMS_INTERACTIONS.initContractTable();
        break;

      case 'scr-011':
        PMS_INTERACTIONS.initSubcontractTable();
        this.renderSubcontractKPI();
        break;

      case 'scr-012':
        this.renderDocApprovalList();
        PMS_INTERACTIONS.initInlineTabs('scr-012');
        break;

      case 'scr-013':
        PMS_INTERACTIONS.initCompletionDocTable();
        this.renderDocTree();
        break;

      case 'scr-014':
        this.renderMinjaConstructDetail();
        this.renderMinjaConstructProgress();
        PMS_INTERACTIONS.initInlineTabs('scr-014');
        break;

      case 'scr-015':
        PMS_INTERACTIONS.initMinjaOpsChart();
        this.renderMinjaLifecycleTimeline();
        break;

      case 'scr-016':
        this.renderCodeTree();
        PMS_INTERACTIONS.initInlineTabs('scr-016');
        break;

      case 'scr-017':
        PMS_INTERACTIONS.initAccountTable();
        PMS_INTERACTIONS.initInlineTabs('scr-017');
        break;
    }
  },

  /* ==========================================
   * 브레드크럼 업데이트
   * ========================================== */
  updateBreadcrumb: function(pageId) {
    const breadcrumbs = {
      'scr-001': ['홈', '사업 종합 관제 대시보드'],
      'scr-002': ['홈', '기성관리', '기성관리 내역'],
      'scr-003': ['홈', '기성관리', '기성 신청 상세'],
      'scr-004': ['홈', '계약관리', '설계변경 대장'],
      'scr-005': ['홈', '문서관리', '사업자료관리'],
      'scr-006': ['홈', '민자관리', '민자사업 생애주기'],
      'scr-007': ['홈', '시스템 관리', '준공 후 계정유지 정책'],
      'scr-008': ['홈', '공정관리', '공정관리 현황 (P6 연계)'],
      'scr-009': ['홈', '공정관리', '휴일공사 승인 프로세스'],
      'scr-010': ['홈', '계약관리', '계약 대장'],
      'scr-011': ['홈', '계약관리', '하도급 관리'],
      'scr-012': ['홈', '문서관리', '문서 결재/접수/발송'],
      'scr-013': ['홈', '문서관리', '준공도서 분류/OCR'],
      'scr-014': ['홈', '민자관리', '민자 시공관리 상세'],
      'scr-015': ['홈', '민자관리', '민자 운영관리'],
      'scr-016': ['홈', '시스템 관리', '코드체계 관리'],
      'scr-017': ['홈', '시스템 관리', '권한/계정 관리'],
    };

    const crumbs = breadcrumbs[pageId] || ['홈'];
    const $bc = $('.breadcrumb-bar');
    if (!$bc.length) return;

    let html = `<a class="breadcrumb-home" href="#">${crumbs[0]}</a>`;
    crumbs.slice(1).forEach((c, idx) => {
      html += `<span class="sep"><i class="ri ri-arrow-right-s-line"></i></span>`;
      if (idx === crumbs.length - 2) {
        html += `<span class="current">${c}</span>`;
      } else {
        html += `<a href="#">${c}</a>`;
      }
    });
    $bc.html(html);
  },

  /* ==========================================
   * 네비게이션 활성 업데이트
   * ========================================== */
  updateNavActive: function(pageId) {
    const moduleMap = {
      'scr-001': 'dashboard',
      'scr-002': 'gisang', 'scr-003': 'gisang',
      'scr-004': 'contract', 'scr-010': 'contract', 'scr-011': 'contract',
      'scr-005': 'doc', 'scr-012': 'doc', 'scr-013': 'doc',
      'scr-006': 'minja', 'scr-014': 'minja', 'scr-015': 'minja',
      'scr-007': 'admin', 'scr-016': 'admin', 'scr-017': 'admin',
      'scr-008': 'progress', 'scr-009': 'progress',
    };

    const activeModule = moduleMap[pageId];
    $('.nav-module-btn').removeClass('is-active');
    if (activeModule) {
      $(`#nav-module-${activeModule} .nav-module-btn`).addClass('is-active');
    }
  },

  /* ==========================================
   * SCR-001: 부진공정 목록 렌더링
   * ========================================== */
  renderBehindProjects: function() {
    const $list = $('#behind-projects-list');
    if (!$list.length) return;

    const html = PMS_DATA.behindProjects.map(p => {
      const riskClass = PMS_DATA.getRiskClass(p.gap);
      const colorMap = { critical: '#DC2626', warning: '#EA580C', yellow: '#D97706', green: '#059669' };
      const color = colorMap[riskClass];

      return `
        <div class="behind-list-item behind-project-row" data-id="${p.id}" style="cursor:pointer">
          <div class="risk-dot risk-dot--${riskClass}" style="width:10px;height:10px;flex-shrink:0"></div>
          <div style="flex:1;min-width:0">
            <div style="font-size:13px;font-weight:600;color:var(--color-text);white-space:nowrap;overflow:hidden;text-overflow:ellipsis" title="${p.name}">${p.name}</div>
            <div style="font-size:11.5px;color:var(--color-text-muted)">${p.section} · PM: ${p.pm}</div>
          </div>
          <div style="text-align:right;flex-shrink:0">
            ${PMS_COMPONENTS.renderAlertBadge(p.gap, p.behindWeeks)}
            <div style="font-size:11px;color:var(--color-text-muted);margin-top:3px">실적 ${p.actualPct}%</div>
          </div>
        </div>
      `;
    }).join('');

    $list.html(html);
  },

  /* ==========================================
   * SCR-001: 미결재 기한초과 렌더링
   * ========================================== */
  renderOverdueApprovals: function() {
    const $list = $('#overdue-approvals-list');
    if (!$list.length) return;

    const html = PMS_DATA.overdueApprovals.map(item => `
      <div class="behind-list-item overdue-approval-row" data-id="${item.id}" style="cursor:pointer">
        <div style="flex:1;min-width:0">
          <div style="font-size:13px;font-weight:600;color:var(--color-text)">${item.type} — ${item.project}</div>
          <div style="font-size:11.5px;color:var(--color-text-muted)">기안자: ${item.submitter} · 금액: ${item.amount}</div>
        </div>
        <div style="text-align:right;flex-shrink:0">
          ${PMS_COMPONENTS.renderDdayCounter(-((item.overdayDays || item.overdueDays) || 1))}
          <div style="font-size:11px;color:#DC2626;margin-top:3px">현재: ${item.currentApprover}</div>
        </div>
      </div>
    `).join('');

    $list.html(html);
  },

  /* ==========================================
   * 알림 배지 개수 렌더링
   * ========================================== */
  renderNotificationCount: function() {
    const unreadCount = PMS_DATA.notifications.filter(n => !n.isRead).length;
    if (unreadCount > 0) {
      $('#notification-badge-dot').show();
    }
  },

  /* ==========================================
   * SCR-004: 설계변경 누계 델타 렌더링
   * ========================================== */
  renderDesignChangeDelta: function() {
    const totalDelta = PMS_DATA.designChangeList.reduce((sum, d) => sum + d.changeAmount, 0);
    const sign = totalDelta > 0 ? '+' : '';
    const color = totalDelta > 0 ? 'positive' : 'negative';

    $('#design-change-delta').html(`
      <div class="contract-delta">
        <div class="contract-delta-label">설계변경 누계 증감액</div>
        <div class="contract-delta-amount contract-delta-amount--${color}">${sign}${totalDelta.toLocaleString('ko-KR')}만원</div>
      </div>
    `);
  },

  /* ==========================================
   * SCR-004: 변경이력 타임라인 렌더링
   * ========================================== */
  renderDesignChangeTimeline: function() {
    const $el = $('#design-change-timeline');
    if (!$el.length) return;

    const html = PMS_DATA.designChangeList.slice(0, 5).map(item => {
      const sign = item.changeAmount > 0 ? '+' : '';
      const color = item.changeAmount > 0 ? '#DC2626' : '#059669';
      return `
        <div class="timeline-entry">
          <div class="timeline-dot ${item.statusCode === 'in-review' ? 'timeline-dot--highlight' : ''}"></div>
          <div class="timeline-text">
            <div class="timeline-action">${item.changeNo} 설계변경 — ${item.projectName} <span style="font-weight:700;color:${color};margin-left:6px">${sign}${item.changeAmount.toLocaleString('ko-KR')}만원</span></div>
            <div class="timeline-time">${item.reqDate} · ${item.status}</div>
          </div>
        </div>
      `;
    }).join('');

    $el.html(`<div class="timeline-log">${html}</div>`);
  },

  /* ==========================================
   * SCR-006: 민자 생애주기 렌더링
   * ========================================== */
  renderLifecycleData: function() {
    const project = PMS_DATA.minjaProjects[0];
    if (!project) return;

    const $stepper = $('#lifecycle-stepper');
    if ($stepper.length) {
      $stepper.html(PMS_COMPONENTS.renderLifecycleStepper(
        project.phases, project.phaseStatus, project.phaseDates
      ));
    }

    const $timeline = $('#lifecycle-timeline-wrap');
    if ($timeline.length) {
      const totalYears = project.endYear - project.startYear;
      const elapsed = 2026 - project.startYear;
      const pct = (elapsed / totalYears * 100).toFixed(1);
      const markerLeft = pct + '%';

      const labels = [];
      for (let y = project.startYear; y <= project.endYear; y += 5) {
        labels.push(y + '년');
      }

      $timeline.html(`
        <div class="lifecycle-timeline-wrap">
          <div class="lifecycle-timeline-track">
            <div class="lifecycle-timeline-past" style="width:${pct}%"></div>
            <div class="lifecycle-timeline-marker" style="left:${markerLeft}"
              data-tippy-content="현재: 2026년 (협약 ${elapsed}년차)"></div>
          </div>
          <div class="lifecycle-timeline-labels">
            ${labels.map(l => `<span>${l}</span>`).join('')}
          </div>
        </div>
      `);
      PMS_COMPONENTS.initTooltips('.lifecycle-timeline-marker');
    }

    const $completeness = $('#completeness-index');
    if ($completeness.length) {
      const idx = project.completenessIdx;
      const level = idx >= 90 ? 'high' : (idx >= 70 ? 'medium' : 'low');
      $completeness.html(`
        <div class="completeness-index">
          <div style="display:flex;justify-content:space-between;font-size:12px;margin-bottom:4px">
            <span style="font-weight:600">핀코드 연결 완전성</span>
            <span style="font-weight:700;color:${level === 'high' ? '#059669' : level === 'medium' ? '#D97706' : '#DC2626'}">${idx}%</span>
          </div>
          <div class="completeness-bar-track">
            <div class="completeness-bar-fill completeness-bar-fill--${level}" style="width:${idx}%"></div>
          </div>
          <div style="font-size:11px;color:var(--color-text-muted);margin-top:3px">${100 - idx}개 항목 미연결</div>
        </div>
      `);
    }
  },

  /* ==========================================
   * SCR-008: 간트 차트 렌더링
   * ========================================== */
  renderGanttChart: function() {
    const $gantt = $('#gantt-chart-body');
    if (!$gantt.length) return;

    const project = PMS_DATA.p6Projects[0];
    if (!project) return;

    const months = ['23.04', '23.07', '23.10', '24.01', '24.04', '24.07', '24.10', '25.01', '25.04', '25.07', '25.10', '26.01'];

    $gantt.html(PMS_COMPONENTS.renderGanttRows(project.tasks, months));
  },

  /* ==========================================
   * SCR-008: 부진공정 필터 패널
   * ========================================== */
  renderBehindProjectsFilter: function() {
    const $panel = $('#behind-projects-filter-panel');
    if (!$panel.length) return;

    const html = PMS_DATA.behindProjects.map(p => `
      <div class="behind-list-item" style="cursor:pointer;padding:10px 8px">
        <div class="risk-dot risk-dot--${PMS_DATA.getRiskClass(p.gap)}"></div>
        <div style="flex:1;min-width:0">
          <div style="font-size:12.5px;font-weight:600;color:var(--color-text);white-space:nowrap;overflow:hidden;text-overflow:ellipsis" title="${p.name}">${p.name.substring(0,16)}...</div>
          <div style="margin-top:4px">${PMS_COMPONENTS.renderProgressGapBar(p.plannedPct, p.actualPct)}</div>
        </div>
      </div>
    `).join('');

    $panel.html(html);
  },

  /* ==========================================
   * SCR-009: 휴일공사 목록 렌더링
   * ========================================== */
  renderHolidayWorkList: function() {
    const $list = $('#holiday-work-list');
    if (!$list.length) return;

    const html = PMS_DATA.holidayWorkList.map(item => `
      <div class="card-panel" style="margin-bottom:10px;cursor:pointer" onclick="PMS_APP.showHolidayDetail('${item.id}')">
        <div class="card-panel-header">
          <div style="display:flex;align-items:center;gap:8px;flex:1">
            <span class="alert-badge-inline ${item.status === '승인완료' ? 'alert-badge-inline--green' : (item.isOverdue ? 'alert-badge-inline--red' : 'alert-badge-inline--yellow')}">${item.status}</span>
            <span style="font-size:13px;font-weight:600">${item.project}</span>
            <span style="font-size:11.5px;color:var(--color-text-muted)">${item.section}</span>
          </div>
          <span style="font-size:12px;color:var(--color-text-muted)">${item.workDate} (${item.holiday})</span>
        </div>
        <div class="card-panel-body" style="padding:12px 16px">
          <div style="display:flex;align-items:center;justify-content:space-between;gap:16px">
            <div style="flex:1">
              <div style="font-size:12.5px;color:var(--color-text);margin-bottom:6px">${item.reason}</div>
              <div style="font-size:11.5px;color:var(--color-text-muted)">투입인원: ${item.workers}명 · 유형: ${item.type}</div>
            </div>
            <div>${PMS_COMPONENTS.renderApprovalPipeline(item.steps)}</div>
          </div>
        </div>
      </div>
    `).join('');

    $list.html(html);
  },

  /* ==========================================
   * SCR-009: 휴일공사 상세
   * ========================================== */
  showHolidayDetail: function(id) {
    const item = PMS_DATA.holidayWorkList.find(h => h.id === id);
    if (!item) return;

    const html = `
      <div style="display:flex;flex-direction:column;gap:14px">
        <div class="card-panel">
          <div class="card-panel-header"><div class="card-panel-title">승인 요청 정보</div></div>
          <div class="card-panel-body">
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;font-size:13px">
              <div><div class="ocr-meta-label">사업명</div><div class="ocr-meta-value">${item.project}</div></div>
              <div><div class="ocr-meta-label">구간</div><div class="ocr-meta-value">${item.section}</div></div>
              <div><div class="ocr-meta-label">작업일</div><div class="ocr-meta-value">${item.workDate} (${item.holiday})</div></div>
              <div><div class="ocr-meta-label">투입인원</div><div class="ocr-meta-value">${item.workers}명</div></div>
              <div style="grid-column:1/-1"><div class="ocr-meta-label">작업사유</div><div class="ocr-meta-value">${item.reason}</div></div>
            </div>
          </div>
        </div>
        <div class="card-panel">
          <div class="card-panel-header"><div class="card-panel-title">결재 흐름</div></div>
          <div class="card-panel-body">
            <div class="step-indicator">
              ${PMS_COMPONENTS.renderStepIndicator(item.steps.map(s => ({
                name: s.name, role: s.role,
                status: s.status === 'done' ? 'done' : (s.status === 'in-review' ? 'active' : 'pending'),
                date: s.date,
              })))}
            </div>
          </div>
        </div>
        ${item.isOverdue ? `
          <div class="warning-banner warning-banner--danger">
            <i class="ri ri-alarm-warning-line"></i>
            긴급사후 승인 48시간 기한 초과. 즉시 결재 처리가 필요합니다.
          </div>
        ` : ''}
      </div>
    `;

    const footerHtml = item.status !== '승인완료' ? `
      <button class="btn btn--ghost btn--sm" onclick="PMS_COMPONENTS.closeSlideover()">닫기</button>
      <button class="btn btn--danger btn--sm" onclick="PMS_INTERACTIONS.rejectHolidayWork('${item.id}')">반려</button>
      <button class="btn btn--primary btn--sm" onclick="PMS_INTERACTIONS.approveHolidayWork('${item.id}')">승인</button>
    ` : `<button class="btn btn--ghost btn--sm" onclick="PMS_COMPONENTS.closeSlideover()">닫기</button>`;

    PMS_COMPONENTS.openSlideover(`휴일공사 승인 — ${item.id}`, html, footerHtml);
  },

  /* ==========================================
   * SCR-011: 하도급 KPI 카드
   * ========================================== */
  renderSubcontractKPI: function() {
    const $el = $('#subcontract-kpi');
    if (!$el.length) return;

    const overdueCount = PMS_DATA.subcontractList.filter(s => s.ddayStatus === 'overdue').length;
    const warningCount = PMS_DATA.subcontractList.filter(s => s.ddayStatus === 'warning').length;

    $el.html(`
      <div class="subcon-kpi-row">
        <div class="kpi-card">
          <div class="kpi-label"><i class="ri ri-building-line"></i> 전체 하도급 업체</div>
          <div class="kpi-value">${PMS_DATA.subcontractList.length}<span style="font-size:14px;font-weight:500;margin-left:4px">개사</span></div>
        </div>
        <div class="kpi-card ${overdueCount > 0 ? 'kpi-card--danger' : ''}">
          <div class="kpi-label"><i class="ri ri-time-line"></i> 대금지급 지연</div>
          <div class="kpi-value kpi-value--${overdueCount > 0 ? 'danger' : 'success'}">${overdueCount}<span style="font-size:14px;font-weight:500;margin-left:4px">건</span></div>
          <div class="kpi-meta">원도급+15일 기한 초과</div>
        </div>
        <div class="kpi-card ${warningCount > 0 ? 'kpi-card--warning' : ''}">
          <div class="kpi-label"><i class="ri ri-alert-line"></i> 임박 기한 (7일 이내)</div>
          <div class="kpi-value kpi-value--${warningCount > 0 ? 'warning' : 'success'}">${warningCount}<span style="font-size:14px;font-weight:500;margin-left:4px">건</span></div>
        </div>
      </div>
    `);
  },

  /* ==========================================
   * SCR-012: 문서결재 목록 렌더링
   * ========================================== */
  renderDocApprovalList: function() {
    const $list = $('#doc-approval-list');
    if (!$list.length) return;

    const html = PMS_DATA.docList.map(doc => `
      <div class="card-panel" style="margin-bottom:10px;cursor:pointer" onclick="PMS_APP.showDocDetail('${doc.id}')">
        <div class="card-panel-header">
          <div style="display:flex;align-items:center;gap:8px;flex:1;min-width:0">
            <span class="alert-badge-inline ${doc.status === '결재완료' ? 'alert-badge-inline--green' : (doc.status === '기한초과' ? 'alert-badge-inline--red' : 'alert-badge-inline--yellow')}">${doc.status}</span>
            <span style="font-size:13px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${doc.title}</span>
          </div>
          <span style="font-size:11.5px;color:var(--color-text-muted);flex-shrink:0;margin-left:8px">${doc.submitDate}</span>
        </div>
        <div class="card-panel-body" style="padding:12px 16px">
          ${PMS_COMPONENTS.renderApprovalPipeline(doc.pipeline)}
        </div>
      </div>
    `).join('');

    $list.html(html);
  },

  /* ==========================================
   * SCR-012: 문서 상세
   * ========================================== */
  showDocDetail: function(id) {
    const doc = PMS_DATA.docList.find(d => d.id === id);
    if (!doc) return;

    const html = `
      <div style="display:flex;flex-direction:column;gap:14px">
        <div class="card-panel">
          <div class="card-panel-header"><div class="card-panel-title">문서 정보</div></div>
          <div class="card-panel-body">
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;font-size:13px">
              <div><div class="ocr-meta-label">문서번호</div><div class="ocr-meta-value">${doc.id}</div></div>
              <div><div class="ocr-meta-label">유형</div><div class="ocr-meta-value">${doc.type}</div></div>
              <div><div class="ocr-meta-label">사업명</div><div class="ocr-meta-value">${doc.project}</div></div>
              <div><div class="ocr-meta-label">기안자</div><div class="ocr-meta-value">${doc.submitter}</div></div>
              <div><div class="ocr-meta-label">기안일</div><div class="ocr-meta-value">${doc.submitDate}</div></div>
              <div><div class="ocr-meta-label">처리기한</div><div class="ocr-meta-value">${doc.dueDate}</div></div>
            </div>
          </div>
        </div>
        <div class="card-panel">
          <div class="card-panel-header"><div class="card-panel-title">결재라인</div></div>
          <div class="card-panel-body">
            <div class="step-indicator">
              ${PMS_COMPONENTS.renderStepIndicator(doc.pipeline.map(s => ({
                name: s.name, role: s.role,
                status: s.status === 'done' ? 'done' : (s.status === 'in-review' ? 'active' : (s.status === 'overdue' ? 'rejected' : 'pending')),
                date: null,
              })))}
            </div>
          </div>
        </div>
      </div>
    `;

    PMS_COMPONENTS.openSlideover(`문서 상세 — ${doc.id}`, html,
      `<button class="btn btn--ghost btn--sm" onclick="PMS_COMPONENTS.closeSlideover()">닫기</button>
       <button class="btn btn--danger btn--sm btn--ghost" onclick="">반려</button>
       <button class="btn btn--primary btn--sm" onclick="PMS_APP.approveDoc('${doc.id}')">결재 처리</button>`
    );
  },

  /* ==========================================
   * 결재 처리
   * ========================================== */
  approveDoc: async function(id) {
    const confirmed = await PMS_COMPONENTS.confirmDialog({
      title: '결재 처리',
      html: '<p style="font-size:13.5px">이 문서를 결재 처리합니다. <strong>법적 효력이 발생합니다.</strong></p>',
      confirmText: '결재 처리',
      type: 'warning',
    });
    if (confirmed) {
      PMS_COMPONENTS.closeSlideover();
      PMS_COMPONENTS.toast('결재가 완료되었습니다.', 'success');
    }
  },

  /* ==========================================
   * SCR-013: 분류체계 트리 렌더링
   * ========================================== */
  renderDocTree: function() {
    const $tree = $('#doc-classification-tree');
    if (!$tree.length) return;

    const treeData = [
      { l1: '설계도서', l2: ['토목', '건축', '전기', '통신', '기계'] },
      { l1: '준공서류', l2: ['검사서류', '인허가서류', '하자서류'] },
      { l1: '계약서류', l2: ['원도급계약', '하도급계약', '변경계약'] },
    ];

    let html = '';
    treeData.forEach(l1 => {
      html += `
        <div class="doc-tree-item" onclick="$(this).next('.l2-group').slideToggle(100)">
          <i class="ri ri-folder-line" style="color:var(--color-primary)"></i> ${l1.l1}
          <i class="ri ri-arrow-down-s-line" style="margin-left:auto;font-size:13px"></i>
        </div>
        <div class="l2-group" style="display:none">
          ${l1.l2.map(l2 => `
            <div class="doc-tree-item doc-tree-l2 ${l2 === '토목' ? 'is-active' : ''}" data-l2="${l2}">
              <i class="ri ri-folder-open-line" style="font-size:13px;color:var(--color-text-muted)"></i> ${l2}
              <span style="margin-left:auto;font-size:11px;color:var(--color-text-muted)">${Math.floor(Math.random() * 20 + 3)}</span>
            </div>
          `).join('')}
        </div>
      `;
    });

    $tree.html(html);
  },

  /* ==========================================
   * SCR-014: 민자 시공 상세 렌더링
   * ========================================== */
  renderMinjaConstructDetail: function() {
    const project = PMS_DATA.minjaProjects[0];
    if (!project) return;

    const $header = $('#minja-construct-header');
    if ($header.length) {
      $header.html(`
        <div style="display:flex;align-items:center;gap:12px;flex-wrap:wrap">
          <span class="bto-btl-badge"><i class="ri ri-building-2-line"></i> ${project.type}</span>
          <span style="font-size:14px;font-weight:600">${project.name}</span>
          <span style="font-size:12px;color:var(--color-text-muted)">SPC: ${project.spc}</span>
          <span style="font-size:12px;color:var(--color-text-muted)">협약잔여: ${project.endYear - 2026}년</span>
          <span class="pincode-link pincode-link--linked" style="margin-left:auto"><i class="ri ri-links-line"></i> 핀코드 연결됨</span>
        </div>
      `);
    }
  },

  /* ==========================================
   * SCR-014: 민자 시공 공구별 공정 렌더링
   * ========================================== */
  renderMinjaConstructProgress: function() {
    const $el = $('#minja-construct-progress');
    if (!$el.length) return;

    const items = [
      { name: '1공구 (진접역)', planned: 78.4, actual: 76.2 },
      { name: '2공구 (진건읍)', planned: 65.1, actual: 63.8 },
      { name: '3공구 (당역~오남)', planned: 58.2, actual: 49.1 },
      { name: '4공구 (오남역)', planned: 45.0, actual: 44.2 },
    ];

    const html = items.map(item =>
      `<div style="margin-bottom:12px">${PMS_COMPONENTS.renderProgressGapBar(item.planned, item.actual, item.name)}</div>`
    ).join('');

    $el.html(html);
  },

  /* ==========================================
   * SCR-015: 민자 운영 타임라인 렌더링
   * ========================================== */
  renderMinjaLifecycleTimeline: function() {
    const project = PMS_DATA.minjaProjects[1]; // 운영 중인 프로젝트
    if (!project) return;

    const $wrap = $('#minja-ops-lifecycle');
    if (!$wrap.length) return;

    const totalYears = project.endYear - project.startYear;
    const elapsed = 2026 - project.startYear;
    const pct = (elapsed / totalYears * 100).toFixed(1);

    $wrap.html(`
      <div style="padding:8px 0">
        <div style="display:flex;justify-content:space-between;font-size:12px;margin-bottom:4px">
          <span>${project.startYear}년 (운영 시작)</span>
          <span style="font-weight:700;color:var(--color-primary)">현재 (운영 ${elapsed}년차)</span>
          <span>${project.endYear}년 (운영 종료)</span>
        </div>
        <div class="lifecycle-timeline-track" style="margin:0">
          <div class="lifecycle-timeline-past" style="width:${pct}%"></div>
          <div class="lifecycle-timeline-marker" style="left:${pct}%" data-tippy-content="2026년 현재"></div>
        </div>
        <div style="font-size:11.5px;color:var(--color-text-muted);margin-top:8px;text-align:center">
          잔여 협약기간: ${project.endYear - 2026}년 (${pct}% 경과)
        </div>
      </div>
    `);
    PMS_COMPONENTS.initTooltips('.lifecycle-timeline-marker');
  },

  /* ==========================================
   * SCR-016: 코드체계 트리 렌더링
   * ========================================== */
  renderCodeTree: function() {
    const $tree = $('#code-l1-list');
    if (!$tree.length) return;

    const html = PMS_DATA.codeL1List.map(item => `
      <div class="code-tree-item ${item.id === 'C001' ? 'is-active' : ''}" data-code="${item.code}" onclick="PMS_APP.selectCodeL1('${item.id}', this)">
        <i class="ri ri-code-s-slash-line" style="color:var(--color-primary);font-size:13px"></i>
        <span style="flex:1">${item.code}</span>
        <span style="font-size:11.5px;color:var(--color-text-muted)">${item.name}</span>
        ${item.linked ?
          `<span class="pincode-link pincode-link--linked" style="font-size:10px;padding:1px 5px"><i class="ri ri-links-line"></i></span>` :
          `<span class="pincode-link pincode-link--unlinked" style="font-size:10px;padding:1px 5px"><i class="ri ri-link-unlink"></i></span>`
        }
        <span style="font-size:11px;color:var(--color-text-muted)">${item.count}</span>
      </div>
    `).join('');

    $tree.html(html);
  },

  selectCodeL1: function(id, el) {
    $('#code-l1-list .code-tree-item').removeClass('is-active');
    $(el).addClass('is-active');
    const item = PMS_DATA.codeL1List.find(c => c.id === id);
    if (!item) return;

    const $detail = $('#code-l2-detail');
    if (!$detail.length) return;

    const l2Items = Array.from({length: 3}, (_, i) => ({
      code: `${item.code}-${String(i+1).padStart(3, '0')}`,
      name: `${item.name} 세부코드 ${i+1}`,
      pincode: i % 2 === 0,
    }));

    const html = l2Items.map(l2 => `
      <div class="code-tree-item">
        <i class="ri ri-subtract-line" style="font-size:11px;color:var(--color-text-muted)"></i>
        <span style="flex:1;font-size:12.5px">${l2.code}</span>
        <span style="font-size:12px;color:var(--color-text-muted)">${l2.name}</span>
        ${l2.pincode ?
          `<span class="pincode-link pincode-link--linked"><i class="ri ri-links-line"></i> 연결됨</span>` :
          `<span class="pincode-link pincode-link--unlinked"><i class="ri ri-link-unlink"></i> 미연결</span>`
        }
      </div>
    `).join('');

    $detail.html(html);
  },

  /* ==========================================
   * 글로벌 이벤트 바인딩
   * ========================================== */
  initGlobalEvents: function() {
    // 슬라이드오버 닫기
    $('#slideover-overlay').on('click', function() {
      PMS_COMPONENTS.closeSlideover();
    });

    // 가이드 투어 시작
    $('#btn-guide-tour').on('click', function() {
      PMS_INTERACTIONS.startTour();
    });

    // 알림 패널 토글
    $('#btn-notifications').on('click', function(e) {
      e.stopPropagation();
      PMS_INTERACTIONS.toggleNotificationPanel();
    });

    // 사용자 드롭다운 토글
    $('#btn-user-menu').on('click', function(e) {
      e.stopPropagation();
      PMS_INTERACTIONS.toggleUserDropdown();
    });

    // 외부 클릭 시 드롭다운/패널 닫기
    $(document).on('click', function(e) {
      if (!$(e.target).closest('#notification-panel, #btn-notifications').length) {
        $('#notification-panel').removeClass('is-open');
      }
      if (!$(e.target).closest('#user-dropdown, #btn-user-menu').length) {
        $('#user-dropdown').removeClass('is-open');
      }
    });

    // P6 동기화 버튼
    $(document).on('click', '#btn-p6-sync', function() {
      PMS_INTERACTIONS.syncP6();
    });

    // 다크모드 토글
    $(document).on('click', '#btn-darkmode', function() {
      const $html = $('html');
      const isDark = $html.hasClass('dark');
      if (isDark) {
        $html.removeClass('dark');
        localStorage.setItem('fde-theme', 'light');
        $(this).find('i').removeClass('ri-sun-line').addClass('ri-moon-line');
        PMS_COMPONENTS.toast('라이트 모드로 전환되었습니다.', 'info');
      } else {
        $html.addClass('dark');
        localStorage.setItem('fde-theme', 'dark');
        $(this).find('i').removeClass('ri-moon-line').addClass('ri-sun-line');
        PMS_COMPONENTS.toast('다크 모드로 전환되었습니다.', 'info');
      }
    });

    // 기성 신청 화면 이동
    $(document).on('click', '.btn-new-gisang', function() {
      PMS_APP.navigate('scr-003');
    });

    // 준공 후 계정유지 정책 링크
    $(document).on('click', '.link-preserved-policy', function() {
      PMS_APP.navigate('scr-007');
    });

    // 하도급 승인 처리
    $(document).on('click', '#btn-approve-holiday', async function() {
      const confirmed = await PMS_COMPONENTS.confirmDialog({
        title: '휴일공사 승인',
        html: '<p>선택한 휴일공사 신청을 승인 처리합니다.</p>',
        confirmText: '승인',
        type: 'warning',
      });
      if (confirmed) {
        PMS_COMPONENTS.toast('휴일공사 승인 처리되었습니다.', 'success');
      }
    });

    // 계약 일괄 동기화
    $(document).on('click', '#btn-bulk-sync', function() {
      PMS_COMPONENTS.toast('KR 전자조달 전체 동기화 요청 중...', 'info');
      setTimeout(() => PMS_COMPONENTS.toast('5건 계약 동기화 완료.', 'success'), 2000);
    });

    // SCR-003 기성 신청서 제출
    $(document).on('click', '#btn-gisang-submit', async function() {
      const confirmed = await PMS_COMPONENTS.confirmDialog({
        title: '기성 신청 상신',
        html: `<p style="font-size:13.5px">기성 신청서를 결재라인에 상신합니다. <strong>상신 후에는 수정이 불가합니다.</strong></p>
               <div class="warning-banner warning-banner--warning" style="margin-top:10px">
                 <i class="ri ri-attachment-line"></i> 퇴직자 고용현황 서류가 첨부되어 있는지 확인하십시오.
               </div>`,
        confirmText: '결재 상신',
        type: 'warning',
      });
      if (confirmed) {
        PMS_COMPONENTS.toast('기성 신청서가 결재라인에 상신되었습니다.', 'success');
      }
    });

    // Keyboard shortcut
    $(document).on('keydown', function(e) {
      if (e.key === 'Escape') {
        PMS_COMPONENTS.closeSlideover();
        $('#notification-panel').removeClass('is-open');
        $('#user-dropdown').removeClass('is-open');
      }
    });
  },

  /* ==========================================
   * 슬라이드오버 초기화
   * ========================================== */
  initSlideOver: function() {
    const panelHtml = `
      <div id="slideover-overlay" class="slideover-overlay"></div>
      <div id="slideover-panel" class="slideover-panel">
        <div class="slideover-header">
          <div class="slideover-title">상세 정보</div>
          <button class="btn btn--ghost btn--sm" onclick="PMS_COMPONENTS.closeSlideover()" aria-label="닫기">
            <i class="ri ri-close-line" style="font-size:18px"></i>
          </button>
        </div>
        <div class="slideover-body"></div>
        <div class="slideover-footer" style="display:none"></div>
      </div>
    `;
    $('body').append(panelHtml);
  },
};

// DOM 준비 후 초기화
$(document).ready(function() {
  PMS_APP.init();
});
