/**
 * IT 인트라넷 통합 플랫폼 - 인터랙션
 * 칸반 드래그앤드롭, 결재 처리, 가이드 투어 등
 */

'use strict';

// =========================================================
// 칸반 보드 드래그앤드롭 (SortableJS)
// =========================================================
function initKanban() {
  const columns = document.querySelectorAll('.kanban-column__body');
  columns.forEach(col => {
    if (!col._sortable) {
      col._sortable = Sortable.create(col, {
        group: 'kanban',
        animation: 150,
        ghostClass: 'sortable-ghost',
        dragClass: 'sortable-drag',
        onEnd: function(evt) {
          const colHeader = evt.to.closest('.kanban-column').querySelector('.kanban-column__header');
          const colTitleEl = colHeader.querySelector('span:not(.kanban-column__count)');
          const colName = colTitleEl ? colTitleEl.textContent.trim() : '다른 열';
          const cardTitle = evt.item.querySelector('.kanban-card__title').textContent.trim();
          toast(`"${cardTitle}" → "${colName}"으로 이동했습니다.`, 'success');
          updateKanbanCounts();
        }
      });
    }
  });
}

function updateKanbanCounts() {
  document.querySelectorAll('.kanban-column').forEach(col => {
    const count = col.querySelectorAll('.kanban-card').length;
    const countEl = col.querySelector('.kanban-column__count');
    if (countEl) countEl.textContent = count;
  });
}

// =========================================================
// 테이블 다중 선택
// =========================================================
function initTableSelection() {
  $(document).on('change', '.table-select-all', function() {
    const $table = $(this).closest('.table-wrapper');
    const checked = $(this).prop('checked');
    $table.find('.row-checkbox').prop('checked', checked);
    updateBulkActionBar($table);
  });

  $(document).on('change', '.row-checkbox', function() {
    const $table = $(this).closest('.table-wrapper');
    const total = $table.find('.row-checkbox').length;
    const checked = $table.find('.row-checkbox:checked').length;
    $table.find('.table-select-all').prop('indeterminate', checked > 0 && checked < total);
    $table.find('.table-select-all').prop('checked', checked === total && total > 0);
    updateBulkActionBar($table);
  });
}

function updateBulkActionBar($table) {
  const count = $table.find('.row-checkbox:checked').length;
  const $bulk = $table.find('.table-toolbar__bulk');
  if (count > 0) {
    $bulk.addClass('is-visible').find('.bulk-count').text(`${count}건 선택됨`);
  } else {
    $bulk.removeClass('is-visible');
  }
}

// =========================================================
// 테이블 행 클릭 → 사이드 패널
// =========================================================
function initTableRowClick() {
  $(document).on('click', '.approval-row[data-id]', function() {
    const id = $(this).data('id');
    const doc = APP_DATA.approvals.find(a => a.id === id);
    if (!doc) return;
    const html = buildApprovalDetailHTML(doc);
    openSidePanel(doc.title, html);
    $('.approval-row').removeClass('is-selected');
    $(this).addClass('is-selected');
  });
}

function buildApprovalDetailHTML(doc) {
  const detail = APP_DATA.approvalDetail;
  return `
    <div class="field-group">
      <span class="field-label">문서번호</span>
      <span class="field-value">${doc.id}</span>
    </div>
    <div class="field-group">
      <span class="field-label">문서유형</span>
      <span class="field-value">${doc.type}</span>
    </div>
    <div class="field-group">
      <span class="field-label">기안자</span>
      <span class="field-value">${doc.author} (${doc.dept})</span>
    </div>
    <div class="field-group">
      <span class="field-label">기안일</span>
      <span class="field-value">${doc.createdAt}</span>
    </div>
    <div class="field-group">
      <span class="field-label">상태</span>
      <span class="field-value">${statusBadge(doc.status)}</span>
    </div>
    ${doc.amount ? `<div class="field-group"><span class="field-label">금액</span><span class="field-value">${doc.amount}</span></div>` : ''}
    <div class="divider"></div>
    <div class="section-title">결재선</div>
    <div class="approval-line" style="overflow-x:auto; padding: 12px 0;">
      ${detail.approvalLine.map(step => `
        <div class="approval-step ${step.status === 'completed' ? 'is-completed' : step.status === 'current' ? 'is-current' : ''}">
          <div class="approval-step__avatar">${step.avatar}</div>
          <div class="approval-step__name">${step.name}</div>
          <div class="approval-step__role" style="font-size:10px;color:var(--color-text-muted)">${step.role}</div>
          <div class="approval-step__status">
            ${step.status === 'completed' ? '<span class="badge badge--success" style="font-size:10px">완료</span>' : step.status === 'current' ? '<span class="badge badge--warning" style="font-size:10px">대기</span>' : '<span class="badge" style="font-size:10px">미결</span>'}
          </div>
        </div>
      `).join('')}
    </div>
    ${doc.status === 'pending' ? `
    <div class="divider"></div>
    <div style="display:flex; gap: 8px; margin-top:8px;">
      <button class="btn btn--success flex-1" onclick="showApprovalModal('approve', '${doc.id}', '${doc.title}')">
        <i class="ri-check-line"></i> 승인
      </button>
      <button class="btn btn--danger flex-1" onclick="showApprovalModal('reject', '${doc.id}', '${doc.title}')">
        <i class="ri-close-line"></i> 반려
      </button>
    </div>
    ` : ''}
  `;
}

