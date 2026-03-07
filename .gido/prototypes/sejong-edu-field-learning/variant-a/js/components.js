/* components.js - 공통 컴포넌트 초기화 */

/* === Notyf 인스턴스 (전역) === */
let notyf;

function initNotyf() {
  notyf = new Notyf({
    duration: 3000,
    position: { x: 'right', y: 'top' },
    types: [
      {
        type: 'success',
        background: 'var(--color-status-complete)',
        icon: { className: 'ri-check-line', tagName: 'i', color: '#fff' },
      },
      {
        type: 'error',
        background: 'var(--color-status-rejected)',
        icon: { className: 'ri-error-warning-line', tagName: 'i', color: '#fff' },
      },
    ],
    dismissible: true,
  });
}

function showSuccess(msg) { notyf && notyf.success(msg); }
function showError(msg)   { notyf && notyf.error(msg); }

/* === 역할 배지 렌더 === */
function renderRoleBadge(role) {
  const r = MOCK.roles[role];
  if (!r) return '';
  return `<span class="role-badge ${r.badge}"><i class="${r.icon}"></i>${r.label}</span>`;
}

/* === 상태 배지 렌더 === */
function renderStatusBadge(status, label) {
  const map = {
    pending:    'status-badge--pending',
    processing: 'status-badge--processing',
    complete:   'status-badge--complete',
    rejected:   'status-badge--rejected',
    renting:    'status-badge--renting',
    returned:   'status-badge--returned',
    overdue:    'status-badge--overdue',
  };
  const cls = map[status] || 'status-badge--pending';
  return `<span class="status-badge ${cls}">${label}</span>`;
}

/* === 공지사항 렌더 === */
function renderNoticeList(notices, container) {
  const html = notices.map(n => `
    <div class="notice-item ${n.pinned ? 'notice-item--pinned' : ''}" data-id="${n.id}" role="button" tabindex="0">
      ${n.pinned ? '<i class="ri-pushpin-2-fill notice-item__pin" aria-label="고정"></i>' : ''}
      <span class="notice-item__badge">${n.category}</span>
      <span class="notice-item__title">${n.title}</span>
      ${n.locked ? '<i class="ri-lock-line notice-item__lock" aria-label="로그인 필요"></i>' : ''}
      <span class="notice-item__meta">
        <span>${n.author}</span>
        <span>|</span>
        <span>${n.date}</span>
        <span>|</span>
        <span>조회 ${n.views.toLocaleString()}</span>
      </span>
    </div>
  `).join('');
  $(container).html(html);
}

/* === KPI 카드 렌더 === */
function renderKpiCards(kpiData, container) {
  const html = Object.values(kpiData).map(k => `
    <div class="kpi-card">
      <div class="kpi-card__header">
        <span class="kpi-card__label">${k.label}</span>
        <span class="kpi-card__icon" style="background:${k.color};color:${k.iconColor}"><i class="${k.icon}"></i></span>
      </div>
      <div class="kpi-card__value" data-countup="${k.value}">0<span class="kpi-card__unit">건</span></div>
    </div>
  `).join('');
  $(container).html(html);
}

/* === CountUp 초기화 === */
function initCountUp() {
  // CountUp UMD: window.CountUp 또는 window.countUp.CountUp
  const CountUpClass = (window.CountUp && window.CountUp.CountUp)
    ? window.CountUp.CountUp
    : (window.CountUp || null);

  if (!CountUpClass) return;

  $('[data-countup]').each(function() {
    const $el = $(this);
    const target = parseInt($el.attr('data-countup'), 10);
    const $unit = $el.find('.kpi-card__unit').detach();
    $el.text('0');
    $el.append($unit);

    try {
      const cu = new CountUpClass($el[0], target, {
        duration: 1.5,
        separator: ',',
      });
      if (!cu.error) cu.start();
    } catch (e) {
      $el.text(target.toLocaleString());
      $el.append($unit);
    }
  });
}

