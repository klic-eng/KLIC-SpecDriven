/**
 * components.js - KR PMS P6 Integration Variant B
 * 공통 컴포넌트 빌더 (모달, 슬라이드오버, 알림, 툴팁 등)
 */

const PMS_COMPONENTS = {

  /* ==========================================
   * Notyf 인스턴스
   * ========================================== */
  _notyf: null,

  getNotyf: function() {
    if (!this._notyf && window.Notyf) {
      this._notyf = new Notyf({
        duration: 3500,
        position: { x: 'right', y: 'top' },
        types: [
          {
            type: 'warning',
            background: '#D97706',
            icon: { className: 'ri ri-alert-line', tagName: 'i', color: 'white' },
          },
          {
            type: 'info',
            background: '#2563EB',
            icon: { className: 'ri ri-information-line', tagName: 'i', color: 'white' },
          },
        ],
      });
    }
    return this._notyf;
  },

  toast: function(msg, type = 'success') {
    const n = this.getNotyf();
    if (!n) return;
    if (type === 'success') n.success(msg);
    else if (type === 'error') n.error(msg);
    else if (type === 'warning') n.open({ type: 'warning', message: msg });
    else if (type === 'info') n.open({ type: 'info', message: msg });
  },

  /* ==========================================
   * SweetAlert2 이중 확인 다이얼로그
   * ========================================== */
  confirmDialog: async function({ title, html, confirmText = '확인', cancelText = '취소', type = 'warning' }) {
    if (!window.Swal) return true;

    const iconMap = {
      warning: 'warning',
      danger: 'error',
      info: 'info',
      success: 'success',
    };

    const result = await Swal.fire({
      title: title,
      html: html,
      icon: iconMap[type] || 'warning',
      showCancelButton: true,
      confirmButtonText: confirmText,
      cancelButtonText: cancelText,
      confirmButtonColor: type === 'danger' ? '#DC2626' : '#1E3A5F',
      cancelButtonColor: '#6B7280',
      reverseButtons: true,
      focusCancel: true,
      customClass: {
        popup: 'swal-pms-popup',
        confirmButton: 'swal-pms-btn-confirm',
        cancelButton: 'swal-pms-btn-cancel',
      },
    });

    return result.isConfirmed;
  },

  /* ==========================================
   * 슬라이드오버 패널
   * ========================================== */
  openSlideover: function(title, contentHtml, footerHtml = '') {
    const $overlay = $('#slideover-overlay');
    const $panel = $('#slideover-panel');
    const $panelTitle = $panel.find('.slideover-title');
    const $panelBody = $panel.find('.slideover-body');
    const $panelFooter = $panel.find('.slideover-footer');

    $panelTitle.text(title);
    $panelBody.html(contentHtml);

    if (footerHtml) {
      $panelFooter.html(footerHtml).show();
    } else {
      $panelFooter.hide();
    }

    $overlay.addClass('is-open');
    setTimeout(() => $panel.addClass('is-open'), 10);
    $('body').css('overflow', 'hidden');
  },

  closeSlideover: function() {
    const $overlay = $('#slideover-overlay');
    const $panel = $('#slideover-panel');

    $panel.removeClass('is-open');
    setTimeout(() => {
      $overlay.removeClass('is-open');
      $('body').css('overflow', '');
    }, 300);
  },

  /* ==========================================
   * 승인 파이프라인 렌더링
   * ========================================== */
  renderApprovalPipeline: function(steps) {
    if (!steps || !steps.length) return '';

    const stepHtml = steps.map((step, idx) => {
      const statusClass = step.status;
      let icon = idx + 1;
      if (step.status === 'done') icon = '<i class="ri-check-line"></i>';
      if (step.status === 'overdue') icon = '<i class="ri-time-line"></i>';
      if (step.status === 'rejected') icon = '<i class="ri-close-line"></i>';

      return `
        <div class="pipeline-step ${statusClass}">
          <div class="pipeline-dot">${icon}</div>
          <div class="pipeline-label">${step.name}<br><span style="font-size:9px;opacity:0.7">${step.role}</span></div>
        </div>
      `;
    }).join('');

    return `<div class="approval-pipeline" style="gap:16px;">${stepHtml}</div>`;
  },

  /* ==========================================
   * Step Indicator 렌더링
   * ========================================== */
  renderStepIndicator: function(steps) {
    if (!steps || !steps.length) return '';

    return steps.map(step => {
      let icon = '';
      if (step.status === 'done') icon = '<i class="ri-check-line"></i>';
      else if (step.status === 'active') icon = '<i class="ri-time-line"></i>';
      else if (step.status === 'rejected') icon = '<i class="ri-close-line"></i>';
      else icon = '';

      return `
        <div class="step-item ${step.status}">
          <div class="step-circle">${icon || steps.indexOf(step) + 1}</div>
          <div class="step-content">
            <div class="step-title">${step.name} <span style="font-size:11px;color:var(--color-text-muted);font-weight:400">(${step.role})</span></div>
            <div class="step-meta">${step.date ? '처리일: ' + step.date : step.status === 'active' ? '처리중...' : '대기중'}</div>
          </div>
        </div>
      `;
    }).join('');
  },

  /* ==========================================
   * Progress Gap Bar 렌더링
   * ========================================== */
  renderProgressGapBar: function(planned, actual, label = '') {
    const gap = actual - planned;
    const gapClass = gap >= 0 ? 'on-track' : (gap >= -3 ? 'behind' : 'critical');
    const gapColor = gap >= 0 ? '#059669' : (gap >= -3 ? '#D97706' : '#DC2626');
    const gapSign = gap >= 0 ? '+' : '';

    return `
      <div class="progress-gap-wrap">
        ${label ? `<div style="font-size:12px;font-weight:600;color:var(--color-text);margin-bottom:2px;">${label}</div>` : ''}
        <div class="progress-gap-labels">
          <span>실적 <strong>${actual}%</strong></span>
          <span style="color:${gapColor};font-weight:700">${gapSign}${gap.toFixed(1)}%p</span>
          <span>계획 ${planned}%</span>
        </div>
        <div class="progress-gap-track">
          <div class="progress-gap-plan" style="width:${planned}%"></div>
          <div class="progress-gap-actual progress-gap-actual--${gapClass}" style="width:${actual}%"></div>
        </div>
      </div>
    `;
  },

  /* ==========================================
   * Alert Badge 렌더링
   * ========================================== */
  renderAlertBadge: function(gap, weeks) {
    const riskClass = PMS_DATA.getRiskClass(gap);
    const classMap = {
      critical: 'alert-badge-inline--red',
      warning: 'alert-badge-inline--orange',
      yellow: 'alert-badge-inline--yellow',
      green: 'alert-badge-inline--green',
    };
    const sign = gap >= 0 ? '+' : '';
    return `
      <span class="alert-badge-inline ${classMap[riskClass]}">
        ${sign}${gap.toFixed(1)}%p / ${weeks}주 부진
      </span>
    `;
  },

  /* ==========================================
   * D-Day Counter 렌더링
   * ========================================== */
  renderDdayCounter: function(days) {
    let cls, label;
    if (days < 0) {
      cls = 'overdue';
      label = `D+${Math.abs(days)}`;
    } else if (days === 0) {
      cls = 'danger';
      label = 'D-Day';
    } else if (days <= 7) {
      cls = 'danger';
      label = `D-${days}`;
    } else if (days <= 30) {
      cls = 'warning';
      label = `D-${days}`;
    } else {
      cls = 'safe';
      label = `D-${days}`;
    }

    const icon = days < 0 ? 'ri-alarm-warning-line' : 'ri-calendar-line';
    return `<span class="dday-counter dday-counter--${cls}"><i class="ri ${icon}"></i> ${label}</span>`;
  },

  /* ==========================================
   * Sync Status Badge 렌더링
   * ========================================== */
  renderSyncBadge: function(status) {
    const map = {
      synced: { cls: 'sync-badge--synced', icon: 'ri-check-line', label: '동기화됨' },
      mismatch: { cls: 'sync-badge--mismatch', icon: 'ri-error-warning-line', label: '불일치' },
      error: { cls: 'sync-badge--error', icon: 'ri-close-circle-line', label: '오류' },
      syncing: { cls: 'sync-badge--syncing', icon: 'ri-refresh-line', label: '동기화중' },
    };
    const s = map[status] || map.error;
    return `<span class="sync-badge ${s.cls}"><i class="ri ${s.icon}"></i> ${s.label}</span>`;
  },

  /* ==========================================
   * Lifecycle Stepper 렌더링
   * ========================================== */
  renderLifecycleStepper: function(phases, phaseStatus, phaseDates) {
    return phases.map((phase, idx) => {
      const status = phaseStatus[idx];
      let icon = idx + 1;
      if (status === 'completed') icon = '<i class="ri-check-line"></i>';
      else if (status === 'current') icon = '<i class="ri-play-line"></i>';

      return `
        <div class="lifecycle-step ${status}">
          <div class="lifecycle-dot">${icon}</div>
          <div class="lifecycle-step-label">${phase}</div>
          <div class="lifecycle-step-date">${phaseDates[idx]}</div>
        </div>
      `;
    }).join('');
  },

  /* ==========================================
   * 알림 드롭다운 렌더링
   * ========================================== */
  renderNotifications: function() {
    const iconMap = {
      danger: { cls: 'notification-item-icon--danger', icon: 'ri-alarm-warning-line' },
      warn: { cls: 'notification-item-icon--warn', icon: 'ri-error-warning-line' },
      info: { cls: 'notification-item-icon--info', icon: 'ri-information-line' },
      success: { cls: 'notification-item-icon--success', icon: 'ri-checkbox-circle-line' },
    };

    return PMS_DATA.notifications.map(n => {
      const ico = iconMap[n.type] || iconMap.info;
      const unreadCls = n.isRead ? '' : 'is-unread';
      return `
        <div class="notification-item ${unreadCls}" data-id="${n.id}">
          <div class="notification-item-icon ${ico.cls}">
            <i class="ri ${ico.icon}"></i>
          </div>
          <div class="notification-item-text">
            ${n.title}
            <div class="notification-item-time">${n.time}</div>
          </div>
        </div>
      `;
    }).join('');
  },

  /* ==========================================
   * 기성 상세 슬라이드오버 내용 생성
   * ========================================== */
  buildGisangDetail: function(item) {
    if (!item) return '';

    const statusInfo = PMS_DATA.getStatusBadge(item.statusCode);
    const pipelineSteps = [
      { name: item.pm, role: '사업담당', status: 'done' },
      { name: '김태현', role: '팀장', status: item.statusCode === 'paid' ? 'done' : (item.statusCode === 'confirmed' ? 'done' : 'in-review') },
      { name: '이민수', role: '처장', status: item.statusCode === 'paid' ? 'done' : 'pending' },
      { name: '박우진', role: '이사', status: item.statusCode === 'paid' ? 'done' : 'pending' },
    ];

    return `
      <div style="display:flex;flex-direction:column;gap:16px;">
        <div style="display:flex;align-items:center;gap:10px;">
          <span class="alert-badge-inline ${statusInfo.cls}">${statusInfo.label}</span>
          <span style="font-size:13px;color:var(--color-text-muted)">${item.id}</span>
        </div>

        <div class="card-panel">
          <div class="card-panel-header"><div class="card-panel-title"><i class="ri ri-file-list-line"></i> 기성 기본정보</div></div>
          <div class="card-panel-body">
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:12px;font-size:13px;">
              <div><div class="ocr-meta-label">사업명</div><div class="ocr-meta-value">${item.projectName}</div></div>
              <div><div class="ocr-meta-label">공구</div><div class="ocr-meta-value">${item.section}</div></div>
              <div><div class="ocr-meta-label">계약업체</div><div class="ocr-meta-value">${item.contractor}</div></div>
              <div><div class="ocr-meta-label">기성월</div><div class="ocr-meta-value">${item.gisangMonth}</div></div>
              <div><div class="ocr-meta-label">신청금액</div><div class="ocr-meta-value" style="font-weight:700;color:var(--color-primary)">${PMS_DATA.formatAmount(item.applyAmount)}</div></div>
              <div><div class="ocr-meta-label">확정금액</div><div class="ocr-meta-value" style="font-weight:700">${item.confirmedAmount ? PMS_DATA.formatAmount(item.confirmedAmount) : '미확정'}</div></div>
            </div>
          </div>
        </div>

        <div class="card-panel">
          <div class="card-panel-header"><div class="card-panel-title"><i class="ri ri-flow-chart"></i> 결재라인 현황</div></div>
          <div class="card-panel-body">
            ${this.renderApprovalPipeline(pipelineSteps)}
          </div>
        </div>

        <div class="card-panel">
          <div class="card-panel-header"><div class="card-panel-title"><i class="ri ri-attachment-line"></i> 첨부 서류</div></div>
          <div class="card-panel-body">
            <div class="attachment-guard ${item.statusCode === 'return' ? 'attachment-guard--missing' : 'attachment-guard--attached'}">
              <i class="ri ${item.statusCode === 'return' ? 'ri-error-warning-line' : 'ri-checkbox-circle-line'}" style="font-size:24px;${item.statusCode === 'return' ? 'color:#DC2626' : 'color:#059669'}"></i>
              <div style="margin-top:6px;font-size:13px;font-weight:600;${item.statusCode === 'return' ? 'color:#991B1B' : 'color:#065F46'}">
                ${item.statusCode === 'return' ? '퇴직자 고용현황 서류 미첨부 — 서류 보완 후 재신청 필요' : '필수 첨부서류 완비 확인됨'}
              </div>
            </div>
          </div>
        </div>
      </div>
    `;
  },

  /* ==========================================
   * 공정관리 Gantt 렌더링
   * ========================================== */
  renderGanttRows: function(tasks, months) {
    const totalMonths = months.length;
    return tasks.map(task => {
      let barHtml = '';

      if (task.planned) {
        const [ps, pe] = task.planned;
        const left = (ps / totalMonths * 100).toFixed(1);
        const width = ((pe - ps) / totalMonths * 100).toFixed(1);
        barHtml += `<div class="gantt-bar gantt-bar--${task.actual ? task.status : 'default'}"
          style="left:${left}%;width:${width}%;opacity:0.35;top:8px;height:24px;"></div>`;
      }

      if (task.actual) {
        const [as, ae] = task.actual;
        const left = (as / totalMonths * 100).toFixed(1);
        const width = ((ae - as) / totalMonths * 100).toFixed(1);
        barHtml += `<div class="gantt-bar gantt-bar--${task.status}"
          style="left:${left}%;width:${width}%;top:8px;height:24px;">${task.name}</div>`;
      }

      return `
        <div class="gantt-row">
          <div class="gantt-label" title="${task.name}">${task.name}</div>
          <div class="gantt-track">${barHtml}</div>
        </div>
      `;
    }).join('');
  },

  /* ==========================================
   * 권한 매트릭스 렌더링
   * ========================================== */
  renderPermissionMatrix: function() {
    const roles = ['사업담당', '팀장', '처장', '이사', '시스템관리자'];
    const resources = [
      '기성신청 조회', '기성신청 등록', '기성확정', '기성지급 승인',
      '설계변경 조회', '설계변경 등록', '설계변경 승인',
      '계약대장 조회', '계약대장 관리',
      '하도급 관리', '문서 결재',
      '권한 관리', '코드 관리',
    ];

    const matrix = {
      '기성신청 조회': ['read', 'read', 'read', 'read', 'full'],
      '기성신청 등록': ['edit', 'read', 'none', 'none', 'full'],
      '기성확정': ['none', 'edit', 'edit', 'none', 'full'],
      '기성지급 승인': ['none', 'none', 'none', 'edit', 'full'],
      '설계변경 조회': ['read', 'read', 'read', 'read', 'full'],
      '설계변경 등록': ['edit', 'read', 'none', 'none', 'full'],
      '설계변경 승인': ['none', 'edit', 'edit', 'edit', 'full'],
      '계약대장 조회': ['read', 'read', 'read', 'read', 'full'],
      '계약대장 관리': ['edit', 'edit', 'none', 'none', 'full'],
      '하도급 관리': ['edit', 'edit', 'none', 'none', 'full'],
      '문서 결재': ['edit', 'edit', 'edit', 'edit', 'full'],
      '권한 관리': ['none', 'none', 'none', 'none', 'full'],
      '코드 관리': ['none', 'none', 'none', 'none', 'full'],
    };

    const permLabels = { none: '-', read: 'R', edit: 'RW', full: 'ALL', locked: '잠금' };

    let html = `
      <div class="permission-matrix">
        <table>
          <thead>
            <tr>
              <th>권한 항목</th>
              ${roles.map(r => `<th>${r}</th>`).join('')}
            </tr>
          </thead>
          <tbody>
    `;

    resources.forEach(res => {
      html += `<tr><td>${res}</td>`;
      roles.forEach((role, rIdx) => {
        const perm = matrix[res] ? (matrix[res][rIdx] || 'none') : 'none';
        html += `<td><span class="perm-cell perm-cell--${perm}" title="${perm}">${permLabels[perm]}</span></td>`;
      });
      html += `</tr>`;
    });

    html += `</tbody></table></div>`;
    return html;
  },

  /* ==========================================
   * Tippy 초기화 (공통)
   * ========================================== */
  initTooltips: function(selector = '[data-tippy-content]') {
    if (window.tippy) {
      tippy(selector, {
        theme: 'pms',
        animation: 'shift-away',
        delay: [200, 0],
        placement: 'top',
      });
    }
  },
};