// =========================================================
// 업무일지 인라인 편집 (더블클릭)
// =========================================================
function initInlineEdit() {
  $(document).on('dblclick', '.worklog-title-cell', function() {
    const $cell = $(this);
    const original = $cell.text().trim();
    $cell.html(`<input type="text" class="form-input" value="${original}" style="padding:2px 6px; height:28px;">`);
    $cell.find('input').focus().select();

    $cell.find('input').on('blur keydown', function(e) {
      if (e.type === 'blur' || e.key === 'Enter') {
        const newVal = $(this).val().trim() || original;
        $cell.text(newVal);
        if (newVal !== original) {
          toast('업무일지 제목이 수정되었습니다.', 'success');
        }
      }
      if (e.key === 'Escape') {
        $cell.text(original);
      }
    });
  });
}

// =========================================================
// 메신저 메시지 전송
// =========================================================
function initMessenger() {
  $(document).on('keydown', '#chat-input', function(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      sendMessage();
    }
  });

  $(document).on('click', '#btn-send-msg', function() {
    sendMessage();
  });

  $(document).on('click', '.chat-item', function() {
    const name = $(this).find('.chat-item__name').first().text().trim();
    if (!name) return;
    const parts = name.split('\n');
    const roomName = parts[0].trim();
    $('#messenger-header-name').text(roomName);
    $('.chat-item').removeClass('is-active');
    $(this).addClass('is-active');
    $(this).find('.chat-item__unread').remove();
  });
}

function sendMessage() {
  const $input = $('#chat-input');
  const msg = $input.val().trim();
  if (!msg) return;

  const time = dayjs().format('HH:mm');
  const html = `
    <div class="chat-msg chat-msg--mine">
      <div>
        <div class="chat-msg__bubble">${DOMPurify.sanitize(msg)}</div>
      </div>
      <div class="chat-msg__time">${time}</div>
    </div>
  `;
  $('#chat-messages').append(html);
  $input.val('');
  const $body = $('#chat-messages');
  $body.scrollTop($body[0].scrollHeight);
}

// =========================================================
// 필터 탭
// =========================================================
function initFilterTabs() {
  $(document).on('click', '.filter-tab', function() {
    const $group = $(this).closest('.filter-tabs');
    $group.find('.filter-tab').removeClass('btn--primary').addClass('btn--ghost');
    $(this).removeClass('btn--ghost').addClass('btn--primary');
  });
}

// =========================================================
// 사이드바 패널 토글
// =========================================================
function initSidebarPanelToggle() {
  $(document).on('click', '.rail-item', function() {
    const section = $(this).data('section');
    const $panel = $('#sidebar-panel');
    const currentSection = window.APP_STATE.activeSidebarItem;

    if (currentSection === section && window.APP_STATE.sidebarPanelOpen) {
      $panel.addClass('is-closed');
      window.APP_STATE.sidebarPanelOpen = false;
    } else {
      loadSidebarPanel(section);
      $panel.removeClass('is-closed');
      window.APP_STATE.sidebarPanelOpen = true;
      window.APP_STATE.activeSidebarItem = section;
    }

    $('.rail-item').removeClass('is-active');
    $(this).addClass('is-active');
  });
}