/* === StatusStepper 렌더 === */
function renderStatusStepper(steps, currentStep, containerId) {
  let html = '<div class="status-stepper" role="list">';
  steps.forEach((step, i) => {
    const isDone   = i < currentStep;
    const isActive = i === currentStep;
    const cls = isDone ? 'is-done' : (isActive ? 'is-active' : '');

    html += `
      <div class="stepper-step ${cls}" role="listitem" data-step="${i}"
           data-tippy-content="${step.date ? step.date + ': ' + step.desc : step.label + ' 단계'}"
           aria-label="${step.label}${isDone ? ' (완료)' : isActive ? ' (현재)' : ''}">
        <div class="stepper-step__circle">
          ${isDone ? '<i class="ri-check-line"></i>' : i + 1}
        </div>
        <div class="stepper-step__content">
          <span class="stepper-step__label">${step.label}</span>
          ${step.sub ? `<span class="stepper-step__sub">${step.sub}</span>` : ''}
        </div>
      </div>
    `;

    if (i < steps.length - 1) {
      html += `<div class="stepper-connector ${isDone ? 'is-done' : ''}" aria-hidden="true"></div>`;
    }
  });
  html += '</div>';
  $('#' + containerId).html(html);

  // Tippy 초기화
  if (window.tippy) {
    tippy('#' + containerId + ' [data-tippy-content]', {
      theme: 'light',
      placement: 'top',
      arrow: true,
    });
  }
}

/* === 처리 이력 타임라인 렌더 === */
function renderTimeline(history, container) {
  const html = history.map(item => `
    <div class="timeline-item ${item.done ? 'is-done' : ''}">
      <div class="timeline-item__date">${item.date}</div>
      <div class="timeline-item__content">${item.status}</div>
      <div class="timeline-item__desc">${item.desc}</div>
    </div>
  `).join('');
  $(container).html(`<div class="timeline">${html}</div>`);
}

/* === 탭 패널 초기화 === */
function initTabPanel(panelSelector) {
  $(document).on('click', `${panelSelector} .tab-btn`, function() {
    const $panel  = $(this).closest('.tab-panel');
    const target  = $(this).attr('data-tab');

    $panel.find('.tab-btn').removeClass('is-active');
    $(this).addClass('is-active');

    $panel.find('.tab-content').removeClass('is-active');
    $panel.find(`[data-tab-content="${target}"]`).addClass('is-active');
  });
}

/* === Collapsible Panel 초기화 === */
function initCollapsible() {
  $(document).on('click', '.collapsible-panel__header', function() {
    const $panel = $(this).closest('.collapsible-panel');
    $panel.toggleClass('is-open');
    const isOpen = $panel.hasClass('is-open');
    $(this).attr('aria-expanded', isOpen);
  });
}

/* === Tippy 전역 초기화 === */
function initTippy() {
  if (!window.tippy) return;
  tippy('[data-tippy-content]', {
    theme: 'light',
    placement: 'top',
    arrow: true,
    delay: [200, 0],
  });
}

/* === SweetAlert2 헬퍼 === */
function confirmDialog(opts) {
  return Swal.fire({
    icon: opts.icon || 'question',
    title: opts.title || '확인',
    html: opts.html || opts.text || '',
    showCancelButton: true,
    confirmButtonText: opts.confirmText || '확인',
    cancelButtonText: opts.cancelText || '취소',
    confirmButtonColor: opts.danger ? '#B91C1C' : 'var(--color-primary)',
    cancelButtonColor: '#6B7280',
    reverseButtons: true,
    customClass: {
      popup: 'swal-popup-custom',
    },
  });
}

/* === 재고 카드 렌더 === */
function renderInventoryCards(items, container) {
  const html = items.map(item => {
    const isEmpty = item.remaining === 0;
    return `
      <div class="inventory-card ${isEmpty ? 'is-empty' : ''}"
           data-id="${item.id}"
           role="button"
           tabindex="${isEmpty ? '-1' : '0'}"
           aria-label="${item.name} 잔여 ${item.remaining}개${isEmpty ? ' (재고 없음)' : ''}"
           aria-disabled="${isEmpty}">
        <div class="inventory-card__check"><i class="ri-check-line"></i></div>
        <div class="inventory-card__icon">${item.icon}</div>
        <div class="inventory-card__name">${item.name}</div>
        <div class="inventory-card__remaining">
          ${item.remaining}<span>개 남음</span>
        </div>
        <div class="inventory-card__total">전체 ${item.total}개</div>
        ${item.category ? `<div class="inventory-card__total">${item.category}</div>` : ''}
      </div>
    `;
  }).join('');
  $(container).html(html);
}

