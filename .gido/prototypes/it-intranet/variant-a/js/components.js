/**
 * IT 인트라넷 통합 플랫폼 - 공통 컴포넌트
 * jQuery 기반 공통 UI 컴포넌트 및 초기화 함수
 */

'use strict';

// =========================================================
// 전역 상태
// =========================================================
window.APP_STATE = {
  currentPage: 'ws-001',
  sidebarPanelOpen: false,
  activeSidebarItem: 'workspace',
  sidePanelOpen: false,
  selectedRows: [],
  notyf: null,
  tippy: null
};

// =========================================================
// Notyf 초기화
// =========================================================
function initNotyf() {
  window.APP_STATE.notyf = new Notyf({
    duration: 3000,
    position: { x: 'right', y: 'bottom' },
    types: [
      {
        type: 'success',
        background: 'var(--color-success)',
        icon: { className: 'ri ri-checkbox-circle-line', tagName: 'i' }
      },
      {
        type: 'error',
        background: 'var(--color-error)',
        icon: { className: 'ri ri-error-warning-line', tagName: 'i' }
      },
      {
        type: 'warning',
        background: 'var(--color-warning)',
        dismissible: true,
        duration: 5000,
        icon: { className: 'ri ri-alert-line', tagName: 'i' }
      }
    ]
  });
}

function toast(msg, type = 'success') {
  if (!window.APP_STATE.notyf) return;
  window.APP_STATE.notyf[type](msg);
}

// =========================================================
// Tippy 초기화 (툴팁)
// =========================================================
function initTippy() {
  if (typeof tippy === 'undefined') return;
  tippy('[data-tippy-content]', {
    placement: 'top',
    arrow: true,
    delay: [200, 0]
  });
}

// =========================================================
// 커맨드 팔레트 (Ctrl+K)
// =========================================================
function initCommandPalette() {
  const $overlay = $('#cmd-overlay');
  const $input = $('#cmd-input');
  const $results = $('#cmd-results');

  const allCommands = [
    { icon: 'ri-dashboard-line', title: '내공간 대시보드', sub: 'WS-001', page: 'ws-001', category: '화면이동' },
    { icon: 'ri-kanban-view', title: '내할일 — 칸반 보드', sub: 'TD-001', page: 'td-001', category: '화면이동' },
    { icon: 'ri-list-check-2', title: '내할일 — 목록 뷰', sub: 'TD-002', page: 'td-002', category: '화면이동' },
    { icon: 'ri-book-2-line', title: '업무일지', sub: 'DL-001', page: 'dl-001', category: '화면이동' },
    { icon: 'ri-bar-chart-box-line', title: '업무현황', sub: 'WS-010', page: 'ws-010', category: '화면이동' },
    { icon: 'ri-file-check-line', title: '전자결재 결재함', sub: 'AP-001', page: 'ap-001', category: '화면이동' },
    { icon: 'ri-folder-chart-line', title: '프로젝트 포트폴리오', sub: 'PJ-001', page: 'pj-001', category: '화면이동' },
    { icon: 'ri-organization-chart', title: '조직도', sub: 'OC-001', page: 'oc-001', category: '화면이동' },
    { icon: 'ri-chat-1-line', title: '메신저', sub: 'MS-001', page: 'ms-001', category: '화면이동' },
    { icon: 'ri-calendar-line', title: '캘린더', sub: 'CA-001', page: 'ca-001', category: '화면이동' },
    { icon: 'ri-drive-line', title: '드라이브', sub: 'DR-001', page: 'dr-001', category: '화면이동' },
    { icon: 'ri-contract-line', title: '계약내역', sub: 'CT-001', page: 'ct-001', category: '화면이동' },
    { icon: 'ri-line-chart-line', title: '경영 대시보드', sub: 'MG-001', page: 'mg-001', category: '화면이동' },
    { icon: 'ri-bug-line', title: '이슈트래커', sub: 'ER-001', page: 'er-001', category: '화면이동' },
    { icon: 'ri-video-line', title: '화상회의', sub: 'VC-001', page: 'vc-001', category: '화면이동' },
    { icon: 'ri-clipboard-line', title: '게시판', sub: 'BB-001', page: 'bb-001', category: '화면이동' },
    { icon: 'ri-notification-3-line', title: '알림 센터', sub: 'WS-003', page: 'ws-003', category: '화면이동' },
    { icon: 'ri-settings-4-line', title: '개인 설정', sub: 'WS-002', page: 'ws-002', category: '화면이동' },
    { icon: 'ri-file-add-line', title: '결재 기안 작성', sub: '새 문서 작성', page: 'ap-003', category: '빠른 액션' },
    { icon: 'ri-add-circle-line', title: '할일 추가', sub: '새 태스크 생성', page: 'td-001', category: '빠른 액션' },
    { icon: 'ri-edit-2-line', title: '업무일지 작성', sub: '오늘 업무일지', page: 'dl-002', category: '빠른 액션' }
  ];

  let fuse = null;
  if (window.Fuse) {
    fuse = new Fuse(allCommands, {
      keys: ['title', 'sub', 'category'],
      threshold: 0.4,
      includeScore: true
    });
  }

  function renderResults(commands) {
    const grouped = {};
    commands.forEach(cmd => {
      if (!grouped[cmd.category]) grouped[cmd.category] = [];
      grouped[cmd.category].push(cmd);
    });

    let html = '';
    Object.entries(grouped).forEach(([cat, items]) => {
      html += `<div class="cmd-result-group__label">${cat}</div>`;
      items.forEach((item, idx) => {
        html += `
          <div class="cmd-result-item" data-page="${item.page}" tabindex="0">
            <i class="${item.icon}"></i>
            <span class="cmd-result-item__title">${item.title}</span>
            <span class="cmd-result-item__sub">${item.sub}</span>
          </div>
        `;
      });
    });
    $results.html(html);
  }

  function openPalette() {
    $overlay.addClass('is-open');
    $input.val('').focus();
    renderResults(allCommands.slice(0, 12));
  }

  function closePalette() {
    $overlay.removeClass('is-open');
    $input.val('');
  }

  // Ctrl+K 단축키
  $(document).on('keydown', function(e) {
    if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
      e.preventDefault();
      if ($overlay.hasClass('is-open')) {
        closePalette();
      } else {
        openPalette();
      }
    }
    if (e.key === 'Escape') {
      closePalette();
    }
  });

  $('#topbar-search').on('click', openPalette);

  $input.on('input', function() {
    const query = $(this).val().trim();
    if (!query) {
      renderResults(allCommands.slice(0, 12));
      return;
    }
    if (fuse) {
      const results = fuse.search(query).map(r => r.item);
      renderResults(results.length ? results : allCommands.slice(0, 5));
    } else {
      const filtered = allCommands.filter(c =>
        c.title.includes(query) || c.sub.includes(query) || c.category.includes(query)
      );
      renderResults(filtered.length ? filtered : allCommands.slice(0, 5));
    }
  });

  $overlay.on('click', function(e) {
    if ($(e.target).is($overlay)) closePalette();
  });

  $(document).on('click', '.cmd-result-item', function() {
    const page = $(this).data('page');
    closePalette();
    if (page) window.navigateTo(page);
  });
}

