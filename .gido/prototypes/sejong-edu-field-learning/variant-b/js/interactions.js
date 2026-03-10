/* interactions.js - All UI interactions */
'use strict';

const Interactions = {

  /* ===== Tabulator instances ===== */
  tables: {},

  /* ===== Initialize all interactions ===== */
  init() {
    this.initTippy();
    this.initTopbarModuleTabs();
    this.initDetailPanelTabs();
    this.initBulkActions();
    this.initChatbot();
    this.initKeyboardShortcuts();
    this.initDropdowns();
  },

  /* ===== Tippy tooltips ===== */
  initTippy() {
    tippy('[data-tippy-content]', {
      theme: 'dark-slate',
      placement: 'top',
      arrow: true,
      delay: [200, 0]
    });
  },

  reinitTippy() {
    tippy('[data-tippy-content]:not([data-tippy-initialized])', {
      theme: 'dark-slate',
      placement: 'top',
      arrow: true,
      delay: [200, 0]
    });
  },

  /* ===== Top bar module tab switching ===== */
  initTopbarModuleTabs() {
    $(document).on('click', '.topbar-module-btn', function() {
      const page = $(this).data('page');
      Interactions.navigateTo(page);
    });
  },

  navigateTo(pageId) {
    // Update active tab
    $('.topbar-module-btn').removeClass('active');
    $(`.topbar-module-btn[data-page="${pageId}"]`).addClass('active');

    // Switch page section
    $('.page-section').removeClass('active');
    $(`#page-${pageId}`).addClass('active');

    // Render page content if needed
    Interactions.onPageActivate(pageId);
  },

  onPageActivate(pageId) {
    switch (pageId) {
      case 'ops-dash': PageRenderers.renderOpsDash();     break;
      case 'aft':      PageRenderers.renderAftList();     break;
      case 'tr':       PageRenderers.renderTrKanban();    break;
      case 'eq':       PageRenderers.renderEqStock();     break;
      case 'care':     PageRenderers.renderCareCalendar();break;
      case 'admin':    PageRenderers.renderAdminUser();   break;
    }
  },

  /* ===== Module sub-tab switching ===== */
  initDetailPanelTabs() {
    $(document).on('click', '.tab-btn[data-tab]', function() {
      const tab = $(this).data('tab');
      const container = $(this).closest('.page-section, .detail-panel');
      container.find('.tab-btn').removeClass('active').attr('aria-selected', 'false');
      $(this).addClass('active').attr('aria-selected', 'true');
      container.find('.tab-content').removeClass('active');
      container.find(`[data-tab-content="${tab}"]`).addClass('active');
    });

    // Module tab bar sub-tabs
    $(document).on('click', '.module-tab-btn[data-subtab]', function() {
      const subtab = $(this).data('subtab');
      const page = $(this).closest('.page-section');
      page.find('.module-tab-btn').removeClass('active');
      $(this).addClass('active');
      page.find('.subtab-content').removeClass('active');
      page.find(`[data-subtab-content="${subtab}"]`).addClass('active');
    });
  },

  /* ===== Bulk action bar ===== */
  initBulkActions() {
    $(document).on('change', '.master-checkbox', function() {
      Interactions.updateBulkBar();
    });

    $(document).on('change', '.select-all-checkbox', function() {
      const checked = $(this).is(':checked');
      $('.master-checkbox').prop('checked', checked);
      Interactions.updateBulkBar();
    });
  },

  updateBulkBar() {
    const count = $('.master-checkbox:checked').length;
    const bar = $('.bulk-action-bar');
    if (count > 0) {
      bar.addClass('visible');
      bar.find('.bulk-count').text(`${count}건 선택됨`);
    } else {
      bar.removeClass('visible');
    }
  },

  /* ===== Chatbot FAB ===== */
  initChatbot() {
    $('#chatbot-fab').on('click', function() {
      $('#chatbot-panel').toggleClass('open');
    });

    $(document).on('click', '#chatbot-close', function() {
      $('#chatbot-panel').removeClass('open');
    });

    $(document).on('keydown', '#chatbot-input', function(e) {
      if (e.key === 'Enter') {
        const msg = $(this).val().trim();
        if (!msg) return;
        Interactions.chatbotSend(msg);
        $(this).val('');
      }
    });

    $(document).on('click', '#chatbot-send-btn', function() {
      const msg = $('#chatbot-input').val().trim();
      if (!msg) return;
      Interactions.chatbotSend(msg);
      $('#chatbot-input').val('');
    });
  },

  chatbotSend(msg) {
    const msgs = $('#chatbot-messages');
    msgs.append(`<div class="chatbot-msg user">${msg}</div>`);

    setTimeout(() => {
      const replies = [
        '현재 대기 건수는 23건입니다.',
        '방과후 강사 심사 화면으로 이동하시겠습니까?',
        '이번 주 마감 임박 항목은 7건입니다.',
        '교구 재고 현황을 확인해 드리겠습니다.',
        '도움이 필요하시면 언제든 질문해 주세요.'
      ];
      const reply = replies[Math.floor(Math.random() * replies.length)];
      msgs.append(`<div class="chatbot-msg bot">${reply}</div>`);
      msgs.scrollTop(msgs[0].scrollHeight);
    }, 600);

    msgs.scrollTop(msgs[0].scrollHeight);
  },

  /* ===== Keyboard shortcuts ===== */
  initKeyboardShortcuts() {
    let activeRowIdx = -1;

    $(document).on('keydown', function(e) {
      // Esc: close detail panel / modal
      if (e.key === 'Escape') {
        if ($('#kanban-modal').hasClass('open')) {
          $('#kanban-modal').removeClass('open');
          return;
        }
        if ($('#detail-panel').hasClass('open')) {
          $('#detail-panel').removeClass('open');
          $('.master-list-item').removeClass('active');
          return;
        }
        if ($('#chatbot-panel').hasClass('open')) {
          $('#chatbot-panel').removeClass('open');
          return;
        }
        // close dropdown
        $('.dropdown-menu').removeClass('open');
      }

      // Skip if typing in input
      if ($(e.target).is('input, textarea, select')) return;

      const items = $('.master-list-item:visible');
      if (!items.length) return;

      if (e.key === 'j' || e.key === 'ArrowDown') {
        e.preventDefault();
        activeRowIdx = Math.min(activeRowIdx + 1, items.length - 1);
        items.eq(activeRowIdx).trigger('click');
        items.eq(activeRowIdx)[0].scrollIntoView({ block: 'nearest' });
      }

      if (e.key === 'k' || e.key === 'ArrowUp') {
        e.preventDefault();
        activeRowIdx = Math.max(activeRowIdx - 1, 0);
        items.eq(activeRowIdx).trigger('click');
        items.eq(activeRowIdx)[0].scrollIntoView({ block: 'nearest' });
      }

      if (e.key === 'Enter' && activeRowIdx >= 0) {
        e.preventDefault();
        items.eq(activeRowIdx).trigger('click');
      }
    });
  },

  /* ===== Dropdown menus ===== */
  initDropdowns() {
    $(document).on('click', '.dropdown-toggle', function(e) {
      e.stopPropagation();
      const menu = $(this).siblings('.dropdown-menu');
      $('.dropdown-menu').not(menu).removeClass('open');
      menu.toggleClass('open');
    });

    $(document).on('click', function() {
      $('.dropdown-menu').removeClass('open');
    });
  },

  /* ===== Close detail panel ===== */
  closeDetailPanel() {
    $('#detail-panel').removeClass('open');
    $('.master-list-item').removeClass('active');
    $('#detail-panel').html(`
      <div class="detail-panel-empty">
        <i class="ri-file-list-3-line"></i>
        <p>목록에서 항목을 선택하면<br>상세 정보가 표시됩니다</p>
      </div>
    `);
  },

  /* ===== Instructor review actions ===== */
  async handleInstructorAction(action, id) {
    const inst = AppData.instructors.find(i => i.id === id);
    if (!inst) return;

    const actionMap = {
      approve:    { title: '승인하시겠습니까?',    text: `${inst.name} 강사를 승인합니다.`,    icon: 'success', newStatus: 'done' },
      reject:     { title: '반려하시겠습니까?',    text: `${inst.name} 강사를 반려합니다.`,    icon: 'error',   newStatus: 'rejected', danger: true },
      supplement: { title: '보완 요청하시겠습니까?', text: '강사에게 보완 요청 안내를 발송합니다.', icon: 'warning', newStatus: 'active' }
    };

    const cfg = actionMap[action];
    const confirmed = await UIComponents.confirm({
      title: cfg.title, text: cfg.text, icon: cfg.icon,
      confirmText: action === 'approve' ? '승인' : action === 'reject' ? '반려' : '요청',
      danger: cfg.danger
    });

    if (!confirmed) return;

    inst.status = cfg.newStatus;
    const msgMap = {
      approve:    '승인 처리되었습니다.',
      reject:     '반려 처리되었습니다.',
      supplement: '보완 요청이 발송되었습니다.'
    };
    UIComponents.toast('success', msgMap[action]);

    // Re-render list and detail
    PageRenderers.renderAftList();
    UIComponents.renderInstructorDetail(inst);
  },

  /* ===== Kanban Sortable setup ===== */
  initKanban() {
    $('.kanban-cards').each(function() {
      Sortable.create(this, {
        group: 'kanban',
        animation: 150,
        ghostClass: 'sortable-ghost',
        dragClass: 'sortable-drag',
        onEnd(evt) {
          const colTitle = $(evt.to).closest('.kanban-column').find('.kanban-column-title').text();
          UIComponents.toast('success', `카드가 "${colTitle}" 단계로 이동되었습니다.`);
          Interactions.updateKanbanCounts();
        }
      });
    });
  },

  updateKanbanCounts() {
    $('.kanban-column').each(function() {
      const count = $(this).find('.kanban-card').length;
      $(this).find('.kanban-column-count').text(`${count}건`);
    });
  },

  /* ===== Stock gauge render ===== */
  renderStockGauge(eq) {
    const pct = eq.total === 0 ? 0 : Math.round((eq.available / eq.total) * 100);
    let cls = 'ok';
    let cardCls = '';
    if (pct === 0)    { cls = 'out'; cardCls = 'out'; }
    else if (pct <= 30) { cls = 'low'; cardCls = 'low'; }
    return `
      <div class="stock-card ${cardCls}" data-tippy-content="${eq.name}: 총 ${eq.total}${eq.unit}, 대여중 ${eq.rented}${eq.unit}">
        <div class="stock-card-name">
          <i class="${eq.icon}" style="color:var(--color-info)"></i>
          ${eq.name}
          ${pct === 0 ? '<span class="badge badge-rejected" style="font-size:10px">재고없음</span>' :
            pct <= 30 ? '<span class="badge badge-pending" style="font-size:10px">부족</span>' : ''}
        </div>
        <div class="stock-numbers">
          <span class="stock-available">${eq.available}</span>
          <span class="stock-total">/ ${eq.total} ${eq.unit}</span>
        </div>
        <div class="stock-gauge">
          <div class="stock-gauge-bar ${cls}" style="width:${pct}%"></div>
        </div>
        <div class="stock-meta">
          <span>잔여 ${pct}%</span>
          <span>대여중 ${eq.rented}${eq.unit}</span>
        </div>
      </div>
    `;
  },

  /* ===== Calendar Heatmap ===== */
  initCalendar() {
    const cal = AppData.careCalendar;
    const { year, month, blocked, reservations, maxCapacity } = cal;

    // Count days in month
    const firstDay = new Date(year, month - 1, 1).getDay();
    const daysInMonth = new Date(year, month, 0).getDate();
    const today = new Date();
    const todayNum = (today.getFullYear() === year && today.getMonth() + 1 === month)
      ? today.getDate() : -1;

    let html = '';
    ['일', '월', '화', '수', '목', '금', '토'].forEach(d => {
      html += `<div class="cal-day-header">${d}</div>`;
    });

    // Empty cells
    for (let i = 0; i < firstDay; i++) {
      html += '<div class="cal-day empty"></div>';
    }

    for (let d = 1; d <= daysInMonth; d++) {
      const isBlocked = blocked.includes(d);
      const count = reservations[d] || 0;
      let dayCls = '';
      let countTxt = '';

      if (isBlocked) {
        dayCls = 'blocked';
        countTxt = '불가';
      } else if (count === 0) {
        dayCls = '';
        countTxt = '';
      } else if (count >= maxCapacity) {
        dayCls = 'full';
        countTxt = `${count}/${maxCapacity}`;
      } else if (count >= maxCapacity * 0.6) {
        dayCls = 'busy';
        countTxt = `${count}/${maxCapacity}`;
      } else {
        dayCls = 'free';
        countTxt = `${count}/${maxCapacity}`;
      }

      const todayCls = d === todayNum ? ' today' : '';

      html += `
        <div class="cal-day ${dayCls}${todayCls}" data-date="${year}-${String(month).padStart(2,'0')}-${String(d).padStart(2,'0')}" data-day="${d}">
          <span class="cal-day-num">${d}</span>
          ${countTxt ? `<span class="cal-day-count">${countTxt}</span>` : ''}
        </div>
      `;
    }

    $('#care-calendar-grid').html(html);

    // Click handler
    $(document).on('click', '.cal-day:not(.empty):not(.blocked)', function() {
      const day = parseInt($(this).data('day'), 10);
      const dateStr = $(this).data('date');

      $('.cal-day').removeClass('selected');
      $(this).addClass('selected');

      // Show reservations in side panel
      Interactions.renderCareSidePanel(day, dateStr);
    });

    // Date blocker drag
    Interactions.initDateBlocker();
  },

  renderCareSidePanel(day, dateStr) {
    const rsvs = AppData.careReservations[day] || [];
    const side = $('#care-side-panel-content');

    if (!rsvs.length) {
      side.html(`
        <div class="empty-state" style="padding:32px 16px;">
          <i class="ri-calendar-line"></i>
          <p>${dateStr}<br>예약 없음</p>
        </div>
      `);
      return;
    }

    let html = `<div style="padding:12px 16px;border-bottom:1px solid var(--color-border-subtle);font-size:12px;color:var(--color-text-muted);">${dateStr}</div>`;
    rsvs.forEach(r => {
      html += `
        <div style="padding:12px 16px;border-bottom:1px solid var(--color-border-subtle);">
          <div style="font-size:13px;font-weight:500;color:var(--color-text-primary);margin-bottom:4px;">${r.school}</div>
          <div style="font-size:11px;color:var(--color-text-muted);">${r.time} · ${r.count}명 · 담당: ${r.teacher}</div>
        </div>
      `;
    });
    side.html(html);
  },

  initDateBlocker() {
    let dragging = false;
    let startDay = null;

    $(document).on('mousedown', '.cal-day:not(.empty)', function() {
      dragging = true;
      startDay = parseInt($(this).data('day'), 10);
    });

    $(document).on('mouseup', '.cal-day:not(.empty)', async function() {
      if (!dragging) return;
      dragging = false;
      const endDay = parseInt($(this).data('day'), 10);
      const [from, to] = [Math.min(startDay, endDay), Math.max(startDay, endDay)];

      if (from === to) return;

      const confirmed = await UIComponents.confirm({
        title: '불가 기간 설정',
        text: `3월 ${from}일 ~ ${to}일을 불가 기간으로 설정합니다.`,
        icon: 'warning',
        confirmText: '설정'
      });

      if (confirmed) {
        for (let d = from; d <= to; d++) {
          if (!AppData.careCalendar.blocked.includes(d)) {
            AppData.careCalendar.blocked.push(d);
          }
        }
        UIComponents.toast('success', `3월 ${from}~${to}일 불가 기간이 설정되었습니다.`);
        Interactions.initCalendar();
      }
    });
  },

  /* ===== Driver.js Guide Tour ===== */
  startTour() {
    const driver = window.driver ? window.driver.js.driver : null;
    if (!driver) {
      UIComponents.toast('warning', '가이드 투어를 사용할 수 없습니다.');
      return;
    }

    const tour = driver({
      showProgress: true,
      progressText: '{{current}} / {{total}}',
      nextBtnText: '다음',
      prevBtnText: '이전',
      doneBtnText: '완료',
      steps: [
        {
          element: '#global-topbar',
          popover: {
            title: '전체 모듈 탭바',
            description: '상단에서 방과후·현장체험·수학여행 등 모든 모듈로 바로 이동할 수 있습니다.',
            side: 'bottom', align: 'start'
          }
        },
        {
          element: '#kpi-bar',
          popover: {
            title: 'KPI 현황',
            description: '전체 대기·처리중·완료·반려 건수를 실시간으로 확인합니다.',
            side: 'bottom', align: 'start'
          }
        },
        {
          element: '.ops-module-grid',
          popover: {
            title: '모듈별 요약',
            description: '각 모듈의 현재 처리 현황을 한눈에 볼 수 있습니다. 카드 클릭 시 해당 모듈로 이동합니다.',
            side: 'top', align: 'start'
          }
        },
        {
          element: '.deadline-section',
          popover: {
            title: '마감 임박 항목',
            description: '7일 이내 처리가 필요한 항목을 우선순위로 정렬하여 보여줍니다.',
            side: 'top', align: 'start'
          }
        },
        {
          element: '#chatbot-fab',
          popover: {
            title: 'AI 도우미',
            description: '궁금한 사항을 자연어로 질문하세요. 현황 조회 및 화면 이동을 도와드립니다.',
            side: 'top', align: 'end'
          }
        }
      ]
    });

    tour.drive();
  }
};
