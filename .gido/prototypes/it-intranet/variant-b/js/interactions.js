/**
 * IT 인트라넷 통합 플랫폼 - Variant B
 * 인터랙션 (호버, 클릭, 상태 변경) + 가이드 투어
 */

'use strict';

const Interactions = {

  splitInstance: null,
  kanbanInstances: {},

  // =========================================================
  // 초기화
  // =========================================================
  init() {
    this.initNavigation();
    this.initTopbarActions();
    this.initWidgets();
    this.initKanban();
    this.initApprovalActions();
    this.initMasterDetail();
    this.initChatInteractions();
    this.initCalendar();
    this.initIssueFilters();
    this.initSettingsToggles();
    this.initOrgChart();
  },

  // =========================================================
  // 네비게이션 (SPA 화면 전환)
  // =========================================================
  initNavigation() {
    $(document).on('click', '.nav-item[data-page]', function() {
      const page = $(this).data('page');
      Interactions.navigateTo(page);
    });
  },

  navigateTo(page) {
    // 네비 활성화
    $('.nav-item').removeClass('active');
    $(`.nav-item[data-page="${page}"]`).addClass('active');

    // 화면 전환
    $('.page-section').removeClass('active');
    $(`#page-${page}`).addClass('active');

    // Split.js가 필요한 페이지
    const splitPages = ['approvals', 'worklogs', 'issues', 'contracts', 'org'];
    if (splitPages.includes(page)) {
      Interactions.initSplitPane(page);
    }

    // 페이지별 초기화
    const initMap = {
      'dashboard':     () => App.renderDashboard(),
      'kanban':        () => App.renderKanban(),
      'todos':         () => App.renderTodos(),
      'worklogs':      () => App.renderWorklogs(),
      'status':        () => App.renderTeamStatus(),
      'approvals':     () => App.renderApprovals(),
      'approvals-log': () => App.renderAuditLog(),
      'projects':      () => App.renderProjects(),
      'org':           () => App.renderOrgChart(),
      'chat':          () => App.renderChat(),
      'calendar':      () => App.renderCalendar(),
      'drive':         () => App.renderDrive(),
      'contracts':     () => App.renderContracts(),
      'management':    () => App.renderManagement(),
      'issues':        () => App.renderIssues(),
      'meetings':      () => App.renderMeetings(),
      'boards':        () => App.renderBoards(),
      'settings':      () => App.renderSettings(),
      'notifications': () => App.renderNotifications(),
      'ap-draft':      () => App.renderApDraft()
    };

    if (initMap[page]) initMap[page]();
    Components.initTooltips();
  },

  // =========================================================
  // Split.js 패널 초기화
  // =========================================================
  initSplitPane(page) {
    const $master = $(`#page-${page} .master-pane`);
    const $detail = $(`#page-${page} .detail-pane`);
    if (!$master.length || !$detail.length) return;

    if (this.splitInstance) {
      try { this.splitInstance.destroy(); } catch(e) {}
      this.splitInstance = null;
    }

    if (window.Split) {
      this.splitInstance = Split([
        $master[0],
        $detail[0]
      ], {
        sizes: [38, 62],
        minSize: [220, 300],
        gutterSize: 4,
        cursor: 'col-resize',
        gutter(i, dir) {
          const el = document.createElement('div');
          el.className = 'split-handle';
          return el;
        }
      });
    }
  },

  // =========================================================
  // 탑바 액션
  // =========================================================
  initTopbarActions() {
    // 빠른 결재 버튼
    $(document).on('click', '#btn-quick-approval', function() {
      Interactions.showQuickApprovalPanel();
    });

    // 알림 버튼
    $(document).on('click', '#btn-notifications', function() {
      Interactions.navigateTo('notifications');
    });

    // 할일 추가 버튼
    $(document).on('click', '#btn-add-todo', function() {
      Interactions.showAddTodoModal();
    });

    // 검색
    $(document).on('keydown', '#topbar-search-input', function(e) {
      if (e.key === 'Escape') $(this).blur();
    });

    // Ctrl+K 검색 단축키
    $(document).on('keydown', function(e) {
      if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
        e.preventDefault();
        $('#topbar-search-input').focus().select();
      }
    });

    // 아바타 드롭다운
    $(document).on('click', '#user-avatar-btn', function(e) {
      e.stopPropagation();
      $('#user-dropdown').toggleClass('open');
    });

    $(document).on('click', '#menu-settings', function() {
      Interactions.navigateTo('settings');
      $('#user-dropdown').removeClass('open');
    });

    $(document).on('click', '#menu-logout', function() {
      Components.modal.confirm({
        title: '로그아웃',
        text: '로그아웃 하시겠습니까?',
        icon: 'question',
        confirmText: '로그아웃',
        cancelText: '취소'
      }).then(result => {
        if (result.isConfirmed) {
          Components.toast.success('로그아웃되었습니다.');
        }
      });
    });
  },

  // =========================================================
  // 위젯 최소화/확장
  // =========================================================
  initWidgets() {
    $(document).on('click', '.widget-toggle-btn', function() {
      const $card = $(this).closest('.widget-card');
      const isMin = $card.hasClass('widget-minimized');
      $card.toggleClass('widget-minimized');
      const $icon = $(this).find('i');
      $icon.toggleClass('ri-subtract-line', !isMin);
      $icon.toggleClass('ri-add-line', !isMin);
      if (isMin) {
        $icon.removeClass('ri-add-line').addClass('ri-subtract-line');
      } else {
        $icon.removeClass('ri-subtract-line').addClass('ri-add-line');
      }
    });
  },

  // =========================================================
  // 칸반 보드 초기화
  // =========================================================
  initKanban() {
    const columns = ['kanban-todo', 'kanban-inprogress', 'kanban-review', 'kanban-done'];
    columns.forEach(id => {
      const el = document.getElementById(id);
      if (!el || !window.Sortable) return;

      if (this.kanbanInstances[id]) {
        this.kanbanInstances[id].destroy();
      }

      this.kanbanInstances[id] = Sortable.create(el, {
        group: 'kanban',
        animation: 150,
        ghostClass: 'sortable-ghost',
        chosenClass: 'sortable-chosen',
        dragClass: 'sortable-drag',
        onEnd(evt) {
          const fromCol = $(evt.from).closest('.kanban-column').find('.kanban-column-title').text();
          const toCol = $(evt.to).closest('.kanban-column').find('.kanban-column-title').text();
          if (fromCol !== toCol) {
            Components.toast.success(`카드가 "${toCol}"으로 이동되었습니다.`);
          }
          Interactions.updateKanbanCounts();
        }
      });
    });
  },

  updateKanbanCounts() {
    $('.kanban-column').each(function() {
      const count = $(this).find('.kanban-card').length;
      $(this).find('.kanban-count').text(count);
    });
  },

  // =========================================================
  // 결재 액션
  // =========================================================
  initApprovalActions() {
    // 승인 버튼
    $(document).on('click', '.btn-approve[data-id]', function() {
      const id = $(this).data('id');
      const title = $(this).data('title') || '해당 문서';
      Components.modal.approvalAction(title, 'approve').then(result => {
        if (result.isConfirmed) {
          $(`.approval-row[data-id="${id}"]`).find('.approval-status').html(
            Components.badge.status('approved')
          );
          Components.toast.success('결재 승인 처리되었습니다.');
          // 카운터 감소
          const cnt = parseInt($('#pending-approval-cnt').text()) || 0;
          if (cnt > 0) $('#pending-approval-cnt').text(cnt - 1);
        }
      });
    });

    // 반려 버튼
    $(document).on('click', '.btn-reject[data-id]', function() {
      const id = $(this).data('id');
      const title = $(this).data('title') || '해당 문서';
      Components.modal.approvalAction(title, 'reject').then(result => {
        if (result.isConfirmed) {
          $(`.approval-row[data-id="${id}"]`).find('.approval-status').html(
            Components.badge.status('rejected')
          );
          Components.toast.warning('결재 반려 처리되었습니다.');
        }
      });
    });

    // 결재 행 클릭 → 상세
    $(document).on('click', '.approval-row', function() {
      const id = $(this).data('id');
      const doc = AppData.approvals.find(a => a.id === id);
      if (doc) {
        Components.selectMasterItem($(this), 'page-approvals');
        App.renderApprovalDetail(doc);
      }
    });
  },

  // =========================================================
  // 마스터-디테일 공통 패턴
  // =========================================================
  initMasterDetail() {
    // 업무일지 행 클릭
    $(document).on('click', '.worklog-row', function() {
      const id = $(this).data('id');
      const log = AppData.workLogs.find(l => l.id === id);
      if (log) {
        Components.selectMasterItem($(this), 'page-worklogs');
        App.renderWorklogDetail(log);
      }
    });

    // 이슈 행 클릭
    $(document).on('click', '.issue-row[data-id]', function() {
      const id = $(this).data('id');
      const issue = AppData.issues.find(i => i.id === id);
      if (issue) {
        Components.selectMasterItem($(this), 'page-issues');
        App.renderIssueDetail(issue);
      }
    });

    // 계약 행 클릭
    $(document).on('click', '.contract-row[data-id]', function() {
      const id = $(this).data('id');
      const ct = AppData.contracts.find(c => c.id === id);
      if (ct) {
        Components.selectMasterItem($(this), 'page-contracts');
        App.renderContractDetail(ct);
      }
    });

    // 조직도 카드 클릭
    $(document).on('click', '.org-card[data-id]', function() {
      const id = $(this).data('id');
      const member = AppData.orgMembers.find(m => m.id === id);
      if (member) {
        $('.org-card').removeClass('selected');
        $(this).addClass('selected');
        App.renderOrgMemberDetail(member);
      }
    });
  },

  // =========================================================
  // 채팅 인터랙션
  // =========================================================
  initChatInteractions() {
    // 채팅방 선택
    $(document).on('click', '.chat-item', function() {
      const id = $(this).data('id');
      $('.chat-item').removeClass('active');
      $(this).addClass('active').find('.chat-unread').remove();
      App.renderChatWindow(id);
    });

    // 메시지 전송
    $(document).on('keydown', '#chat-input', function(e) {
      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault();
        Interactions.sendChatMessage();
      }
    });

    $(document).on('click', '#btn-chat-send', function() {
      Interactions.sendChatMessage();
    });
  },

  sendChatMessage() {
    const $input = $('#chat-input');
    const text = $input.val().trim();
    if (!text) return;

    const time = dayjs().format('HH:mm');
    const msgHtml = `
      <div class="chat-message mine">
        <div>
          <div class="chat-bubble">${$('<div>').text(text).html()}</div>
          <div class="chat-bubble-time">${time}</div>
        </div>
      </div>`;

    $('#chat-messages').append(msgHtml);
    $input.val('');

    // 스크롤 하단
    const $msgs = $('#chat-messages');
    $msgs.scrollTop($msgs[0].scrollHeight);
  },

  // =========================================================
  // 캘린더
  // =========================================================
  initCalendar() {
    $(document).on('click', '#btn-cal-prev', function() {
      App.currentCalMonth = dayjs(App.currentCalMonth).subtract(1, 'month');
      App.renderCalendar();
    });

    $(document).on('click', '#btn-cal-next', function() {
      App.currentCalMonth = dayjs(App.currentCalMonth).add(1, 'month');
      App.renderCalendar();
    });

    $(document).on('click', '#btn-cal-today', function() {
      App.currentCalMonth = dayjs();
      App.renderCalendar();
    });

    $(document).on('click', '.calendar-cell:not(.calendar-day-label)', function() {
      const dateStr = $(this).data('date');
      if (!dateStr) return;
      const events = AppData.calendarEvents.filter(e => e.date === dateStr);
      if (events.length) {
        const eventList = events.map(e =>
          `<div style="margin-bottom:6px;"><strong>${e.startTime || ''} </strong>${e.title}</div>`
        ).join('');
        Components.modal.alert({
          title: dayjs(dateStr).format('YYYY년 M월 D일'),
          html: eventList,
          icon: 'info'
        });
      } else {
        Components.toast.info(`${dayjs(dateStr).format('M월 D일')} — 일정이 없습니다.`);
      }
    });
  },

  // =========================================================
  // 이슈 필터
  // =========================================================
  initIssueFilters() {
    $(document).on('click', '.issue-filter-btn', function() {
      $('.issue-filter-btn').removeClass('btn--primary').addClass('btn--ghost');
      $(this).removeClass('btn--ghost').addClass('btn--primary');
      const filter = $(this).data('filter');
      App.filterIssues(filter);
    });
  },

  // =========================================================
  // 설정 토글
  // =========================================================
  initSettingsToggles() {
    $(document).on('change', '.settings-toggle', function() {
      const label = $(this).data('label') || '설정';
      const on = $(this).is(':checked');
      Components.toast.info(`${label} ${on ? '활성화' : '비활성화'}되었습니다.`);
    });
  },

  // =========================================================
  // 조직도 상세
  // =========================================================
  initOrgChart() {
    // initMasterDetail에서 처리
  },

  // =========================================================
  // 빠른 결재 패널
  // =========================================================
  showQuickApprovalPanel() {
    const pending = AppData.approvals.filter(a => a.status === 'pending');
    const html = pending.map(doc => `
      <div class="approval-quick-item ${doc.urgent ? 'urgent' : ''}" data-id="${doc.id}">
        <div style="flex:1;min-width:0;">
          <div class="approval-doc-type">${doc.type}</div>
          <div class="approval-doc-title">${doc.title}</div>
          <div style="font-size:11px;color:var(--color-text-muted);margin-top:2px;">
            기안자: ${doc.drafter} · ${doc.draftDate}
            ${doc.amount ? ` · ${doc.amount}` : ''}
          </div>
        </div>
        <div style="display:flex;gap:6px;flex-shrink:0;">
          <button class="btn btn--success btn--sm btn-approve" data-id="${doc.id}" data-title="${doc.title}" style="font-size:11px;padding:4px 10px;">승인</button>
          <button class="btn btn--danger btn--sm btn-reject" data-id="${doc.id}" data-title="${doc.title}" style="font-size:11px;padding:4px 10px;">반려</button>
        </div>
      </div>`).join('') || '<div class="empty-state"><div class="empty-state-icon"><i class="ri-check-double-line"></i></div><div class="empty-state-title">대기 결재 없음</div></div>';

    Swal.fire({
      title: `<i class="ri-file-list-3-line"></i> 빠른 결재 처리`,
      html: `<div style="max-height:400px;overflow-y:auto;">${html}</div>`,
      width: 560,
      showConfirmButton: false,
      showCloseButton: true,
      customClass: { popup: 'fde-swal-popup' }
    });
  },

  // =========================================================
  // 할일 추가 모달
  // =========================================================
  showAddTodoModal() {
    Swal.fire({
      title: '<i class="ri-add-circle-line"></i> 새 할일 추가',
      html: `
        <div style="text-align:left;font-size:13px;">
          <div style="margin-bottom:12px;">
            <label style="display:block;font-weight:600;margin-bottom:5px;">제목 <span style="color:#DC2626;">*</span></label>
            <input id="todo-title" type="text" style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;outline:none;" placeholder="할일 제목을 입력하세요">
          </div>
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:12px;">
            <div>
              <label style="display:block;font-weight:600;margin-bottom:5px;">우선순위</label>
              <select id="todo-priority" style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;">
                <option value="high">높음</option>
                <option value="medium" selected>보통</option>
                <option value="low">낮음</option>
              </select>
            </div>
            <div>
              <label style="display:block;font-weight:600;margin-bottom:5px;">마감일</label>
              <input id="todo-due" type="date" style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;" value="${dayjs().add(1, 'day').format('YYYY-MM-DD')}">
            </div>
          </div>
          <div>
            <label style="display:block;font-weight:600;margin-bottom:5px;">프로젝트</label>
            <select id="todo-project" style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;">
              ${AppData.projects.filter(p => p.status === 'active').map(p => `<option value="${p.id}">${p.name}</option>`).join('')}
              <option value="personal">개인 업무</option>
            </select>
          </div>
        </div>`,
      showCancelButton: true,
      confirmButtonText: '추가',
      cancelButtonText: '취소',
      confirmButtonColor: '#1E3A5F',
      cancelButtonColor: '#6B7280',
      reverseButtons: true,
      customClass: { popup: 'fde-swal-popup' },
      preConfirm: () => {
        const title = document.getElementById('todo-title').value.trim();
        if (!title) {
          Swal.showValidationMessage('제목을 입력해주세요');
          return false;
        }
        return {
          title,
          priority: document.getElementById('todo-priority').value,
          due: document.getElementById('todo-due').value,
          project: document.getElementById('todo-project').value
        };
      }
    }).then(result => {
      if (result.isConfirmed) {
        Components.toast.success('할일이 추가되었습니다.');
      }
    });
  },

  // =========================================================
  // Driver.js 가이드 투어
  // =========================================================
  startTour() {
    if (!window.driver) {
      Components.toast.warning('가이드 투어를 사용할 수 없습니다.');
      return;
    }

    const driverFn = window.driver.js ? window.driver.js.driver : window.driver;
    if (typeof driverFn !== 'function') {
      Components.toast.warning('가이드 투어를 사용할 수 없습니다.');
      return;
    }

    // 대시보드로 이동 후 투어 시작
    Interactions.navigateTo('dashboard');

    setTimeout(() => {
      const tour = driverFn({
        showProgress: true,
        progressText: '{{current}} / {{total}}',
        nextBtnText: '다음 →',
        prevBtnText: '← 이전',
        doneBtnText: '완료',
        allowClose: true,
        overlayColor: '#0D1F33',
        popoverClass: 'fde-driver-popover',
        steps: [
          {
            element: '.brand',
            popover: {
              title: 'KLIC 인트라넷',
              description: '딥네이비 테마의 IT기업 전용 업무 허브입니다. 상단 로고를 클릭해 언제든 홈으로 돌아올 수 있습니다.',
              side: 'bottom',
              align: 'start'
            }
          },
          {
            element: '.topbar-search',
            popover: {
              title: '통합 검색 (Ctrl+K)',
              description: '문서·결재·직원·프로젝트를 한 번에 검색합니다. Ctrl+K 단축키를 사용하면 언제든 포커스됩니다.',
              side: 'bottom'
            }
          },
          {
            element: '#btn-quick-approval',
            popover: {
              title: '빠른 결재 처리',
              description: '대기 중인 결재 문서를 팝업에서 즉시 승인/반려할 수 있습니다. 현재 7건 대기 중입니다.',
              side: 'bottom'
            }
          },
          {
            element: '.vertical-nav',
            popover: {
              title: '수직 탭 내비게이션',
              description: '200px 너비의 수직 탭이 모든 업무 기능을 카테고리별로 제공합니다. Variant A의 아이콘 레일과 달리 텍스트+아이콘으로 명확하게 표시됩니다.',
              side: 'right',
              align: 'start'
            }
          },
          {
            element: '#page-dashboard',
            popover: {
              title: '통합 대시보드 — 위젯 그리드',
              description: 'KPI 스탯, 대기 결재, 오늘 할일, 프로젝트 현황을 위젯 그리드로 배치합니다. 각 위젯은 최소화/확장이 가능합니다.',
              side: 'top'
            }
          },
          {
            element: '.widget-grid',
            popover: {
              title: '위젯 최소화/확장',
              description: '각 위젯 우상단의 — 버튼으로 최소화하고 + 버튼으로 다시 확장할 수 있습니다.',
              side: 'top'
            }
          },
          // 칸반 화면
          {
            element: '.nav-item[data-page="kanban"]',
            popover: {
              title: '내할일 — 칸반 보드',
              description: 'SortableJS로 드래그앤드롭 가능한 칸반 보드입니다. 카드를 드래그해 상태를 변경해보세요.',
              side: 'right',
              onNextClick() {
                Interactions.navigateTo('kanban');
                tour.moveNext();
              }
            }
          },
          {
            element: '.kanban-board',
            popover: {
              title: '칸반 드래그앤드롭',
              description: '예정 → 진행중 → 검토중 → 완료 순서로 업무 카드를 이동할 수 있습니다.',
              side: 'top'
            }
          },
          // 전자결재
          {
            element: '.nav-item[data-page="approvals"]',
            popover: {
              title: '전자결재 — 결재함',
              description: '수신/발신 결재 문서를 Split.js 마스터-디테일 패턴으로 표시합니다.',
              side: 'right',
              onNextClick() {
                Interactions.navigateTo('approvals');
                tour.moveNext();
              }
            }
          },
          {
            element: '#page-approvals .master-pane',
            popover: {
              title: '마스터 패널',
              description: '결재 문서 목록입니다. 문서를 클릭하면 오른쪽에 상세 내용이 표시됩니다.',
              side: 'right'
            }
          },
          {
            element: '#page-approvals .detail-pane',
            popover: {
              title: '디테일 패널',
              description: '선택된 문서의 상세 내용, 결재선, 승인/반려 버튼이 표시됩니다. 패널 사이 경계를 드래그해 크기를 조정할 수 있습니다.',
              side: 'left'
            }
          },
          // 프로젝트
          {
            element: '.nav-item[data-page="projects"]',
            popover: {
              title: '프로젝트 포트폴리오',
              description: '전사 프로젝트 현황을 카드 그리드로 표시합니다. 진행률, 담당자, 예산을 한눈에 파악할 수 있습니다.',
              side: 'right',
              onNextClick() {
                Interactions.navigateTo('projects');
                tour.moveNext();
              }
            }
          },
          {
            element: '.widget-grid',
            popover: {
              title: '프로젝트 카드',
              description: '각 프로젝트의 진행도 바, 팀원, 상태를 색상 코딩으로 표시합니다.',
              side: 'top'
            }
          },
          // 메신저
          {
            element: '.nav-item[data-page="chat"]',
            popover: {
              title: '메신저',
              description: '실시간 채팅 목록과 대화창이 좌우로 배치됩니다. Enter로 메시지를 보내보세요.',
              side: 'right',
              onNextClick() {
                Interactions.navigateTo('chat');
                tour.moveNext();
              }
            }
          },
          {
            element: '.chat-list-pane',
            popover: {
              title: '채팅 목록',
              description: '개인 DM과 그룹 채팅방을 안 읽음 순으로 표시합니다.',
              side: 'right'
            }
          },
          {
            element: '.chat-window',
            popover: {
              title: '대화창',
              description: 'Enter 키로 메시지를 전송합니다. 팀 채팅방의 최신 메시지가 표시됩니다.',
              side: 'left'
            }
          },
          // 캘린더
          {
            element: '.nav-item[data-page="calendar"]',
            popover: {
              title: '캘린더',
              description: '팀 일정과 개인 일정을 월간/주간으로 확인합니다.',
              side: 'right',
              onNextClick() {
                Interactions.navigateTo('calendar');
                tour.moveNext();
              }
            }
          },
          {
            element: '.calendar-grid',
            popover: {
              title: '월간 캘린더',
              description: '일정이 있는 날짜를 클릭하면 상세 정보를 볼 수 있습니다.',
              side: 'top'
            }
          },
          // 경영 대시보드
          {
            element: '.nav-item[data-page="management"]',
            popover: {
              title: '경영 대시보드',
              description: '매출 현황, 인력 구성, 팀별 가동률을 ApexCharts로 시각화합니다.',
              side: 'right',
              onNextClick() {
                Interactions.navigateTo('management');
                tour.moveNext();
              }
            }
          },
          {
            element: '#page-management',
            popover: {
              title: '경영 지표',
              description: '월별 매출 트렌드, 팀별 가동률, 프로젝트 포트폴리오 요약을 제공합니다.',
              side: 'top'
            }
          },
          // 설정
          {
            element: '.nav-item[data-page="settings"]',
            popover: {
              title: '개인 설정',
              description: '알림, 테마(다크모드), 언어 등 개인화 설정을 관리합니다.',
              side: 'right',
              onNextClick() {
                Interactions.navigateTo('settings');
                tour.moveNext();
              }
            }
          },
          {
            element: '#page-settings',
            popover: {
              title: '설정 완료',
              description: 'KLIC 인트라넷 Variant B 투어가 완료되었습니다. 더 많은 기능을 직접 탐색해보세요! 🎉',
              side: 'top',
              align: 'center'
            }
          }
        ]
      });

      tour.drive();
    }, 300);
  }
};