// =========================================================
// 사이드 패널 (상세 패널)
// =========================================================
function openSidePanel(title, content) {
  $('#side-panel-title').text(title);
  $('#side-panel-body').html(content);
  $('#side-panel').removeClass('is-hidden');
  window.APP_STATE.sidePanelOpen = true;
}

function closeSidePanel() {
  $('#side-panel').addClass('is-hidden');
  window.APP_STATE.sidePanelOpen = false;
}

// =========================================================
// 승인/반려 모달 (SweetAlert2)
// =========================================================
function showApprovalModal(action, docId, docTitle) {
  const isApprove = action === 'approve';
  Swal.fire({
    title: isApprove ? '결재 승인' : '결재 반려',
    html: `
      <div style="text-align:left; margin-bottom: 12px;">
        <div style="font-size:13px; color: var(--color-text-secondary); margin-bottom: 8px;">문서: ${docTitle}</div>
        <div style="font-size:13px; color: var(--color-text-secondary); margin-bottom: 16px;">문서번호: ${docId}</div>
        ${!isApprove ? `
        <div style="margin-top: 12px;">
          <label style="display:block; font-size:13px; font-weight:500; margin-bottom: 6px;">반려 사유 <span style="color:var(--color-error)">*</span></label>
          <textarea id="reject-reason" rows="3" style="width:100%; padding:8px; border:1px solid var(--color-border); border-radius:6px; font-size:13px; resize:none; outline:none; font-family: inherit;" placeholder="반려 사유를 입력해주세요"></textarea>
        </div>
        ` : `
        <div style="background:var(--color-success-bg); padding:10px 12px; border-radius:6px; font-size:13px; color:var(--color-success);">
          <i class="ri-checkbox-circle-line"></i> 이 문서를 최종 승인합니다.
        </div>
        `}
      </div>
    `,
    icon: isApprove ? 'question' : 'warning',
    showCancelButton: true,
    confirmButtonText: isApprove ? '<i class="ri-check-line"></i> 승인 처리' : '<i class="ri-close-line"></i> 반려 처리',
    cancelButtonText: '취소',
    confirmButtonColor: isApprove ? 'var(--color-success)' : 'var(--color-error)',
    focusCancel: !isApprove,
    preConfirm: () => {
      if (!isApprove) {
        const reason = document.getElementById('reject-reason').value.trim();
        if (!reason) {
          Swal.showValidationMessage('반려 사유를 입력해주세요');
          return false;
        }
        return { reason };
      }
      return true;
    }
  }).then((result) => {
    if (result.isConfirmed) {
      toast(isApprove ? '결재가 승인처리되었습니다.' : '문서가 반려처리되었습니다.', isApprove ? 'success' : 'error');
      setTimeout(() => window.navigateTo('ap-001'), 600);
    }
  });
}

