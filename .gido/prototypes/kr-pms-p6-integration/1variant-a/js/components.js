/* components.js — 철도공단 PMS 통합 플랫폼 공통 컴포넌트 */
'use strict';

/* =====================================================
 * Toast 알림 (Notyf)
 * ===================================================== */
const Toast = {
  _notyf: null,
  init() {
    this._notyf = new Notyf({
      duration: 3500,
      position: { x: 'right', y: 'top' },
      types: [
        { type: 'success', background: '#059669', icon: { className: 'ri-check-line', tagName: 'i' } },
        { type: 'error',   background: '#DC2626', icon: { className: 'ri-error-warning-line', tagName: 'i' } },
        { type: 'warning', background: '#D97706', icon: { className: 'ri-alert-line', tagName: 'i' } }
      ]
    });
  },
  success(msg) { this._notyf && this._notyf.success(msg); },
  error(msg)   { this._notyf && this._notyf.error(msg); },
  warning(msg) { this._notyf && this._notyf.open({ type: 'warning', message: msg }); },
  info(msg)    { this._notyf && this._notyf.open({ type: 'success', message: msg }); }
};

/* =====================================================
 * SweetAlert2 이중 확인 다이얼로그
 * ===================================================== */
const Confirm = {
  async legal(title, desc, confirmText = '확인') {
    const result = await Swal.fire({
      title: title,
      html: `<div style="font-size:14px;line-height:1.6;color:#374151;">${desc}</div><div style="margin-top:12px;padding:10px;background:#FEF2F2;border-radius:4px;font-size:12px;color:#7F1D1D;font-weight:600;">※ 법적 효력이 발생하는 행위입니다. 신중하게 확인 후 진행하세요.</div>`,
      icon: 'warning',
      showCancelButton: true,
      confirmButtonColor: '#1E3A5F',
      cancelButtonColor: '#6B7280',
      confirmButtonText: `<i class="ri-check-line"></i> ${confirmText}`,
      cancelButtonText: '취소',
      reverseButtons: true,
      customClass: { popup: 'fde-swal-popup' }
    });
    return result.isConfirmed;
  },

  async danger(title, desc) {
    const result = await Swal.fire({
      title: title,
      html: `<div style="font-size:14px;color:#374151;">${desc}</div>`,
      icon: 'error',
      showCancelButton: true,
      confirmButtonColor: '#DC2626',
      cancelButtonColor: '#6B7280',
      confirmButtonText: '<i class="ri-delete-bin-line"></i> 삭제',
      cancelButtonText: '취소',
      reverseButtons: true
    });
    return result.isConfirmed;
  },

  async info(title, html) {
    await Swal.fire({
      title: title,
      html: html,
      icon: 'info',
      confirmButtonColor: '#1E3A5F',
      confirmButtonText: '확인'
    });
  }
};

/* =====================================================
 * 승인 파이프라인 렌더링
 * ===================================================== */
function renderApprovalPipeline(steps) {
  const statusMap = {
    pending:   { icon: 'ri-time-line', cls: 'pending' },
    'in-review': { icon: 'ri-loader-2-line', cls: 'in-review' },
    overdue:   { icon: 'ri-alarm-warning-line', cls: 'overdue' },
    approved:  { icon: 'ri-check-line', cls: 'approved' },
    rejected:  { icon: 'ri-close-line', cls: 'rejected' }
  };
  let html = '<div class="approval-pipeline">';
  steps.forEach((step, i) => {
    const s = statusMap[step.status] || statusMap.pending;
    html += `<div class="approval-step approval-step--${s.cls}">
      <div class="approval-step__dot"><i class="${s.icon}"></i></div>
      <div class="approval-step__name">${step.name}</div>
      <div class="approval-step__role">${step.role}</div>
    </div>`;
    if (i < steps.length - 1) {
      const connDone = steps[i+1] && (steps[i+1].status === 'approved' || steps[i+1].status === 'in-review');
      html += `<div class="approval-connector${connDone ? ' approval-connector--done' : ''}"></div>`;
    }
  });
  html += '</div>';
  return html;
}

/* =====================================================
 * 스텝 인디케이터 렌더링
 * ===================================================== */
function renderStepIndicator(steps) {
  let html = '<div class="step-indicator">';
  steps.forEach((step, i) => {
    html += `<div class="step-item step-item--${step.status}">
      <div class="step-item__circle">${step.status === 'done' ? '<i class="ri-check-line"></i>' : (i+1)}</div>
      <div class="step-item__label">${step.label}</div>
      ${step.date ? `<div class="step-item__date">${step.date}</div>` : ''}
    </div>`;
    if (i < steps.length - 1) {
      html += `<div class="step-connector${step.status === 'done' ? ' step-connector--done' : ''}"></div>`;
    }
  });
  html += '</div>';
  return html;
}