/* === 공지사항 상세 모달 === */
function showNoticeModal(notice) {
  Swal.fire({
    title: notice.title,
    html: `
      <div style="text-align:left">
        <p style="font-size:13px;color:#6B7280;margin-bottom:16px">
          ${notice.author} · ${notice.date} · 조회 ${notice.views}
        </p>
        <p style="color:#111827;line-height:1.7">
          안녕하십니까? 세종특별자치시 교육지원청입니다.<br><br>
          2026년 1학기 관련 업무 진행 안내를 드립니다.<br>
          자세한 사항은 담당 부서로 문의하시기 바랍니다.<br><br>
          감사합니다.
        </p>
      </div>
    `,
    confirmButtonText: '닫기',
    confirmButtonColor: 'var(--color-primary)',
    width: '600px',
  });
}

/* === 회원 승인 큐 렌더 === */
function renderApprovalQueue(items, container) {
  const roleLabel = { teacher: '교직원', parent: '학부모', instructor: '강사', admin: '관리자' };
  const html = items.map(item => `
    <div class="approval-item" data-id="${item.id}">
      <div class="approval-item__avatar"><i class="ri-user-line"></i></div>
      <div class="approval-item__info">
        <div class="approval-item__name">${item.name} <span style="font-size:12px;color:#6B7280">(${roleLabel[item.role] || item.role})</span></div>
        <div class="approval-item__sub">${item.school} · ${item.applyDate} · ${item.email}</div>
      </div>
      <div class="approval-item__actions">
        <button class="btn btn--secondary btn--sm js-approve" data-id="${item.id}" aria-label="${item.name} 승인">
          <i class="ri-check-line"></i> 승인
        </button>
        <button class="btn btn--danger btn--sm js-reject" data-id="${item.id}" aria-label="${item.name} 반려">
          <i class="ri-close-line"></i> 반려
        </button>
      </div>
    </div>
  `).join('');
  $(container).html(html);
}

/* === 다운로드 이력 렌더 === */
function renderDownloadLog(logs, container) {
  const rows = logs.map(l => `
    <tr>
      <td>${l.id}</td>
      <td>${l.admin}</td>
      <td><i class="ri-file-excel-2-line" style="color:#15803D"></i> ${l.file}</td>
      <td>${l.reason}</td>
      <td>${l.datetime}</td>
      <td>${l.ip}</td>
    </tr>
  `).join('');
  $(container).html(`
    <table class="download-log-table">
      <thead>
        <tr>
          <th>번호</th><th>담당자</th><th>파일명</th><th>사유</th><th>일시</th><th>IP</th>
        </tr>
      </thead>
      <tbody>${rows}</tbody>
    </table>
  `);
}

/* === 퀵링크 그리드 렌더 === */
function renderQuickLinks(role, container) {
  const links = {
    teacher: [
      { label: '수학여행 신청', icon: '🚌', page: 'tour-apply' },
      { label: '강사 인력풀', icon: '👩‍🏫', page: 'inst-list' },
      { label: '현장체험 인력', icon: '🏕️', page: 'field-pool' },
      { label: '교구 대여',    icon: '🎻', page: 'rent-apply' },
      { label: '정보 공개방',  icon: '📋', page: 'field-board' },
      { label: '돌봄 예약',    icon: '🏫', page: 'care-reserve' },
    ],
    parent: [
      { label: '돌봄 예약',    icon: '🏫', page: 'care-reserve' },
      { label: '공지사항',     icon: '📢', page: 'home' },
      { label: '정보 공개방',  icon: '📋', page: 'field-board' },
    ],
    instructor: [
      { label: '제안서 등록',  icon: '📝', page: 'inst-form' },
      { label: '내 현황',      icon: '📊', page: 'inst-list' },
      { label: '공지사항',     icon: '📢', page: 'home' },
    ],
    admin: [
      { label: '관리자 대시보드', icon: '🖥️', page: 'admin-dash' },
      { label: '회원 관리',       icon: '👥', page: 'admin-settings' },
      { label: '수학여행 현황',   icon: '🚌', page: 'tour-status' },
      { label: '대여 현황',       icon: '🎻', page: 'rent-status' },
    ],
  };
  const items = links[role] || links.teacher;
  const html = items.map(l => `
    <button class="quicklink-item" data-page="${l.page}"
            role="button" aria-label="${l.label} 바로가기">
      <span class="quicklink-item__icon">${l.icon}</span>
      <span class="quicklink-item__label">${l.label}</span>
    </button>
  `).join('');
  $(container).html(html);
}