// =========================================================
// 드롭다운 (프로필 메뉴)
// =========================================================
function initDropdowns() {
  $(document).on('click', '.dropdown-trigger', function(e) {
    e.stopPropagation();
    const $menu = $(this).siblings('.dropdown-menu');
    const wasOpen = $menu.hasClass('is-open');
    $('.dropdown-menu').removeClass('is-open');
    if (!wasOpen) $menu.addClass('is-open');
  });

  $(document).on('click', function() {
    $('.dropdown-menu').removeClass('is-open');
  });
}

// =========================================================
// 다크모드 토글 버튼 연동
// =========================================================
function initDarkModeToggle() {
  $(document).on('click', '#btn-dark-mode', function() {
    if (window.FDE && window.FDE.darkMode) {
      window.FDE.darkMode.toggle();
      updateDarkModeIcon();
    }
  });
}

function updateDarkModeIcon() {
  const isDark = document.documentElement.classList.contains('dark');
  $('#btn-dark-mode i').attr('class', isDark ? 'ri ri-sun-line' : 'ri ri-moon-line');
}

// =========================================================
// 스켈레톤 → 실제 콘텐츠 교체 시뮬레이션
// =========================================================
function simulateLoading($container, renderFn, delay = 600) {
  $container.find('.skeleton-row').show();
  setTimeout(() => {
    $container.find('.skeleton-row').hide();
    renderFn();
  }, delay);
}

// =========================================================
// 배지 색상 유틸리티
// =========================================================
function statusBadge(status) {
  const map = {
    'pending': ['badge--warning', '결재 중'],
    'approved': ['badge--success', '승인'],
    'rejected': ['badge--error', '반려'],
    'draft': ['badge', '임시저장'],
    'submitted': ['badge--info', '제출됨'],
    'active': ['badge--success', '진행 중'],
    'planning': ['badge--info', '계획'],
    'completed': ['badge', '완료'],
    'expiring': ['badge--error', '만료임박'],
    'open': ['badge--warning', '열림'],
    'in_progress': ['badge--info', '진행 중'],
    'resolved': ['badge--success', '해결됨'],
    'scheduled': ['badge--info', '예정'],
    'today': ['badge--warning', '오늘'],
    'ended': ['badge', '종료']
  };
  const [cls, label] = map[status] || ['badge', status];
  return `<span class="badge ${cls}">${label}</span>`;
}

function priorityBadge(priority) {
  const map = {
    'critical': ['badge--error', '긴급'],
    'high': ['badge--error', '높음'],
    'medium': ['badge--warning', '보통'],
    'low': ['badge', '낮음']
  };
  const [cls, label] = map[priority] || ['badge', priority];
  return `<span class="badge ${cls}">${label}</span>`;
}

function workStatusBadge(status) {
  const map = {
    'working': ['badge--success', '업무 중'],
    'meeting': ['badge--info', '회의 중'],
    'remote': ['badge--warning', '재택'],
    'vacation': ['badge', '휴가'],
    'leave': ['badge', '외출']
  };
  const [cls, label] = map[status] || ['badge', status];
  return `<span class="badge ${cls}">${label}</span>`;
}

// =========================================================
// 날짜 유틸리티 (dayjs)
// =========================================================
function formatDate(dateStr) {
  if (!dateStr) return '-';
  return dayjs(dateStr).format('YYYY.MM.DD');
}

function relativeDate(dateStr) {
  if (!dateStr) return '-';
  return dayjs(dateStr).fromNow();
}

function daysLeft(endDateStr) {
  if (!endDateStr) return 0;
  return dayjs(endDateStr).diff(dayjs(), 'day');
}