/* =====================================================
 * Progress Gap Bar 렌더링
 * ===================================================== */
function renderProgressGapBar(plan, actual, label = '') {
  const gap = actual - plan;
  const status = getGapStatus(gap);
  const gapSign = gap > 0 ? '+' : '';
  return `<div class="progress-gap-bar">
    <div class="progress-gap-bar__labels">
      <span>${label}</span>
      <span>계획 <strong>${plan}%</strong> / 실적 <strong>${actual}%</strong></span>
    </div>
    <div class="progress-gap-bar__track">
      <div class="progress-gap-bar__plan" style="width:${plan}%"></div>
      <div class="progress-gap-bar__actual progress-gap-bar__actual--${status}" style="width:${actual}%"></div>
    </div>
    <div class="progress-gap-bar__gap progress-gap-bar__gap--${gap >= 0 ? 'positive' : 'negative'}">
      갭 ${gapSign}${gap.toFixed(1)}%p
    </div>
  </div>`;
}

/* =====================================================
 * 상태 인디케이터 렌더링
 * ===================================================== */
function renderStatusIndicator(status, label) {
  const colorMap = { 'on-track': 'green', 'warning': 'yellow', 'behind': 'orange', 'critical': 'red', 'normal': 'green' };
  const color = colorMap[status] || 'green';
  return `<span class="status-indicator status-indicator--${color}"><span class="status-indicator__dot"></span>${label}</span>`;
}

/* =====================================================
 * Alert Badge 렌더링
 * ===================================================== */
function renderAlertBadge(gapPct, weeksConsecutive) {
  let cls = 'green';
  if (gapPct < -7) cls = 'red';
  else if (gapPct < -4) cls = 'orange';
  else if (gapPct < -1) cls = 'yellow';
  const icon = gapPct < -1 ? 'ri-arrow-down-line' : 'ri-arrow-up-line';
  return `<span class="alert-badge alert-badge--${cls}"><i class="${icon}"></i>${gapPct.toFixed(1)}%p ${weeksConsecutive > 0 ? `/ ${weeksConsecutive}주 연속` : ''}</span>`;
}

/* =====================================================
 * D-Day Counter
 * ===================================================== */
function renderDdayCounter(targetDate, label = '') {
  const diff = dayjs(targetDate).diff(dayjs(), 'day');
  let cls = 'safe';
  let text = `D-${Math.abs(diff)}`;
  if (diff < 0) { cls = 'overdue'; text = `D+${Math.abs(diff)} 초과`; }
  else if (diff <= 7) cls = 'danger';
  else if (diff <= 30) cls = 'warning';
  return `<span class="dday-counter dday-counter--${cls}"><i class="ri-calendar-line"></i>${label ? label + ' ' : ''}${text}</span>`;
}

/* =====================================================
 * 기성 상태 배지
 * ===================================================== */
function renderGiseongStatus(status) {
  const map = {
    '기성신청': 'badge badge--info',
    '기성확정': 'badge badge--warning',
    '기성지급완료': 'badge badge--success',
    '반려': 'badge badge--error',
    '보완요청': 'badge badge--warning'
  };
  return `<span class="${map[status] || 'badge'}">${status}</span>`;
}

/* =====================================================
 * Sync Status Badge
 * ===================================================== */
function renderSyncBadge(status) {
  const map = {
    synced:   { text: '동기화 완료', icon: 'ri-checkbox-circle-line' },
    mismatch: { text: '불일치', icon: 'ri-alert-line' },
    error:    { text: '오류', icon: 'ri-close-circle-line' },
    syncing:  { text: '동기화 중', icon: 'ri-refresh-line' }
  };
  const s = map[status] || map.error;
  return `<span class="sync-badge sync-badge--${status}"><span class="sync-badge__dot"></span><i class="${s.icon}"></i>${s.text}</span>`;
}

/* =====================================================
 * Gap Indicator (공정률)
 * ===================================================== */
function renderGapIndicator(gap) {
  let cls = 'positive';
  if (gap < -5) cls = 'danger';
  else if (gap < -1) cls = 'warning';
  const sign = gap > 0 ? '+' : '';
  const icon = gap < 0 ? 'ri-arrow-down-line' : 'ri-arrow-up-line';
  return `<span class="gap-indicator gap-indicator--${cls}"><i class="${icon}"></i>${sign}${gap.toFixed(1)}%p</span>`;
}

/* =====================================================
 * 툴팁 초기화 (Tippy.js)
 * ===================================================== */