function loadSidebarPanel(section) {
  const sectionMap = {
    'workspace': { title: '내공간', icon: 'ri-home-4-line', items: [
      { label: '통합 대시보드', page: 'ws-001', icon: 'ri-dashboard-line' },
      { label: '알림 센터', page: 'ws-003', icon: 'ri-notification-3-line', badge: APP_DATA.currentUser.unreadNotifications },
      { label: '개인 설정', page: 'ws-002', icon: 'ri-settings-4-line' }
    ]},
    'todos': { title: '내할일', icon: 'ri-check-double-line', items: [
      { label: '칸반 보드', page: 'td-001', icon: 'ri-kanban-view' },
      { label: '목록 뷰', page: 'td-002', icon: 'ri-list-check-2' }
    ]},
    'worklogs': { title: '업무일지', icon: 'ri-book-2-line', items: [
      { label: '일지 목록', page: 'dl-001', icon: 'ri-list-unordered' },
      { label: '일지 작성', page: 'dl-002', icon: 'ri-edit-2-line' }
    ]},
    'workstatus': { title: '업무현황', icon: 'ri-bar-chart-box-line', items: [
      { label: '팀/전사 현황판', page: 'ws-010', icon: 'ri-bar-chart-box-line' }
    ]},
    'approval': { title: '전자결재', icon: 'ri-file-check-line', items: [
      { label: '결재함', page: 'ap-001', icon: 'ri-inbox-archive-line', badge: APP_DATA.currentUser.pendingApprovals },
      { label: '기안 작성', page: 'ap-003', icon: 'ri-file-add-line' },
      { label: '감사 로그', page: 'ap-006', icon: 'ri-history-line' }
    ]},
    'project': { title: '프로젝트', icon: 'ri-folder-chart-line', items: [
      { label: '포트폴리오 현황', page: 'pj-001', icon: 'ri-pie-chart-line' }
    ]},
    'org': { title: '조직도', icon: 'ri-organization-chart', items: [
      { label: '전사 트리 뷰', page: 'oc-001', icon: 'ri-organization-chart' }
    ]},
    'messenger': { title: '메신저', icon: 'ri-chat-1-line', items: [
      { label: '채팅 목록', page: 'ms-001', icon: 'ri-message-2-line', badge: APP_DATA.currentUser.unreadMessages }
    ]},
    'calendar': { title: '캘린더', icon: 'ri-calendar-line', items: [
      { label: '월간/주간 뷰', page: 'ca-001', icon: 'ri-calendar-2-line' }
    ]},
    'drive': { title: '드라이브', icon: 'ri-drive-line', items: [
      { label: '파일 탐색기', page: 'dr-001', icon: 'ri-folder-open-line' }
    ]},
    'contract': { title: '계약내역', icon: 'ri-contract-line', items: [
      { label: '계약 목록', page: 'ct-001', icon: 'ri-file-list-3-line' }
    ]},
    'management': { title: '경영지원', icon: 'ri-line-chart-line', items: [
      { label: '경영 대시보드', page: 'mg-001', icon: 'ri-bar-chart-grouped-line' }
    ]},
    'issues': { title: '이슈트래커', icon: 'ri-bug-line', items: [
      { label: '이슈 목록', page: 'er-001', icon: 'ri-list-check-3' }
    ]},
    'video': { title: '화상회의', icon: 'ri-video-line', items: [
      { label: '회의 목록', page: 'vc-001', icon: 'ri-vidicon-line' }
    ]},
    'board': { title: '게시판', icon: 'ri-clipboard-line', items: [
      { label: '게시판 허브', page: 'bb-001', icon: 'ri-layout-grid-line' }
    ]}
  };

  const config = sectionMap[section];
  if (!config) return;

  $('#sidebar-panel-header-title').text(config.title);
  $('#sidebar-panel-header-icon').attr('class', `ri ${config.icon}`);

  const items = config.items.map(item => `
    <button class="panel-nav-item ${window.APP_STATE.currentPage === item.page ? 'is-active' : ''}" data-page="${item.page}">
      <i class="ri ${item.icon}"></i>
      <span>${item.label}</span>
      ${item.badge ? `<span class="rail-item__badge" style="position:static; margin-left:auto;">${item.badge}</span>` : ''}
    </button>
  `).join('');

  $('#sidebar-panel-nav').html(items);
}

// =========================================================
// 패널 내비게이션 아이템 클릭
// =========================================================
function initPanelNavClick() {
  $(document).on('click', '.panel-nav-item', function() {
    const page = $(this).data('page');
    if (page) window.navigateTo(page);
    $('.panel-nav-item').removeClass('is-active');
    $(this).addClass('is-active');
  });
}