/* === 사이드바 메뉴 렌더 === */
function renderSidebar(role) {
  const menus = {
    teacher: [
      { section: '나의 서비스', items: [
        { icon: 'ri-home-4-line',    label: '홈',              page: 'home' },
        { icon: 'ri-bus-line',       label: '수학여행 컨설팅', page: 'tour-apply' },
        { icon: 'ri-file-list-line', label: '신청 현황',       page: 'tour-status' },
      ]},
      { section: '인력풀', items: [
        { icon: 'ri-team-line',      label: '강사 인력풀',     page: 'inst-list' },
        { icon: 'ri-group-line',     label: '현장체험 인력',   page: 'field-pool' },
      ]},
      { section: '정보·자료', items: [
        { icon: 'ri-book-open-line', label: '정보 공개방',     page: 'field-board' },
        { icon: 'ri-tools-line',     label: '교구 대여 신청',  page: 'rent-apply' },
        { icon: 'ri-calendar-line',  label: '대여 현황',       page: 'rent-status' },
        { icon: 'ri-heart-line',     label: '돌봄 예약',       page: 'care-reserve' },
      ]},
    ],
    parent: [
      { section: '서비스', items: [
        { icon: 'ri-home-4-line',    label: '홈',           page: 'home' },
        { icon: 'ri-heart-line',     label: '돌봄 예약',    page: 'care-reserve' },
        { icon: 'ri-book-open-line', label: '정보 공개방',  page: 'field-board' },
      ]},
    ],
    instructor: [
      { section: '나의 서비스', items: [
        { icon: 'ri-home-4-line',    label: '홈',          page: 'home' },
        { icon: 'ri-file-edit-line', label: '제안서 등록', page: 'inst-form' },
        { icon: 'ri-team-line',      label: '인력풀 목록', page: 'inst-list' },
      ]},
    ],
    admin: [
      { section: '관리', items: [
        { icon: 'ri-home-4-line',      label: '홈',            page: 'home' },
        { icon: 'ri-dashboard-line',   label: '관리자 대시보드', page: 'admin-dash' },
        { icon: 'ri-settings-3-line',  label: '관리자 설정',    page: 'admin-settings' },
      ]},
      { section: '모니터링', items: [
        { icon: 'ri-bus-line',         label: '수학여행 현황',  page: 'tour-status' },
        { icon: 'ri-tools-line',       label: '대여 현황',      page: 'rent-status' },
        { icon: 'ri-team-line',        label: '강사 인력풀',    page: 'inst-list' },
        { icon: 'ri-group-line',       label: '현장체험 인력',  page: 'field-pool' },
      ]},
    ],
  };

  const menuData = menus[role] || menus.teacher;
  let html = '';
  menuData.forEach(section => {
    html += `<div class="sidebar-section">`;
    html += `<div class="sidebar-section-label">${section.section}</div>`;
    section.items.forEach(item => {
      html += `
        <div class="sidebar-item" data-page="${item.page}" role="button" tabindex="0"
             aria-label="${item.label}">
          <i class="${item.icon} sidebar-item__icon" aria-hidden="true"></i>
          <span class="sidebar-item__text">${item.label}</span>
        </div>
      `;
    });
    html += '</div><div class="sidebar-divider" aria-hidden="true"></div>';
  });
  $('#sidebar-nav').html(html);
}

/* === 챗봇 패널 메시지 추가 === */
function appendChatMessage(text, type) {
  const $body = $('#chatbot-panel-body');
  const cls = type === 'bot' ? 'chatbot-message--bot' : 'chatbot-message--user';
  const $msg = $(`<div class="chatbot-message ${cls}">${text}</div>`);
  $body.append($msg);
  $body.scrollTop($body[0].scrollHeight);
}