function initTooltips() {
  try {
    if (typeof tippy === 'function') {
      tippy('[data-tippy-content]', {
        arrow: true,
        duration: [100, 0],
        placement: 'top'
      });
    }
  } catch (e) {
    console.warn('[PMS] Tippy 초기화 실패, title 폴백 적용:', e.message);
    $('[data-tippy-content]').each(function() {
      $(this).attr('title', $(this).attr('data-tippy-content'));
    });
  }
}

/* =====================================================
 * 사이드바 초기화
 * ===================================================== */
function initSidebar() {
  // 사이드바 토글 (접기/펼치기)
  $(document).on('click', '.sidebar__toggle-btn', function() {
    const $sidebar = $('.sidebar');
    $sidebar.toggleClass('sidebar--collapsed');
    const isCollapsed = $sidebar.hasClass('sidebar--collapsed');
    const $icon = $(this).find('i');
    $icon.toggleClass('ri-menu-fold-line', !isCollapsed)
         .toggleClass('ri-menu-unfold-line', isCollapsed);
    localStorage.setItem('pms-sidebar-collapsed', isCollapsed ? '1' : '0');
  });

  // 사이드바 아이템 클릭 → 서브메뉴 토글
  $(document).on('click', '.sidebar__item[data-expand]', function(e) {
    e.preventDefault();
    const target = $(this).data('expand');
    $('#' + target).toggleClass('open');
    $(this).find('.ri-arrow-down-s-line').toggleClass('open');
  });

  // 사이드바 복원
  if (localStorage.getItem('pms-sidebar-collapsed') === '1') {
    $('.sidebar').addClass('sidebar--collapsed');
    $('.sidebar__toggle-btn i').removeClass('ri-menu-fold-line').addClass('ri-menu-unfold-line');
  }
}

/* =====================================================
 * 글로벌 알람바 초기화
 * ===================================================== */
function initAlarmBar() {
  const alarms = [];
  if (AppData.kpiSummary.criticalProjects > 0) {
    alarms.push(`부진공정 ${AppData.kpiSummary.criticalProjects}건`);
  }
  if (AppData.kpiSummary.overdueApprovals > 0) {
    alarms.push(`미결재 기한초과 ${AppData.kpiSummary.overdueApprovals}건`);
  }
  if (AppData.kpiSummary.syncErrorCount > 0) {
    alarms.push(`P6 동기화 오류 ${AppData.kpiSummary.syncErrorCount}건`);
  }

  if (alarms.length > 0) {
    const itemsHtml = alarms.map(a => `<span class="alarm-bar__item">${a}</span>`).join('');
    $('#alarm-bar-items').html(itemsHtml);
    $('.alarm-bar').addClass('alarm-bar--visible');
  }

  $(document).on('click', '.alarm-bar__close', function() {
    $('.alarm-bar').removeClass('alarm-bar--visible');
  });
}

/* =====================================================
 * 테이블 유틸
 * ===================================================== */
function formatAmountCell(amount) {
  if (!amount && amount !== 0) return '-';
  return `<span style="font-variant-numeric: tabular-nums;">${amount.toLocaleString('ko-KR')}원</span>`;
}

/* =====================================================
 * 드롭다운 메뉴
 * ===================================================== */
function initDropdowns() {
  $(document).on('click', '[data-dropdown-trigger]', function(e) {
    e.stopPropagation();
    const targetId = $(this).data('dropdown-trigger');
    $('#' + targetId).toggleClass('hidden');
  });

  $(document).on('click', function() {
    $('[data-dropdown-menu]').addClass('hidden');
  });
}

/* =====================================================
 * 인라인 탭 전환
 * ===================================================== */
function initInlineTabs() {
  $(document).on('click', '.inline-tab__item:not(.disabled)', function() {
    const $tabGroup = $(this).closest('[data-tab-group]');
    const tab = $(this).data('tab');

    $tabGroup.find('.inline-tab__item').removeClass('active');
    $(this).addClass('active');

    const panelGroup = $tabGroup.data('tab-group');
    $(`[data-tab-panel="${panelGroup}"]`).addClass('hidden');
    $(`[data-tab-panel="${panelGroup}"][data-panel-id="${tab}"]`).removeClass('hidden');
  });
}

/* =====================================================
 * 사이드오버 패널 (슬라이드)
 * ===================================================== */
function openSlideover(contentHtml, title = '') {
  $('#slideover-title').text(title);
  $('#slideover-body').html(contentHtml);
  $('#slideover').addClass('open');
  $('#slideover-backdrop').addClass('open');
}

function closeSlideover() {
  $('#slideover').removeClass('open');
  $('#slideover-backdrop').removeClass('open');
}