// =========================================================
// 결재 상세 화면에서 직접 처리
// =========================================================
function initApprovalActions() {
  $(document).on('click', '#btn-approve-detail', function() {
    showApprovalModal('approve', APP_DATA.approvalDetail.id, APP_DATA.approvalDetail.title);
  });

  $(document).on('click', '#btn-reject-detail', function() {
    showApprovalModal('reject', APP_DATA.approvalDetail.id, APP_DATA.approvalDetail.title);
  });
}

// =========================================================
// Driver.js 가이드 투어 — 고객 시연용
// =========================================================
function startTour() {
  const driver = window.driver.js.driver;

  const tour = driver({
    showProgress: true,
    progressText: '{{current}} / {{total}}',
    prevBtnText: '이전',
    nextBtnText: '다음',
    doneBtnText: '완료',
    steps: [
      // 1. 대시보드
      {
        element: '[data-page="ws-001"]',
        popover: {
          title: '통합 대시보드',
          description: '로그인 후 가장 먼저 보이는 화면입니다. 결재 대기, 오늘 일정, 프로젝트 현황 등 업무에 필요한 정보를 한눈에 파악할 수 있습니다.',
          side: 'top'
        },
        onHighlightStarted: () => window.navigateTo('ws-001')
      },
      {
        element: '#kpi-cards',
        popover: {
          title: '핵심 업무 지표',
          description: '결재 대기 건수, 오늘 일정, 프로젝트 진행률, 만료 임박 계약을 실시간으로 확인할 수 있습니다.',
          side: 'bottom'
        }
      },
      {
        element: '#approval-queue-card',
        popover: {
          title: '결재 대기',
          description: '처리가 필요한 결재 문서가 긴급도 순으로 표시됩니다. 클릭 한 번으로 바로 결재 처리할 수 있습니다.',
          side: 'right'
        }
      },
      // 2. 전자결재 결재함
      {
        element: '.rail-item[data-section="approval"]',
        popover: {
          title: '전자결재',
          description: '수신/발신 결재함을 통해 모든 결재 업무를 처리합니다. 결재 대기 건수가 실시간으로 표시됩니다.',
          side: 'right'
        },
        onNextClick: (element, step, options) => {
          window.navigateTo('ap-001');
          setTimeout(() => { options.driver.moveNext(); }, 400);
        }
      },
      {
        element: '#approval-filter-tabs',
        popover: {
          title: '결재 상태별 필터',
          description: '전체/대기/승인/반려로 필터링하여 원하는 문서만 빠르게 찾을 수 있습니다.',
          side: 'bottom'
        }
      },
      {
        element: '#approval-table',
        popover: {
          title: '결재 목록 테이블',
          description: '문서를 클릭하면 오른쪽에 상세 내용과 결재선이 즉시 표시됩니다. 목록을 이탈하지 않고 결재 처리까지 완료할 수 있습니다.',
          side: 'top'
        }
      },
      // 3. 내할일 칸반
      {
        element: '.rail-item[data-section="todos"]',
        popover: {
          title: '내할일 — 칸반 보드',
          description: '업무를 칸반 방식으로 시각적으로 관리합니다. 드래그앤드롭으로 상태를 쉽게 변경할 수 있습니다.',
          side: 'right'
        },
        onNextClick: (element, step, options) => {
          window.navigateTo('td-001');
          setTimeout(() => { options.driver.moveNext(); }, 400);
        }
      },
      {
        element: '#kanban-board',
        popover: {
          title: '칸반 보드',
          description: '할일/진행 중/검토/완료 4단계로 업무를 관리합니다. 카드를 드래그하여 상태를 변경하고, + 버튼으로 새 태스크를 추가하세요.',
          side: 'top'
        }
      },
      // 4. 프로젝트 포트폴리오
      {
        element: '.rail-item[data-section="project"]',
        popover: {
          title: '프로젝트 포트폴리오',
          description: '진행 중인 모든 프로젝트의 진행률과 위험도를 한눈에 파악할 수 있습니다.',
          side: 'right'
        },
        onNextClick: (element, step, options) => {
          window.navigateTo('pj-001');
          setTimeout(() => { options.driver.moveNext(); }, 400);
        }
      },
      {
        element: '#project-grid',
        popover: {
          title: '프로젝트 카드 뷰',
          description: '각 프로젝트의 진행률 바, 위험 신호, PM, 팀원 현황을 카드 형태로 확인할 수 있습니다. 빨간색 위험 신호는 즉시 주의가 필요한 프로젝트입니다.',
          side: 'top'
        }
      },
      // 5. 조직도
      {
        element: '.rail-item[data-section="org"]',
        popover: {
          title: '조직도',
          description: '전사 구성원을 트리 구조로 시각화합니다. 구성원 카드 호버 시 현재 프로젝트, 할일 완료율, 오늘 일정을 확인할 수 있습니다.',
          side: 'right'
        },
        onNextClick: (element, step, options) => {
          window.navigateTo('oc-001');
          setTimeout(() => { options.driver.moveNext(); }, 400);
        }
      },
      {
        element: '#org-tree',
        popover: {
          title: '조직 트리',
          description: '구성원 카드를 클릭하면 상세 프로필, 담당 프로젝트, 연락처를 바로 확인할 수 있습니다.',
          side: 'top'
        }
      },
      // 6. 경영 대시보드
      {
        element: '.rail-item[data-section="management"]',
        popover: {
          title: '경영지원 대시보드',
          description: '경영진을 위한 전사 KPI와 재무 현황을 실시간으로 제공합니다. 권한에 따라 조회 범위가 제한됩니다.',
          side: 'right'
        },
        onNextClick: (element, step, options) => {
          window.navigateTo('mg-001');
          setTimeout(() => { options.driver.moveNext(); }, 400);
        }
      },
      {
        element: '#mgmt-kpi-cards',
        popover: {
          title: '경영 핵심 지표',
          description: '매출, 신규 계약, 임직원 수, 프로젝트 수익률을 전분기 대비 트렌드와 함께 확인할 수 있습니다.',
          side: 'bottom'
        }
      },
      // 7. 마무리
      {
        element: '#topbar-search',
        popover: {
          title: '전역 검색 (Ctrl+K)',
          description: '어디서든 Ctrl+K를 누르면 커맨드 팔레트가 열립니다. 화면 이동, 문서 검색, 빠른 액션을 단 몇 번의 키 입력으로 실행할 수 있습니다.',
          side: 'bottom'
        }
      },
      {
        element: '#btn-tour',
        popover: {
          title: '시연을 마칩니다',
          description: '이상으로 IT 인트라넷 통합 플랫폼 주요 기능을 살펴보았습니다. 궁금한 점이 있으시면 언제든지 말씀해 주세요.',
          side: 'bottom'
        }
      }
    ]
  });

  tour.drive();
}

