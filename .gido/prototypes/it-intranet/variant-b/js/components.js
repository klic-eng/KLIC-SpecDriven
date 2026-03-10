/**
 * IT 인트라넷 통합 플랫폼 - Variant B
 * 공통 컴포넌트 (모달, 토스트, 드롭다운, 툴팁)
 */

'use strict';

const Components = {

  notyf: null,

  // =========================================================
  // 초기화
  // =========================================================
  init() {
    this.notyf = new Notyf({
      duration: 3200,
      position: { x: 'right', y: 'bottom' },
      types: [
        { type: 'success', background: '#059669', icon: { className: 'ri-check-line', tagName: 'i', color: '#fff' } },
        { type: 'error',   background: '#DC2626', icon: { className: 'ri-close-line', tagName: 'i', color: '#fff' } },
        { type: 'info',    background: '#2563EB', icon: { className: 'ri-information-line', tagName: 'i', color: '#fff' } },
        { type: 'warning', background: '#D97706', icon: { className: 'ri-alert-line', tagName: 'i', color: '#fff' } }
      ]
    });
    this.initDropdowns();
    this.initSidePanels();
  },

  // =========================================================
  // 토스트
  // =========================================================
  toast: {
    success(msg) { Components.notyf && Components.notyf.success(msg); },
    error(msg)   { Components.notyf && Components.notyf.error(msg); },
    info(msg) {
      Components.notyf && Components.notyf.open({ type: 'info', message: msg });
    },
    warning(msg) {
      Components.notyf && Components.notyf.open({ type: 'warning', message: msg });
    }
  },

  // =========================================================
  // SweetAlert2 모달
  // =========================================================
  modal: {
    confirm(opts) {
      return Swal.fire({
        title: opts.title || '확인',
        html: opts.html || opts.text || '',
        icon: opts.icon || 'question',
        showCancelButton: true,
        confirmButtonText: opts.confirmText || '확인',
        cancelButtonText: opts.cancelText || '취소',
        confirmButtonColor: opts.danger ? '#DC2626' : '#1E3A5F',
        cancelButtonColor: '#6B7280',
        reverseButtons: true,
        customClass: {
          popup: 'fde-swal-popup',
          confirmButton: 'fde-swal-confirm',
          cancelButton: 'fde-swal-cancel'
        }
      });
    },

    alert(opts) {
      return Swal.fire({
        title: opts.title || '알림',
        html: opts.html || opts.text || '',
        icon: opts.icon || 'info',
        confirmButtonText: opts.confirmText || '확인',
        confirmButtonColor: '#1E3A5F',
        customClass: { popup: 'fde-swal-popup' }
      });
    },

    approvalAction(docTitle, action) {
      const isApprove = action === 'approve';
      return Swal.fire({
        title: isApprove ? '결재 승인' : '결재 반려',
        html: `
          <div style="text-align:left;font-size:13px;">
            <div style="background:#F8FAFC;padding:10px 14px;border-radius:8px;margin-bottom:14px;border:1px solid #E2E8F0;">
              <strong style="font-size:12px;color:#64748B;">문서</strong><br>
              <span style="color:#1E293B;font-weight:600;">${docTitle}</span>
            </div>
            ${isApprove ? '' : `
            <label style="display:block;font-weight:600;color:#374151;margin-bottom:6px;">반려 사유 <span style="color:#DC2626;">*</span></label>
            <textarea id="swal-reason" style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;resize:vertical;min-height:80px;outline:none;" placeholder="반려 사유를 입력하세요"></textarea>
            `}
          </div>`,
        icon: isApprove ? 'success' : 'warning',
        showCancelButton: true,
        confirmButtonText: isApprove ? '<i class="ri-check-line"></i> 승인하기' : '<i class="ri-close-line"></i> 반려하기',
        cancelButtonText: '취소',
        confirmButtonColor: isApprove ? '#059669' : '#DC2626',
        cancelButtonColor: '#6B7280',
        reverseButtons: true,
        preConfirm: () => {
          if (!isApprove) {
            const reason = document.getElementById('swal-reason').value.trim();
            if (!reason) {
              Swal.showValidationMessage('반려 사유를 입력해주세요');
              return false;
            }
            return { reason };
          }
          return {};
        }
      });
    }
  },

  // =========================================================
  // 드롭다운
  // =========================================================
  initDropdowns() {
    $(document).on('click', '[data-dropdown]', function(e) {
      e.stopPropagation();
      const targetId = $(this).data('dropdown');
      const $menu = $('#' + targetId);
      const isOpen = $menu.hasClass('open');
      // 다른 드롭다운 모두 닫기
      $('.dropdown-menu.open').not($menu).removeClass('open');
      $menu.toggleClass('open', !isOpen);
    });

    $(document).on('click', function() {
      $('.dropdown-menu.open').removeClass('open');
    });

    $(document).on('click', '.dropdown-menu', function(e) {
      e.stopPropagation();
    });
  },

  // =========================================================
  // 사이드 패널
  // =========================================================
  initSidePanels() {
    $(document).on('click', '[data-panel-open]', function() {
      const panelId = $(this).data('panel-open');
      Components.openPanel(panelId);
    });

    $(document).on('click', '[data-panel-close], .side-panel-overlay', function() {
      Components.closeAllPanels();
    });

    $(document).on('keydown', function(e) {
      if (e.key === 'Escape') Components.closeAllPanels();
    });
  },

  openPanel(panelId) {
    $('#' + panelId).addClass('open');
    $('#panel-overlay').addClass('active');
  },

  closeAllPanels() {
    $('.side-panel').removeClass('open');
    $('.side-panel-overlay').removeClass('active');
  },

  // =========================================================
  // 배지 HTML 생성
  // =========================================================
  badge: {
    status(status) {
      const map = {
        'pending':     ['badge--warning', '대기중'],
        'approved':    ['badge--success', '승인됨'],
        'rejected':    ['badge--danger',  '반려됨'],
        'in_progress': ['badge--info',    '진행중'],
        'done':        ['badge--success', '완료'],
        'todo':        ['badge--default', '예정'],
        'review':      ['badge--warning', '검토중'],
        'active':      ['badge--success', '진행중'],
        'planning':    ['badge--info',    '기획중'],
        'hold':        ['badge--warning', '보류'],
        'ending':      ['badge--warning', '종료예정'],
        'completed':   ['badge--default', '완료'],
        'draft':       ['badge--default', '초안'],
        'submitted':   ['badge--success', '제출됨'],
        'today':       ['badge--primary', '오늘'],
        'upcoming':    ['badge--info',    '예정'],
        'past':        ['badge--default', '완료'],
        'critical':    ['badge--danger',  'Critical'],
        'high':        ['badge--warning', 'High'],
        'medium':      ['badge--info',    'Medium'],
        'low':         ['badge--default', 'Low']
      };
      const [cls, label] = map[status] || ['badge--default', status];
      return `<span class="badge ${cls}">${label}</span>`;
    },

    priority(p) {
      return this.status(p);
    }
  },

  // =========================================================
  // 탭 초기화
  // =========================================================
  initTabs(containerSelector) {
    $(document).on('click', `${containerSelector} .tab-item`, function() {
      const $tabList = $(this).closest('.tab-list');
      const $container = $tabList.closest('[data-tabs-container]') || $tabList.parent().parent();
      const targetId = $(this).data('tab');

      $tabList.find('.tab-item').removeClass('active');
      $(this).addClass('active');

      $container.find('.tab-panel').removeClass('active');
      $container.find(`#${targetId}`).addClass('active');
    });
  },

  // =========================================================
  // 마스터-디테일 아이템 선택
  // =========================================================
  selectMasterItem($item, containerId) {
    $(`#${containerId} .master-list-item`).removeClass('selected');
    $item.addClass('selected');
  },

  // =========================================================
  // CountUp 숫자 애니메이션
  // =========================================================
  animateCounter(el, endVal, opts = {}) {
    const options = {
      duration: opts.duration || 1.5,
      separator: opts.separator !== undefined ? opts.separator : ',',
      suffix: opts.suffix || '',
      prefix: opts.prefix || '',
      decimal: opts.decimal || '.',
      decimalPlaces: opts.decimalPlaces || 0
    };

    if (window.CountUp) {
      const cu = new CountUp.CountUp(el, endVal, options);
      if (!cu.error) cu.start();
    } else {
      el.textContent = endVal.toLocaleString();
    }
  },

  // =========================================================
  // 날짜 포맷
  // =========================================================
  formatDate(dateStr, format = 'YYYY.MM.DD') {
    if (!dateStr) return '-';
    return dayjs(dateStr).format(format);
  },

  relativeTime(dateStr) {
    if (!dateStr) return '-';
    const d = dayjs(dateStr);
    const now = dayjs();
    const diff = now.diff(d, 'day');
    if (diff === 0) return '오늘';
    if (diff === 1) return '어제';
    if (diff < 7) return `${diff}일 전`;
    return d.format('MM.DD');
  },

  // =========================================================
  // 툴팁 초기화
  // =========================================================
  initTooltips() {
    if (!window.tippy) return;
    tippy('[data-tippy-content]', {
      placement: 'top',
      theme: 'light',
      arrow: true,
      delay: [200, 0],
      animation: 'scale'
    });
  },

  // =========================================================
  // 이니셜 아바타 생성
  // =========================================================
  avatarInitial(name, size = 'sm') {
    const initial = name ? name[0] : '?';
    const colors = ['#2563EB', '#059669', '#7C3AED', '#EA580C', '#0D9488', '#DC2626', '#D97706'];
    const colorIndex = name ? name.charCodeAt(0) % colors.length : 0;
    const color = colors[colorIndex];
    const sizePx = size === 'sm' ? 28 : size === 'md' ? 36 : 44;
    const fontPx = size === 'sm' ? 11 : size === 'md' ? 14 : 17;
    return `<div style="width:${sizePx}px;height:${sizePx}px;border-radius:50%;background:${color};display:inline-flex;align-items:center;justify-content:center;color:#fff;font-size:${fontPx}px;font-weight:700;flex-shrink:0;">${initial}</div>`;
  }
};