// =========================================================
// 초기화 진입점 (app.js에서 호출)
// =========================================================
function initInteractions() {
  initKanban();
  initTableSelection();
  initTableRowClick();
  initInlineEdit();
  initMessenger();
  initFilterTabs();
  initSidebarPanelToggle();
  initPanelNavClick();
  initApprovalActions();

  // 사이드 패널 닫기 버튼
  $(document).on('click', '#btn-close-side-panel', closeSidePanel);

  // 투어 시작 버튼
  $(document).on('click', '#btn-tour', startTour);

  // 결재 대기 카드 클릭 → 결재 상세
  $(document).on('click', '.approval-item', function() {
    window.navigateTo('ap-002');
  });

  // 달력 셀 클릭
  $(document).on('click', '.calendar-cell', function() {
    const date = $(this).data('date');
    if (date) toast(`${date} 일정을 확인합니다.`, 'success');
  });

  // 드라이브 파일/폴더 클릭
  $(document).on('click', '.file-card', function() {
    const name = $(this).find('.file-card__name').text().trim();
    const type = $(this).data('type');
    if (type === 'folder') {
      toast(`"${name}" 폴더로 이동했습니다.`, 'success');
    } else {
      toast(`"${name}" 파일을 열었습니다.`, 'success');
    }
  });

  // 화상회의 입장 버튼
  $(document).on('click', '.btn-join-meeting', function() {
    toast('화상회의 대기실에 입장합니다...', 'success');
  });

  // 회의 예약 버튼
  $(document).on('click', '#btn-new-meeting', function() {
    toast('새 회의 예약 기능은 실제 구현 시 모달로 처리됩니다.', 'success');
  });

  // 게시판 항목 클릭
  $(document).on('click', '.board-card', function() {
    const name = $(this).find('.board-card__name').text().trim();
    toast(`"${name}" 게시판으로 이동합니다.`, 'success');
  });

  // 조직도 카드 클릭
  $(document).on('click', '.org-node__card', function() {
    const name = $(this).find('.org-node__name').text().trim();
    if (name && name !== '㈜테크코프') {
      window.navigateTo('oc-002');
    }
  });

  // 이슈 행 클릭
  $(document).on('click', '.issue-row', function() {
    const title = $(this).find('td:nth-child(2)').text().trim();
    toast(`이슈 상세 보기: ${title}`, 'success');
  });
}
