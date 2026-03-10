/**
 * IT 인트라넷 통합 플랫폼 - Variant B
 * 앱 초기화 및 화면 렌더링
 */

'use strict';

const App = {

  currentCalMonth: dayjs(),
  currentChatRoom: 'CH001',

  // =========================================================
  // 앱 초기화
  // =========================================================
  init() {
    // Day.js 한국어
    if (dayjs.locale) dayjs.locale('ko');

    Components.init();
    Interactions.init();
    Components.initTabs('[data-tabs-container]');

    // 대시보드로 시작
    Interactions.navigateTo('dashboard');

    // 카운터 애니메이션 (로드 후)
    setTimeout(() => this.animateKpiCounters(), 600);

    // 환영 토스트
    setTimeout(() => {
      Components.toast.success(`안녕하세요, ${AppData.currentUser.name}님! 👋`);
    }, 800);
  },

  animateKpiCounters() {
    const kpiMap = {
      'kpi-approvals': AppData.kpi.pendingApprovals,
      'kpi-todos': AppData.kpi.todayTodos,
      'kpi-messages': AppData.kpi.unreadMessages,
      'kpi-projects': AppData.kpi.activeProjects
    };
    Object.entries(kpiMap).forEach(([id, val]) => {
      const el = document.getElementById(id);
      if (el) Components.animateCounter(el, val, { duration: 1.2 });
    });
  },

  // =========================================================
  // WS-001 대시보드
  // =========================================================
  renderDashboard() {
    const pending = AppData.approvals.filter(a => a.status === 'pending').slice(0, 3);
    const todayTodos = AppData.todos.filter(t => t.status !== 'done').slice(0, 5);
    const activeProj = AppData.projects.filter(p => p.status === 'active').slice(0, 4);
    const recentNotif = AppData.notifications.filter(n => n.unread).slice(0, 4);

    $('#page-dashboard').html(`
      <div class="page-header">
        <h1><i class="ri-home-4-line" style="color:var(--color-primary);margin-right:6px;"></i>내공간 — 통합 대시보드</h1>
        <span class="page-subtitle">${dayjs().format('YYYY년 M월 D일 dddd')}</span>
        <button class="btn btn--ghost btn--sm" onclick="Interactions.startTour()">
          <i class="ri-map-pin-line"></i> 가이드 투어
        </button>
      </div>
      <div class="page-body">

        <!-- KPI 스탯 카드 -->
        <div class="widget-grid widget-grid--4col" style="margin-bottom:16px;" id="kpi-grid">
          <div class="stat-card" style="--stat-color:#DC2626;">
            <div class="stat-label"><i class="ri-file-list-3-line"></i> 대기 결재</div>
            <div class="stat-value"><span id="kpi-approvals">0</span><span class="stat-unit">건</span></div>
            <span class="stat-change up"><i class="ri-arrow-up-line"></i> +2 오늘</span>
            <i class="ri-file-list-3-line stat-icon"></i>
          </div>
          <div class="stat-card" style="--stat-color:#2563EB;">
            <div class="stat-label"><i class="ri-checkbox-line"></i> 오늘 할일</div>
            <div class="stat-value"><span id="kpi-todos">0</span><span class="stat-unit">건</span></div>
            <span class="stat-change down"><i class="ri-arrow-down-line"></i> 3건 완료</span>
            <i class="ri-checkbox-line stat-icon"></i>
          </div>
          <div class="stat-card" style="--stat-color:#0D9488;">
            <div class="stat-label"><i class="ri-chat-3-line"></i> 안읽은 메시지</div>
            <div class="stat-value"><span id="kpi-messages">0</span><span class="stat-unit">건</span></div>
            <span class="stat-change up"><i class="ri-arrow-up-line"></i> +5 신규</span>
            <i class="ri-chat-3-line stat-icon"></i>
          </div>
          <div class="stat-card" style="--stat-color:#7C3AED;">
            <div class="stat-label"><i class="ri-folder-3-line"></i> 진행 프로젝트</div>
            <div class="stat-value"><span id="kpi-projects">0</span><span class="stat-unit">건</span></div>
            <span class="stat-change up"><i class="ri-arrow-up-line"></i> 이번달 +1</span>
            <i class="ri-folder-3-line stat-icon"></i>
          </div>
        </div>

        <!-- 위젯 그리드 -->
        <div class="widget-grid widget-grid--mixed">

          <!-- 대기 결재 위젯 (span-4) -->
          <div class="widget-card widget-span-4">
            <div class="widget-header">
              <i class="ri-file-list-3-line" style="color:#DC2626;"></i>
              <span class="widget-title">대기 결재</span>
              <button class="widget-menu-btn widget-toggle-btn" data-tippy-content="최소화"><i class="ri-subtract-line"></i></button>
            </div>
            <div class="widget-body" style="padding:8px;">
              ${pending.map(doc => `
                <div class="compact-list-item" style="gap:8px;" onclick="Interactions.navigateTo('approvals')">
                  <div style="flex:1;min-width:0;">
                    <div style="font-size:12px;font-weight:600;color:var(--color-text);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${doc.title}</div>
                    <div style="font-size:11px;color:var(--color-text-muted);">${doc.drafter} · ${doc.draftDate}</div>
                  </div>
                  ${doc.urgent ? '<span class="badge badge--danger" style="font-size:10px;">긴급</span>' : Components.badge.status(doc.status)}
                </div>`).join('')}
            </div>
            <div class="widget-footer">
              <button class="btn btn--ghost btn--xs" onclick="Interactions.navigateTo('approvals')">전체 보기</button>
            </div>
          </div>

          <!-- 오늘 할일 위젯 (span-4) -->
          <div class="widget-card widget-span-4">
            <div class="widget-header">
              <i class="ri-checkbox-line" style="color:#2563EB;"></i>
              <span class="widget-title">오늘 할일</span>
              <button class="widget-menu-btn widget-toggle-btn" data-tippy-content="최소화"><i class="ri-subtract-line"></i></button>
            </div>
            <div class="widget-body" style="padding:8px;">
              ${todayTodos.map(t => `
                <div class="compact-list-item">
                  <div class="kanban-card-priority priority-${t.priority}" style="flex-shrink:0;"></div>
                  <div style="flex:1;min-width:0;">
                    <div style="font-size:12px;font-weight:500;color:var(--color-text);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${t.title}</div>
                    <div style="font-size:11px;color:var(--color-text-muted);">${t.project} · ${t.due}</div>
                  </div>
                  ${Components.badge.status(t.status)}
                </div>`).join('')}
            </div>
            <div class="widget-footer">
              <button class="btn btn--ghost btn--xs" onclick="Interactions.navigateTo('kanban')">칸반 보기</button>
            </div>
          </div>

          <!-- 내 프로젝트 위젯 (span-4) -->
          <div class="widget-card widget-span-4">
            <div class="widget-header">
              <i class="ri-folder-3-line" style="color:#7C3AED;"></i>
              <span class="widget-title">진행 프로젝트</span>
              <button class="widget-menu-btn widget-toggle-btn" data-tippy-content="최소화"><i class="ri-subtract-line"></i></button>
            </div>
            <div class="widget-body" style="padding:8px;">
              ${activeProj.map(p => `
                <div class="compact-list-item" onclick="Interactions.navigateTo('projects')" style="flex-direction:column;align-items:flex-start;gap:4px;">
                  <div style="display:flex;align-items:center;gap:8px;width:100%;">
                    <div style="width:8px;height:8px;border-radius:50%;background:${p.color};flex-shrink:0;"></div>
                    <div style="flex:1;min-width:0;font-size:12px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${p.name}</div>
                    <span style="font-size:11px;color:var(--color-text-muted);">${p.progress}%</span>
                  </div>
                  <div style="width:100%;padding-left:16px;">
                    <div class="progress-bar">
                      <div class="progress-fill" style="width:${p.progress}%;background:${p.color};"></div>
                    </div>
                  </div>
                </div>`).join('')}
            </div>
            <div class="widget-footer">
              <button class="btn btn--ghost btn--xs" onclick="Interactions.navigateTo('projects')">전체 보기</button>
            </div>
          </div>

          <!-- 알림 위젯 (span-6) -->
          <div class="widget-card widget-span-6">
            <div class="widget-header">
              <i class="ri-notification-3-line" style="color:#EA580C;"></i>
              <span class="widget-title">최근 알림</span>
              <button class="widget-menu-btn widget-toggle-btn" data-tippy-content="최소화"><i class="ri-subtract-line"></i></button>
            </div>
            <div class="widget-body" style="padding:6px 0;">
              ${recentNotif.map(n => `
                <div class="compact-list-item notification-item unread" onclick="Interactions.navigateTo('notifications')">
                  <div class="notification-icon ${n.type}" style="width:28px;height:28px;font-size:14px;">
                    <i class="ri-${n.type === 'approval' ? 'file-list-3' : n.type === 'message' ? 'chat-3' : n.type === 'project' ? 'folder-3' : 'notification-3'}-line"></i>
                  </div>
                  <div style="flex:1;min-width:0;">
                    <div style="font-size:12px;font-weight:600;">${n.title}</div>
                    <div style="font-size:11px;color:var(--color-text-muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${n.body}</div>
                  </div>
                  <div style="font-size:10px;color:var(--color-text-muted);flex-shrink:0;">${n.time}</div>
                </div>`).join('')}
            </div>
            <div class="widget-footer">
              <button class="btn btn--ghost btn--xs" onclick="Interactions.navigateTo('notifications')">모두 보기</button>
            </div>
          </div>

          <!-- 오늘 일정 위젯 (span-6) -->
          <div class="widget-card widget-span-6">
            <div class="widget-header">
              <i class="ri-calendar-event-line" style="color:#0D9488;"></i>
              <span class="widget-title">오늘 일정</span>
              <button class="widget-menu-btn widget-toggle-btn" data-tippy-content="최소화"><i class="ri-subtract-line"></i></button>
            </div>
            <div class="widget-body" style="padding:8px 0;">
              ${AppData.meetings.filter(m => m.status === 'today').map(m => `
                <div class="compact-list-item" onclick="Interactions.navigateTo('meetings')">
                  <div style="text-align:center;min-width:44px;">
                    <div style="font-size:14px;font-weight:800;color:var(--color-primary);">${m.time}</div>
                  </div>
                  <div style="flex:1;min-width:0;">
                    <div style="font-size:12px;font-weight:600;">${m.title}</div>
                    <div style="font-size:11px;color:var(--color-text-muted);">${m.duration}분 · ${m.participants.join(', ')}</div>
                  </div>
                  <span class="badge badge--primary" style="font-size:10px;">오늘</span>
                </div>`).join('')}
              ${AppData.calendarEvents.filter(e => e.date === dayjs().format('YYYY-MM-DD')).map(e => `
                <div class="compact-list-item" onclick="Interactions.navigateTo('calendar')">
                  <div class="calendar-event ${`event-${e.type}`}" style="width:8px;height:8px;border-radius:50%;padding:0;flex-shrink:0;"></div>
                  <div style="flex:1;font-size:12px;">${e.title}${e.startTime ? ` (${e.startTime})` : ''}</div>
                </div>`).join('')}
              ${AppData.meetings.filter(m => m.status === 'today').length === 0 && AppData.calendarEvents.filter(e => e.date === dayjs().format('YYYY-MM-DD')).length === 0
                ? '<div style="padding:20px;text-align:center;color:var(--color-text-muted);font-size:12px;"><i class="ri-calendar-check-line" style="font-size:24px;display:block;margin-bottom:8px;opacity:0.4;"></i>오늘 일정이 없습니다</div>'
                : ''}
            </div>
            <div class="widget-footer">
              <button class="btn btn--ghost btn--xs" onclick="Interactions.navigateTo('calendar')">캘린더 보기</button>
            </div>
          </div>

        </div>
      </div>`);

    setTimeout(() => this.animateKpiCounters(), 100);
    Components.initTooltips();
  },

  // =========================================================
  // TD-001 칸반 보드
  // =========================================================
  renderKanban() {
    const byStatus = {
      todo: AppData.todos.filter(t => t.status === 'todo'),
      in_progress: AppData.todos.filter(t => t.status === 'in_progress'),
      review: AppData.todos.filter(t => t.status === 'review'),
      done: AppData.todos.filter(t => t.status === 'done')
    };

    const colData = [
      { id: 'kanban-todo', title: '예정', status: 'todo', color: '#64748B', items: byStatus.todo },
      { id: 'kanban-inprogress', title: '진행중', status: 'in_progress', color: '#2563EB', items: byStatus.in_progress },
      { id: 'kanban-review', title: '검토중', status: 'review', color: '#D97706', items: byStatus.review },
      { id: 'kanban-done', title: '완료', status: 'done', color: '#059669', items: byStatus.done }
    ];

    const colsHtml = colData.map(col => `
      <div class="kanban-column">
        <div class="kanban-column-header">
          <div style="width:8px;height:8px;border-radius:50%;background:${col.color};flex-shrink:0;"></div>
          <span class="kanban-column-title">${col.title}</span>
          <span class="kanban-count">${col.items.length}</span>
        </div>
        <div class="kanban-column-body" id="${col.id}">
          ${col.items.map(t => `
            <div class="kanban-card" data-id="${t.id}">
              <div class="kanban-card-title">${t.title}</div>
              <div class="kanban-card-meta">
                <div class="kanban-card-priority priority-${t.priority}"></div>
                <span>${t.project}</span>
                <span style="margin-left:auto;">${t.due}</span>
              </div>
            </div>`).join('')}
        </div>
        <div class="kanban-add-btn">
          <i class="ri-add-line"></i> 추가
        </div>
      </div>`).join('');

    $('#page-kanban').html(`
      <div class="page-header">
        <h1><i class="ri-layout-column-line" style="color:var(--color-primary);margin-right:6px;"></i>내할일 — 칸반 보드</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm" onclick="Interactions.navigateTo('todos')"><i class="ri-list-check"></i> 목록 뷰</button>
          <button class="btn btn--primary btn--sm" onclick="Interactions.showAddTodoModal()"><i class="ri-add-line"></i> 할일 추가</button>
        </div>
      </div>
      <div class="page-body" style="overflow:hidden;padding:var(--space-3);">
        <div class="kanban-board">${colsHtml}</div>
      </div>`);

    setTimeout(() => Interactions.initKanban(), 50);
  },

  // =========================================================
  // TD-002 목록 뷰
  // =========================================================
  renderTodos() {
    const rows = AppData.todos.map(t => `
      <tr data-id="${t.id}">
        <td><input type="checkbox" ${t.status === 'done' ? 'checked' : ''} style="cursor:pointer;" onclick="event.stopPropagation()"></td>
        <td style="${t.status === 'done' ? 'text-decoration:line-through;color:var(--color-text-muted);' : ''}">${t.title}</td>
        <td>${Components.badge.priority(t.priority)}</td>
        <td>${Components.badge.status(t.status)}</td>
        <td>${t.project}</td>
        <td>${t.due}</td>
        <td>${t.tag ? `<span class="badge badge--default">${t.tag}</span>` : '-'}</td>
      </tr>`).join('');

    $('#page-todos').html(`
      <div class="page-header">
        <h1><i class="ri-list-check" style="color:var(--color-primary);margin-right:6px;"></i>내할일 — 목록 뷰</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm" onclick="Interactions.navigateTo('kanban')"><i class="ri-layout-column-line"></i> 칸반 뷰</button>
          <button class="btn btn--primary btn--sm" onclick="Interactions.showAddTodoModal()"><i class="ri-add-line"></i> 할일 추가</button>
        </div>
      </div>
      <div class="page-body">
        <div style="overflow:auto;background:var(--color-surface-elevated);border:1px solid var(--color-border);border-radius:10px;">
          <table style="width:100%;border-collapse:collapse;font-size:13px;">
            <thead>
              <tr style="background:var(--color-surface);border-bottom:1px solid var(--color-border);">
                <th style="padding:9px 12px;text-align:left;width:36px;"></th>
                <th style="padding:9px 12px;text-align:left;font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;">제목</th>
                <th style="padding:9px 12px;text-align:left;font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;width:80px;">우선순위</th>
                <th style="padding:9px 12px;text-align:left;font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;width:80px;">상태</th>
                <th style="padding:9px 12px;text-align:left;font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;">프로젝트</th>
                <th style="padding:9px 12px;text-align:left;font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;width:90px;">마감일</th>
                <th style="padding:9px 12px;text-align:left;font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;width:70px;">태그</th>
              </tr>
            </thead>
            <tbody id="todo-tbody">${rows}</tbody>
          </table>
        </div>
      </div>`);
  },

  // =========================================================
  // DL-001/002/003 업무일지
  // =========================================================
  renderWorklogs() {
    const listHtml = AppData.workLogs.map(log => `
      <div class="master-list-item worklog-row" data-id="${log.id}">
        <div class="item-title">${log.title}</div>
        <div class="item-meta">
          ${Components.badge.status(log.status)}
          <span>${log.date}</span>
          <span>${log.tags.map(t => `<span style="background:var(--color-border);padding:1px 5px;border-radius:3px;font-size:10px;">${t}</span>`).join(' ')}</span>
        </div>
      </div>`).join('');

    $('#page-worklogs').html(`
      <div class="page-header">
        <h1><i class="ri-file-text-line" style="color:var(--color-primary);margin-right:6px;"></i>업무일지</h1>
        <button class="btn btn--primary btn--sm" style="margin-left:auto;" onclick="App.showWorklogEditor()">
          <i class="ri-add-line"></i> 새 일지 작성
        </button>
      </div>
      <div class="page-body" style="padding:0;overflow:hidden;height:100%;">
        <div class="master-detail" id="worklogs-split">
          <div class="master-pane">
            <div class="master-pane-header">
              <h3>업무일지 목록</h3>
              <span style="font-size:11px;color:var(--color-text-muted);">${AppData.workLogs.length}건</span>
            </div>
            <div class="master-pane-body">${listHtml}</div>
          </div>
          <div class="detail-pane" id="worklog-detail-pane">
            <div class="detail-pane-header"><h3>상세 보기</h3></div>
            <div class="detail-pane-body">
              <div class="empty-state">
                <div class="empty-state-icon"><i class="ri-file-text-line"></i></div>
                <div class="empty-state-title">업무일지를 선택하세요</div>
                <div class="empty-state-desc">왼쪽 목록에서 업무일지를 선택하면 여기에 상세 내용이 표시됩니다.</div>
              </div>
            </div>
          </div>
        </div>
      </div>`);

    // 첫 번째 항목 자동 선택
    setTimeout(() => {
      const firstLog = AppData.workLogs[0];
      if (firstLog) {
        $('.worklog-row').first().addClass('selected');
        this.renderWorklogDetail(firstLog);
      }
    }, 100);
  },

  renderWorklogDetail(log) {
    const detailHtml = `
      <div style="margin-bottom:16px;">
        <div style="display:flex;align-items:center;gap:8px;margin-bottom:6px;">
          ${Components.badge.status(log.status)}
          <span style="font-size:12px;color:var(--color-text-muted);">${log.date}</span>
          <span style="font-size:12px;color:var(--color-text-muted);">· ${log.dept}</span>
        </div>
        <h2 style="font-size:15px;font-weight:700;color:var(--color-text);margin-bottom:8px;">${log.title}</h2>
        <p style="font-size:12px;color:var(--color-text-secondary);line-height:1.6;">${log.summary}</p>
      </div>
      <div style="background:var(--color-surface);border:1px solid var(--color-border);border-radius:8px;padding:14px;font-size:13px;line-height:1.7;color:var(--color-text-secondary);">
        ${log.content.replace(/## (.*)/g, '<h3 style="font-size:13px;font-weight:700;color:var(--color-text);margin:12px 0 6px;">$1</h3>')
          .replace(/### (.*)/g, '<h4 style="font-size:12px;font-weight:700;color:var(--color-text);margin:8px 0 4px;">$1</h4>')
          .replace(/- (.*)/g, '<div style="padding-left:12px;position:relative;">• $1</div>')
          .replace(/\n/g, '<br>')}
      </div>
      <div style="margin-top:12px;display:flex;gap:6px;">
        ${log.tags.map(t => `<span class="badge badge--default">${t}</span>`).join('')}
      </div>
      <div style="margin-top:16px;display:flex;gap:8px;">
        <button class="btn btn--primary btn--sm"><i class="ri-edit-line"></i> 수정</button>
        <button class="btn btn--ghost btn--sm"><i class="ri-share-line"></i> 공유</button>
        ${log.status === 'draft' ? '<button class="btn btn--success btn--sm"><i class="ri-send-plane-line"></i> 제출</button>' : ''}
      </div>`;

    $('#worklog-detail-pane .detail-pane-body').html(detailHtml);
  },

  showWorklogEditor() {
    Swal.fire({
      title: '<i class="ri-file-add-line"></i> 새 업무일지 작성',
      html: `
        <div style="text-align:left;">
          <div style="margin-bottom:12px;">
            <label style="display:block;font-weight:600;font-size:13px;margin-bottom:5px;">날짜</label>
            <input type="date" value="${dayjs().format('YYYY-MM-DD')}" style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;">
          </div>
          <div style="margin-bottom:12px;">
            <label style="display:block;font-weight:600;font-size:13px;margin-bottom:5px;">제목</label>
            <input type="text" placeholder="업무일지 제목 입력" value="[${dayjs().format('YYYY-MM-DD')}] " style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;">
          </div>
          <div>
            <label style="display:block;font-weight:600;font-size:13px;margin-bottom:5px;">내용</label>
            <textarea placeholder="## 오늘 한 일&#10;&#10;## 내일 할 일&#10;&#10;## 이슈/공유" style="width:100%;padding:8px 12px;border:1px solid #D1D5DB;border-radius:6px;font-size:13px;resize:vertical;min-height:160px;font-family:var(--font-sans);"></textarea>
          </div>
        </div>`,
      width: 560,
      showCancelButton: true,
      confirmButtonText: '<i class="ri-save-line"></i> 임시저장',
      cancelButtonText: '취소',
      confirmButtonColor: '#1E3A5F',
      cancelButtonColor: '#6B7280',
      reverseButtons: true
    }).then(result => {
      if (result.isConfirmed) Components.toast.success('업무일지가 임시저장되었습니다.');
    });
  },

  // =========================================================
  // WS-010 업무현황
  // =========================================================
  renderTeamStatus() {
    const teamsHtml = AppData.teamStatus.map(team => {
      const memberHtml = team.members.map(m => `
        <div class="monitor-member">
          <div class="status-dot status-${m.status}"></div>
          <span style="font-weight:600;min-width:50px;">${m.name}</span>
          <span style="color:var(--color-text-muted);font-size:11px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${m.task}</span>
        </div>`).join('');

      const onlineCount = team.members.filter(m => m.status === 'online').length;

      return `
        <div class="monitor-team-card">
          <div class="monitor-team-header">
            <i class="ri-team-line"></i>
            <span class="monitor-team-name">${team.team}</span>
            <span class="monitor-team-count">${onlineCount}/${team.members.length}명 온라인</span>
          </div>
          <div class="monitor-member-list">${memberHtml}</div>
        </div>`;
    }).join('');

    $('#page-status').html(`
      <div class="page-header">
        <h1><i class="ri-bar-chart-grouped-line" style="color:var(--color-primary);margin-right:6px;"></i>업무현황 — 팀/전사 현황판</h1>
        <div style="display:flex;align-items:center;gap:12px;margin-left:auto;">
          <div style="display:flex;align-items:center;gap:16px;font-size:11px;">
            <span><span class="status-dot status-online" style="display:inline-block;"></span> 온라인</span>
            <span><span class="status-dot status-busy" style="display:inline-block;"></span> 바쁨</span>
            <span><span class="status-dot status-away" style="display:inline-block;"></span> 자리비움</span>
            <span><span class="status-dot status-offline" style="display:inline-block;"></span> 오프라인</span>
          </div>
        </div>
      </div>
      <div class="page-body">
        <div class="monitor-grid">${teamsHtml}</div>
      </div>`);
  },

  // =========================================================
  // AP-001 전자결재
  // =========================================================
  renderApprovals() {
    const listHtml = AppData.approvals.map(doc => `
      <div class="master-list-item approval-row" data-id="${doc.id}">
        <div style="display:flex;align-items:center;gap:6px;margin-bottom:4px;">
          ${doc.urgent ? '<span class="badge badge--danger" style="font-size:10px;">긴급</span>' : ''}
          <span style="font-size:10px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;">${doc.type}</span>
        </div>
        <div class="item-title">${doc.title}</div>
        <div class="item-meta">
          ${Components.badge.status(doc.status)}
          <span class="approval-status">${Components.badge.status(doc.status)}</span>
          <span>${doc.drafter} · ${doc.draftDate}</span>
          ${doc.amount ? `<span style="margin-left:auto;font-weight:600;color:var(--color-text);">${doc.amount}</span>` : ''}
        </div>
      </div>`).join('');

    $('#page-approvals').html(`
      <div class="page-header">
        <h1><i class="ri-file-list-3-line" style="color:var(--color-primary);margin-right:6px;"></i>전자결재 — 결재함</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm" onclick="Interactions.navigateTo('approvals-log')"><i class="ri-shield-check-line"></i> 감사 로그</button>
          <button class="btn btn--primary btn--sm" onclick="Interactions.navigateTo('ap-draft')"><i class="ri-add-line"></i> 기안 작성</button>
        </div>
      </div>
      <div class="page-body" style="padding:0;overflow:hidden;height:100%;">
        <div class="master-detail" id="approvals-split">
          <div class="master-pane">
            <div class="master-pane-header">
              <h3>결재 문서 목록</h3>
              <span class="badge badge--danger">${AppData.approvals.filter(a => a.status === 'pending').length}건 대기</span>
            </div>
            <div class="master-pane-body">${listHtml}</div>
          </div>
          <div class="detail-pane" id="approval-detail-pane">
            <div class="detail-pane-header"><h3>문서 상세</h3></div>
            <div class="detail-pane-body">
              <div class="empty-state">
                <div class="empty-state-icon"><i class="ri-file-list-3-line"></i></div>
                <div class="empty-state-title">결재 문서를 선택하세요</div>
              </div>
            </div>
          </div>
        </div>
      </div>`);

    // 첫 번째 자동 선택
    setTimeout(() => {
      const first = AppData.approvals[0];
      if (first) {
        $('.approval-row').first().addClass('selected');
        this.renderApprovalDetail(first);
      }
    }, 100);
  },

  renderApprovalDetail(doc) {
    const lineHtml = doc.approvalLine.map((step, i) => {
      const isLast = i === doc.approvalLine.length - 1;
      return `
        <div class="approval-step ${step.status === 'approved' ? 'approved' : step.status === 'current' ? 'pending' : step.status === 'rejected' ? 'rejected' : 'waiting'}" style="flex:1;">
          <div class="approval-step-icon" style="font-size:11px;width:28px;height:28px;">${step.name[0]}</div>
          <div class="approval-step-name">${step.name}</div>
          <div class="approval-step-role">${step.role}</div>
          <div style="font-size:10px;margin-top:2px;">
            ${step.status === 'done' || step.status === 'approved' ? '<span style="color:#059669;"><i class="ri-check-line"></i></span>' :
              step.status === 'current' ? '<span style="color:#D97706;"><i class="ri-time-line"></i></span>' :
              step.status === 'rejected' ? '<span style="color:#DC2626;"><i class="ri-close-line"></i></span>' : ''}
          </div>
        </div>
        ${!isLast ? '<div class="approval-arrow"><i class="ri-arrow-right-line"></i></div>' : ''}`;
    }).join('');

    const isPending = doc.status === 'pending';

    $('#approval-detail-pane').html(`
      <div class="detail-pane-header">
        <h3>${doc.type}</h3>
        ${doc.urgent ? '<span class="badge badge--danger">긴급</span>' : ''}
        ${Components.badge.status(doc.status)}
      </div>
      <div class="detail-pane-body">
        <h2 style="font-size:15px;font-weight:700;margin-bottom:16px;color:var(--color-text);">${doc.title}</h2>

        <div style="display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-bottom:16px;">
          <div style="background:var(--color-surface);padding:10px 12px;border-radius:8px;">
            <div style="font-size:11px;color:var(--color-text-muted);margin-bottom:2px;">기안자</div>
            <div style="font-size:13px;font-weight:600;">${doc.drafter}</div>
          </div>
          <div style="background:var(--color-surface);padding:10px 12px;border-radius:8px;">
            <div style="font-size:11px;color:var(--color-text-muted);margin-bottom:2px;">기안일</div>
            <div style="font-size:13px;font-weight:600;">${doc.draftDate}</div>
          </div>
          ${doc.amount ? `
          <div style="background:var(--color-surface);padding:10px 12px;border-radius:8px;grid-column:span 2;">
            <div style="font-size:11px;color:var(--color-text-muted);margin-bottom:2px;">금액</div>
            <div style="font-size:15px;font-weight:800;color:var(--color-primary);">${doc.amount}</div>
          </div>` : ''}
        </div>

        <div style="margin-bottom:16px;">
          <div style="font-size:12px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;margin-bottom:8px;">결재선</div>
          <div class="approval-line">${lineHtml}</div>
        </div>

        ${doc.rejectReason ? `
        <div style="background:#FEF2F2;border:1px solid #FCA5A5;border-radius:8px;padding:10px 12px;margin-bottom:16px;">
          <div style="font-size:11px;font-weight:700;color:#DC2626;margin-bottom:4px;"><i class="ri-close-circle-line"></i> 반려 사유</div>
          <div style="font-size:13px;color:#DC2626;">${doc.rejectReason}</div>
        </div>` : ''}

        ${isPending ? `
        <div style="display:flex;gap:10px;padding-top:16px;border-top:1px solid var(--color-border);">
          <button class="btn btn--success" style="flex:1;" onclick="$('.btn-approve[data-id=${doc.id}]').click()">
            <i class="ri-check-line"></i> 승인
          </button>
          <button class="btn btn--danger" style="flex:1;" onclick="$('.btn-reject[data-id=${doc.id}]').click()">
            <i class="ri-close-line"></i> 반려
          </button>
        </div>
        <div style="display:none;">
          <button class="btn-approve" data-id="${doc.id}" data-title="${doc.title}"></button>
          <button class="btn-reject" data-id="${doc.id}" data-title="${doc.title}"></button>
        </div>` : ''}
      </div>`);
  },

  // =========================================================
  // AP-003 기안 작성
  // =========================================================
  renderApDraft() {
    $('#page-ap-draft').html(`
      <div class="page-header">
        <h1><i class="ri-file-add-line" style="color:var(--color-primary);margin-right:6px;"></i>기안 작성</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm">임시저장</button>
          <button class="btn btn--primary btn--sm" onclick="
            Components.modal.confirm({title:'기안 제출',text:'결재를 요청하시겠습니까?',icon:'question',confirmText:'제출'})
            .then(r=>{if(r.isConfirmed) Components.toast.success('기안이 제출되었습니다.');})">
            <i class="ri-send-plane-line"></i> 제출
          </button>
        </div>
      </div>
      <div class="page-body">
        <div style="max-width:800px;background:var(--color-surface-elevated);border:1px solid var(--color-border);border-radius:10px;padding:24px;">
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:16px;margin-bottom:20px;">
            <div>
              <label style="display:block;font-size:12px;font-weight:700;color:var(--color-text-muted);margin-bottom:5px;">문서 유형</label>
              <select style="width:100%;padding:8px 12px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;background:var(--color-surface);">
                <option>지출결의서</option><option>구매요청서</option><option>휴가신청서</option>
                <option>출장신청서</option><option>기타</option>
              </select>
            </div>
            <div>
              <label style="display:block;font-size:12px;font-weight:700;color:var(--color-text-muted);margin-bottom:5px;">긴급 여부</label>
              <select style="width:100%;padding:8px 12px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;background:var(--color-surface);">
                <option value="N">일반</option><option value="Y">긴급</option>
              </select>
            </div>
          </div>
          <div style="margin-bottom:16px;">
            <label style="display:block;font-size:12px;font-weight:700;color:var(--color-text-muted);margin-bottom:5px;">제목 *</label>
            <input type="text" style="width:100%;padding:8px 12px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;" placeholder="기안 제목을 입력하세요">
          </div>
          <div style="margin-bottom:16px;">
            <label style="display:block;font-size:12px;font-weight:700;color:var(--color-text-muted);margin-bottom:5px;">내용 *</label>
            <textarea style="width:100%;padding:10px 12px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;resize:vertical;min-height:200px;font-family:var(--font-sans);" placeholder="기안 내용을 상세히 작성해주세요."></textarea>
          </div>
          <div style="margin-bottom:16px;">
            <label style="display:block;font-size:12px;font-weight:700;color:var(--color-text-muted);margin-bottom:8px;">결재선 구성</label>
            <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
              ${['이수진 (기안자)', '최예린 (1차)', '강태민 (최종)'].map((step, i) => `
                <div style="display:flex;align-items:center;gap:6px;padding:6px 10px;background:var(--color-surface);border:1px solid var(--color-border);border-radius:6px;font-size:12px;">
                  <div style="width:22px;height:22px;border-radius:50%;background:var(--color-primary);color:#fff;display:flex;align-items:center;justify-content:center;font-size:10px;font-weight:700;">${i+1}</div>
                  ${step}
                </div>
                ${i < 2 ? '<i class="ri-arrow-right-line" style="color:var(--color-text-muted);"></i>' : ''}`).join('')}
              <button style="padding:6px 10px;border:1px dashed var(--color-border);border-radius:6px;background:none;cursor:pointer;font-size:12px;color:var(--color-text-muted);">
                <i class="ri-add-line"></i> 결재자 추가
              </button>
            </div>
          </div>
        </div>
      </div>`);
  },

  // =========================================================
  // AP-006 감사 로그
  // =========================================================
  renderAuditLog() {
    const rows = AppData.auditLogs.map(log => `
      <div class="audit-log-item" style="${log.result === 'denied' || log.result === 'blocked' ? 'background:#FEF2F2;' : ''}">
        <div class="audit-time">${log.time}</div>
        <div class="audit-actor">${log.actor}</div>
        <div class="audit-action">${log.action}</div>
        <div class="audit-ip">${log.ip}</div>
        <div style="min-width:60px;">
          ${log.result === 'success' ? '<span class="badge badge--success" style="font-size:10px;">성공</span>' :
            log.result === 'denied' ? '<span class="badge badge--danger" style="font-size:10px;">거부</span>' :
            log.result === 'blocked' ? '<span class="badge badge--danger" style="font-size:10px;">차단</span>' : ''}
        </div>
      </div>`).join('');

    $('#page-approvals-log').html(`
      <div class="page-header">
        <h1><i class="ri-shield-check-line" style="color:var(--color-primary);margin-right:6px;"></i>전자결재 — 감사 로그</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm"><i class="ri-download-line"></i> 내보내기</button>
          <button class="btn btn--ghost btn--sm" onclick="Interactions.navigateTo('approvals')"><i class="ri-arrow-left-line"></i> 결재함</button>
        </div>
      </div>
      <div class="page-body">
        <div style="background:var(--color-surface-elevated);border:1px solid var(--color-border);border-radius:10px;overflow:hidden;">
          <div style="display:flex;align-items:center;gap:12px;padding:10px 14px;background:var(--color-surface);border-bottom:1px solid var(--color-border);font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;">
            <div style="min-width:140px;">시간</div>
            <div style="min-width:80px;">행위자</div>
            <div style="flex:1;">액션</div>
            <div style="min-width:100px;">IP</div>
            <div style="min-width:60px;">결과</div>
          </div>
          ${rows}
        </div>
      </div>`);
  },

  // =========================================================
  // PJ-001 프로젝트 포트폴리오
  // =========================================================
  renderProjects() {
    const cardsHtml = AppData.projects.map(p => `
      <div class="project-card" data-id="${p.id}">
        <div class="project-card-header">
          <div class="project-color-bar" style="background:${p.color};"></div>
          <div style="flex:1;">
            <div class="project-card-name">${p.name}</div>
            <div class="project-card-client">${p.client}</div>
          </div>
          ${Components.badge.status(p.status)}
        </div>
        <div class="project-progress-bar">
          <div class="project-progress-fill" style="width:${p.progress}%;background:${p.color};"></div>
        </div>
        <div class="project-card-footer">
          <div class="project-member-stack">
            ${Array(Math.min(p.members, 4)).fill(0).map((_, i) => {
              const colors = ['#2563EB','#059669','#7C3AED','#EA580C'];
              return `<div class="mini-avatar" style="background:${colors[i % colors.length]};">${String.fromCharCode(65+i)}</div>`;
            }).join('')}
            ${p.members > 4 ? `<div class="mini-avatar" style="background:#64748B;">+${p.members-4}</div>` : ''}
          </div>
          <span style="margin-left:6px;">${p.members}명</span>
          <span style="margin-left:auto;">${p.progress}% 완료</span>
        </div>
        <div style="margin-top:8px;font-size:11px;color:var(--color-text-muted);">PM: ${p.pm} · ${p.endDate}까지</div>
      </div>`).join('');

    $('#page-projects').html(`
      <div class="page-header">
        <h1><i class="ri-folder-3-line" style="color:var(--color-primary);margin-right:6px;"></i>프로젝트 — 포트폴리오 현황</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <span style="font-size:12px;color:var(--color-text-muted);">
            진행중 ${AppData.projects.filter(p => p.status === 'active').length}건
          </span>
        </div>
      </div>
      <div class="page-body">
        <div class="widget-grid widget-grid--3col">${cardsHtml}</div>
      </div>`);
  },

  // =========================================================
  // OC-001/002 조직도
  // =========================================================
  renderOrgChart() {
    const renderNode = (member) => {
      const children = AppData.orgMembers.filter(m =>
        member.reports && member.reports.includes(m.name)
      );
      const childrenHtml = children.length ? `
        <div class="org-children">
          ${children.map(c => renderNode(c)).join('')}
        </div>` : '';

      return `
        <div class="org-node">
          <div class="org-card ${member.id === 'M001' ? 'dept-head' : ''}" data-id="${member.id}">
            <div class="org-card-avatar">${member.name[0]}</div>
            <div class="org-card-name">${member.name}</div>
            <div class="org-card-title">${member.position}</div>
            <div style="margin-top:4px;"><span class="status-dot status-${member.status}" style="display:inline-block;"></span></div>
          </div>
          ${childrenHtml}
        </div>`;
    };

    const root = AppData.orgMembers.find(m => m.id === 'M001');

    $('#page-org').html(`
      <div class="page-header">
        <h1><i class="ri-organization-chart" style="color:var(--color-primary);margin-right:6px;"></i>조직도 — 전사 트리 뷰</h1>
      </div>
      <div class="page-body" style="padding:0;overflow:hidden;height:100%;">
        <div class="master-detail" id="org-split">
          <div class="master-pane" style="overflow:auto;">
            <div class="master-pane-header"><h3>전사 조직도</h3></div>
            <div class="master-pane-body" style="overflow:auto;padding:24px;">
              <div style="display:inline-block;min-width:100%;">
                ${renderNode(root)}
              </div>
            </div>
          </div>
          <div class="detail-pane" id="org-detail-pane">
            <div class="detail-pane-header"><h3>구성원 프로필</h3></div>
            <div class="detail-pane-body">
              <div class="empty-state">
                <div class="empty-state-icon"><i class="ri-user-3-line"></i></div>
                <div class="empty-state-title">구성원을 선택하세요</div>
              </div>
            </div>
          </div>
        </div>
      </div>`);
  },

  renderOrgMemberDetail(member) {
    const teamMembers = AppData.orgMembers.filter(m =>
      m.dept === member.dept && m.id !== member.id
    );

    $('#org-detail-pane').html(`
      <div class="detail-pane-header"><h3>구성원 프로필</h3></div>
      <div class="detail-pane-body">
        <div style="text-align:center;padding:24px 0 16px;">
          <div style="width:64px;height:64px;border-radius:50%;background:linear-gradient(135deg,#38BDF8,#2563EB);display:inline-flex;align-items:center;justify-content:center;color:#fff;font-size:24px;font-weight:800;margin-bottom:12px;">${member.name[0]}</div>
          <div style="font-size:17px;font-weight:800;">${member.name}</div>
          <div style="font-size:12px;color:var(--color-text-muted);">${member.position} · ${member.dept}</div>
          <div style="margin-top:6px;"><span class="status-dot status-${member.status}" style="display:inline-block;margin-right:4px;"></span><span style="font-size:11px;color:var(--color-text-muted);">${member.status === 'online' ? '온라인' : member.status === 'busy' ? '바쁨' : member.status === 'away' ? '자리비움' : '오프라인'}</span></div>
        </div>
        <div style="background:var(--color-surface);border-radius:8px;padding:14px;margin-bottom:16px;">
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;">
            <div>
              <div style="font-size:11px;color:var(--color-text-muted);margin-bottom:3px;">이메일</div>
              <div style="font-size:12px;font-weight:500;">${member.email}</div>
            </div>
            <div>
              <div style="font-size:11px;color:var(--color-text-muted);margin-bottom:3px;">전화번호</div>
              <div style="font-size:12px;font-weight:500;">${member.phone}</div>
            </div>
          </div>
        </div>
        <div style="display:flex;gap:8px;">
          <button class="btn btn--primary btn--sm" style="flex:1;" onclick="Interactions.navigateTo('chat')"><i class="ri-chat-3-line"></i> 메시지</button>
          <button class="btn btn--ghost btn--sm" style="flex:1;"><i class="ri-mail-line"></i> 이메일</button>
        </div>
        ${teamMembers.length ? `
        <div style="margin-top:16px;">
          <div style="font-size:11px;font-weight:700;color:var(--color-text-muted);text-transform:uppercase;margin-bottom:8px;">같은 팀 (${member.dept})</div>
          ${teamMembers.map(m => `
            <div class="compact-list-item org-card" data-id="${m.id}">
              <div style="width:24px;height:24px;border-radius:50%;background:linear-gradient(135deg,#38BDF8,#2563EB);display:flex;align-items:center;justify-content:center;color:#fff;font-size:10px;font-weight:700;">${m.name[0]}</div>
              <span style="font-size:12px;font-weight:600;">${m.name}</span>
              <span style="font-size:11px;color:var(--color-text-muted);">${m.position}</span>
              <span class="status-dot status-${m.status}" style="margin-left:auto;"></span>
            </div>`).join('')}
        </div>` : ''}
      </div>`);
  },

  // =========================================================
  // MS-001 메신저
  // =========================================================
  renderChat() {
    const listHtml = AppData.chatRooms.map(room => `
      <div class="chat-item ${room.id === this.currentChatRoom ? 'active' : ''}" data-id="${room.id}">
        <div class="chat-avatar ${room.type === 'group' ? 'group' : ''}">
          ${room.type === 'group' ? '<i class="ri-team-line" style="font-size:16px;"></i>' : room.name[0]}
        </div>
        <div class="chat-item-info">
          <div class="chat-item-name">${room.name}</div>
          <div class="chat-item-preview">${room.lastMsg}</div>
        </div>
        <div style="display:flex;flex-direction:column;align-items:flex-end;gap:3px;">
          <div class="chat-item-time">${room.time}</div>
          ${room.unread > 0 ? `<div class="chat-unread">${room.unread}</div>` : ''}
        </div>
      </div>`).join('');

    $('#page-chat').html(`
      <div class="page-header">
        <h1><i class="ri-chat-3-line" style="color:var(--color-primary);margin-right:6px;"></i>메신저</h1>
        <button class="btn btn--primary btn--sm" style="margin-left:auto;"><i class="ri-add-line"></i> 새 채팅</button>
      </div>
      <div style="flex:1;overflow:hidden;">
        <div class="chat-layout" style="height:100%;">
          <div class="chat-list-pane">
            <div class="chat-list-header">
              <h3>채팅</h3>
              <div class="chat-search-box">
                <i class="ri-search-line"></i>
                <input type="text" placeholder="검색">
              </div>
            </div>
            <div class="chat-list-body">${listHtml}</div>
          </div>
          <div class="chat-window" id="chat-window-area">
            <div style="display:flex;flex-direction:column;align-items:center;justify-content:center;height:100%;color:var(--color-text-muted);">
              <i class="ri-chat-smile-2-line" style="font-size:48px;opacity:0.3;"></i>
              <div style="margin-top:12px;font-size:13px;">채팅방을 선택하세요</div>
            </div>
          </div>
        </div>
      </div>`);

    // 첫 번째 채팅방 렌더
    setTimeout(() => {
      this.renderChatWindow(this.currentChatRoom);
    }, 50);
  },

  renderChatWindow(roomId) {
    this.currentChatRoom = roomId;
    const room = AppData.chatRooms.find(r => r.id === roomId);
    if (!room) return;

    const msgs = AppData.chatMessages[roomId] || [];
    const msgsHtml = msgs.length ? msgs.map(m => `
      <div class="chat-message ${m.mine ? 'mine' : ''}">
        ${!m.mine ? `<div class="chat-avatar" style="width:28px;height:28px;font-size:11px;flex-shrink:0;">${m.initials}</div>` : ''}
        <div>
          ${!m.mine ? `<div style="font-size:10px;color:var(--color-text-muted);margin-bottom:2px;">${m.sender}</div>` : ''}
          <div class="chat-bubble">${m.text}</div>
          <div class="chat-bubble-time">${m.time}</div>
        </div>
      </div>`).join('') : `<div style="text-align:center;color:var(--color-text-muted);font-size:12px;padding:20px;">대화를 시작해보세요.</div>`;

    $('#chat-window-area').html(`
      <div class="chat-window-header">
        <div class="chat-avatar ${room.type === 'group' ? 'group' : ''}" style="width:30px;height:30px;font-size:12px;">
          ${room.type === 'group' ? '<i class="ri-team-line" style="font-size:14px;"></i>' : room.name[0]}
        </div>
        <div style="flex:1;">
          <div class="chat-window-name">${room.name}</div>
          ${room.type === 'group' ? `<div style="font-size:11px;color:var(--color-text-muted);">${room.members}명</div>` : ''}
        </div>
        <div style="display:flex;gap:6px;">
          <button class="topbar-icon-btn" style="background:none;border-color:var(--color-border);color:var(--color-text-muted);" data-tippy-content="화상통화"><i class="ri-vidicon-line"></i></button>
          <button class="topbar-icon-btn" style="background:none;border-color:var(--color-border);color:var(--color-text-muted);" data-tippy-content="멤버 보기"><i class="ri-user-2-line"></i></button>
        </div>
      </div>
      <div class="chat-messages" id="chat-messages">${msgsHtml}</div>
      <div class="chat-input-area">
        <button style="padding:6px 8px;background:none;border:none;cursor:pointer;color:var(--color-text-muted);" data-tippy-content="파일 첨부"><i class="ri-attachment-2" style="font-size:16px;"></i></button>
        <textarea class="chat-input-box" id="chat-input" placeholder="메시지를 입력하세요 (Enter: 전송)" rows="1"></textarea>
        <button class="btn btn--primary btn--sm" id="btn-chat-send"><i class="ri-send-plane-fill"></i></button>
      </div>`);

    // 스크롤 하단
    const $msgs = $('#chat-messages');
    $msgs.scrollTop($msgs[0] ? $msgs[0].scrollHeight : 0);

    Components.initTooltips();
  },

  // =========================================================
  // CA-001 캘린더
  // =========================================================
  renderCalendar() {
    const month = this.currentCalMonth;
    const startOfMonth = month.startOf('month');
    const endOfMonth = month.endOf('month');
    const startDay = startOfMonth.day(); // 0=일
    const daysInMonth = endOfMonth.date();
    const today = dayjs().format('YYYY-MM-DD');

    let cellsHtml = '';

    // 이전 달 빈 칸
    for (let i = 0; i < startDay; i++) {
      const d = startOfMonth.subtract(startDay - i, 'day');
      cellsHtml += `<div class="calendar-cell other-month" data-date="${d.format('YYYY-MM-DD')}">
        <div class="calendar-date">${d.date()}</div>
      </div>`;
    }

    // 이번 달
    for (let d = 1; d <= daysInMonth; d++) {
      const dateStr = month.date(d).format('YYYY-MM-DD');
      const isToday = dateStr === today;
      const events = AppData.calendarEvents.filter(e => e.date === dateStr);
      const hasMeeting = AppData.meetings.some(m => m.date === dateStr && m.status !== 'past');

      cellsHtml += `
        <div class="calendar-cell ${isToday ? 'today' : ''}" data-date="${dateStr}">
          <div class="calendar-date">${d}</div>
          ${hasMeeting ? `<div class="calendar-event event-blue"><i class="ri-vidicon-line"></i> 회의</div>` : ''}
          ${events.slice(0, 2).map(e => `
            <div class="calendar-event event-${e.type}" data-tippy-content="${e.title}${e.startTime ? ' ' + e.startTime : ''}">
              ${e.title.length > 8 ? e.title.slice(0, 7) + '…' : e.title}
            </div>`).join('')}
          ${events.length > 2 ? `<div class="calendar-event event-${events[2].type}" style="opacity:0.7;">+${events.length - 2}건 더</div>` : ''}
        </div>`;
    }

    // 다음 달
    const totalCells = Math.ceil((startDay + daysInMonth) / 7) * 7;
    const remaining = totalCells - startDay - daysInMonth;
    for (let i = 1; i <= remaining; i++) {
      const d = endOfMonth.add(i, 'day');
      cellsHtml += `<div class="calendar-cell other-month" data-date="${d.format('YYYY-MM-DD')}">
        <div class="calendar-date">${i}</div>
      </div>`;
    }

    const dayLabels = ['일', '월', '화', '수', '목', '금', '토'].map(d =>
      `<div class="calendar-day-label">${d}</div>`).join('');

    $('#page-calendar').html(`
      <div class="page-header">
        <h1><i class="ri-calendar-line" style="color:var(--color-primary);margin-right:6px;"></i>캘린더</h1>
        <div style="display:flex;align-items:center;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm" id="btn-cal-prev"><i class="ri-arrow-left-s-line"></i></button>
          <span style="font-size:15px;font-weight:700;min-width:120px;text-align:center;">${month.format('YYYY년 M월')}</span>
          <button class="btn btn--ghost btn--sm" id="btn-cal-next"><i class="ri-arrow-right-s-line"></i></button>
          <button class="btn btn--ghost btn--sm" id="btn-cal-today">오늘</button>
        </div>
      </div>
      <div class="page-body">
        <div class="calendar-grid" style="max-height:calc(100vh - 180px);">
          ${dayLabels}
          ${cellsHtml}
        </div>
      </div>`);

    Components.initTooltips();
  },

  // =========================================================
  // DR-001 드라이브
  // =========================================================
  renderDrive() {
    const treeHtml = `
      <div class="drive-tree-item active"><i class="ri-folder-fill" style="color:#f59e0b;"></i> 내 드라이브</div>
      <div class="drive-tree-item indent-1"><i class="ri-folder-line" style="color:#94a3b8;"></i> 기술문서</div>
      <div class="drive-tree-item indent-1"><i class="ri-folder-line" style="color:#94a3b8;"></i> 보고서</div>
      <div class="drive-tree-item indent-1"><i class="ri-folder-line" style="color:#94a3b8;"></i> 프로젝트</div>
      <div class="drive-tree-item indent-1"><i class="ri-folder-line" style="color:#94a3b8;"></i> 인사</div>
      <div class="drive-tree-item indent-1"><i class="ri-folder-line" style="color:#94a3b8;"></i> 보안</div>
      <div class="drive-tree-item"><i class="ri-share-line" style="color:#64748B;"></i> 공유 드라이브</div>
      <div class="drive-tree-item"><i class="ri-time-line" style="color:#64748B;"></i> 최근 항목</div>`;

    const filesHtml = AppData.driveFiles.map(f => `
      <div class="drive-file-item" data-id="${f.id}" onclick="Components.toast.info('${f.name} 파일을 열었습니다.')">
        <div class="drive-file-icon">${f.icon}</div>
        <div class="drive-file-name">${f.name}</div>
        <div class="drive-file-size">${f.size}</div>
      </div>`).join('');

    $('#page-drive').html(`
      <div class="page-header">
        <h1><i class="ri-folder-cloud-line" style="color:var(--color-primary);margin-right:6px;"></i>드라이브 — 파일 탐색기</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm"><i class="ri-upload-line"></i> 업로드</button>
          <button class="btn btn--ghost btn--sm"><i class="ri-folder-add-line"></i> 폴더 만들기</button>
        </div>
      </div>
      <div style="flex:1;overflow:hidden;">
        <div class="drive-layout" style="height:100%;">
          <div class="drive-tree">${treeHtml}</div>
          <div class="drive-main">
            <div class="drive-toolbar">
              <span style="font-size:12px;color:var(--color-text-muted);">내 드라이브</span>
              <i class="ri-arrow-right-s-line" style="color:var(--color-text-muted);"></i>
              <span style="font-size:12px;color:var(--color-text);">전체</span>
              <div style="margin-left:auto;display:flex;gap:6px;">
                <button class="btn btn--ghost btn--xs"><i class="ri-grid-line"></i></button>
                <button class="btn btn--ghost btn--xs"><i class="ri-list-check-2"></i></button>
              </div>
            </div>
            <div class="drive-file-grid">${filesHtml}</div>
          </div>
        </div>
      </div>`);
  },

  // =========================================================
  // CT-001 계약 목록
  // =========================================================
  renderContracts() {
    const listHtml = AppData.contracts.map(c => `
      <div class="master-list-item contract-row" data-id="${c.id}">
        <div class="item-title">${c.title}</div>
        <div class="item-meta">
          ${Components.badge.status(c.status)}
          <span>${c.client}</span>
          <span style="margin-left:auto;font-weight:600;">${c.amount}</span>
        </div>
      </div>`).join('');

    $('#page-contracts').html(`
      <div class="page-header">
        <h1><i class="ri-contract-line" style="color:var(--color-primary);margin-right:6px;"></i>계약내역</h1>
        <button class="btn btn--primary btn--sm" style="margin-left:auto;"><i class="ri-add-line"></i> 계약 등록</button>
      </div>
      <div class="page-body" style="padding:0;overflow:hidden;height:100%;">
        <div class="master-detail" id="contracts-split">
          <div class="master-pane">
            <div class="master-pane-header">
              <h3>계약 목록</h3>
              <span style="font-size:11px;color:var(--color-text-muted);">${AppData.contracts.length}건</span>
            </div>
            <div class="master-pane-body">${listHtml}</div>
          </div>
          <div class="detail-pane" id="contract-detail-pane">
            <div class="detail-pane-header"><h3>계약 상세</h3></div>
            <div class="detail-pane-body">
              <div class="empty-state">
                <div class="empty-state-icon"><i class="ri-contract-line"></i></div>
                <div class="empty-state-title">계약을 선택하세요</div>
              </div>
            </div>
          </div>
        </div>
      </div>`);

    setTimeout(() => {
      const first = AppData.contracts[0];
      if (first) {
        $('.contract-row').first().addClass('selected');
        this.renderContractDetail(first);
      }
    }, 100);
  },

  renderContractDetail(ct) {
    $('#contract-detail-pane').html(`
      <div class="detail-pane-header">
        <h3>계약 상세</h3>
        ${Components.badge.status(ct.status)}
      </div>
      <div class="detail-pane-body">
        <h2 style="font-size:14px;font-weight:700;margin-bottom:16px;">${ct.title}</h2>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;">
          ${[
            ['계약 ID', ct.id],
            ['발주처', ct.client],
            ['계약 금액', `<strong style="color:var(--color-primary);">${ct.amount}</strong>`],
            ['PM', ct.pm],
            ['시작일', ct.startDate],
            ['종료일', ct.endDate]
          ].map(([k, v]) => `
            <div style="background:var(--color-surface);padding:10px;border-radius:7px;">
              <div style="font-size:10px;font-weight:700;color:var(--color-text-muted);margin-bottom:3px;">${k}</div>
              <div style="font-size:13px;">${v}</div>
            </div>`).join('')}
        </div>
        <div style="margin-top:16px;display:flex;gap:8px;">
          <button class="btn btn--ghost btn--sm"><i class="ri-download-line"></i> 계약서 다운로드</button>
          <button class="btn btn--ghost btn--sm"><i class="ri-edit-line"></i> 수정</button>
        </div>
      </div>`);
  },

  // =========================================================
  // MG-001 경영 대시보드
  // =========================================================
  renderManagement() {
    $('#page-management').html(`
      <div class="page-header">
        <h1><i class="ri-bar-chart-box-line" style="color:var(--color-primary);margin-right:6px;"></i>경영지원 — 경영 대시보드</h1>
      </div>
      <div class="page-body">
        <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:12px;margin-bottom:16px;">
          <div class="stat-card" style="--stat-color:#2563EB;">
            <div class="stat-label">이번달 매출</div>
            <div class="stat-value" id="mgmt-revenue">89</div>
            <div style="font-size:10px;color:var(--color-text-muted);">백만원 (목표대비 39%)</div>
            <i class="ri-money-dollar-circle-line stat-icon"></i>
          </div>
          <div class="stat-card" style="--stat-color:#059669;">
            <div class="stat-label">전체 인원</div>
            <div class="stat-value" id="mgmt-headcount">47</div>
            <div style="font-size:10px;color:var(--color-text-muted);">명 (정규직 43, 계약직 4)</div>
            <i class="ri-team-line stat-icon"></i>
          </div>
          <div class="stat-card" style="--stat-color:#7C3AED;">
            <div class="stat-label">진행 프로젝트</div>
            <div class="stat-value">6</div>
            <div style="font-size:10px;color:var(--color-text-muted);">건 (계획 2, 완료 2)</div>
            <i class="ri-folder-3-line stat-icon"></i>
          </div>
          <div class="stat-card" style="--stat-color:#EA580C;">
            <div class="stat-label">평균 가동률</div>
            <div class="stat-value">85<span class="stat-unit">%</span></div>
            <div style="font-size:10px;color:var(--color-text-muted);">팀 평균 (목표 80%)</div>
            <i class="ri-pulse-line stat-icon"></i>
          </div>
        </div>

        <div style="display:grid;grid-template-columns:2fr 1fr;gap:16px;">
          <div class="chart-card">
            <div class="chart-card-header">
              <span class="chart-card-title">월별 매출 현황 (최근 6개월)</span>
            </div>
            <div class="chart-card-body">
              <div id="chart-revenue" style="height:240px;"></div>
            </div>
          </div>
          <div class="chart-card">
            <div class="chart-card-header">
              <span class="chart-card-title">팀별 인원 구성</span>
            </div>
            <div class="chart-card-body">
              <div id="chart-headcount" style="height:240px;"></div>
            </div>
          </div>
        </div>

        <div style="margin-top:16px;">
          <div class="chart-card">
            <div class="chart-card-header">
              <span class="chart-card-title">팀별 가동률</span>
            </div>
            <div class="chart-card-body">
              <div id="chart-utilization" style="height:200px;"></div>
            </div>
          </div>
        </div>
      </div>`);

    setTimeout(() => this.renderManagementCharts(), 100);
  },

  renderManagementCharts() {
    if (!window.ApexCharts) return;

    // 매출 차트
    const revenue = AppData.management.monthlyRevenue;
    new ApexCharts(document.getElementById('chart-revenue'), {
      series: [
        { name: '매출', data: revenue.map(r => Math.round(r.revenue / 1000000)) },
        { name: '목표', data: revenue.map(r => Math.round(r.target / 1000000)) }
      ],
      chart: { type: 'bar', height: 240, toolbar: { show: false }, background: 'transparent' },
      colors: ['#2563EB', '#E2E8F0'],
      xaxis: { categories: revenue.map(r => r.month) },
      yaxis: { labels: { formatter: v => `${v}M` } },
      plotOptions: { bar: { columnWidth: '60%', borderRadius: 3 } },
      dataLabels: { enabled: false },
      legend: { position: 'top' },
      tooltip: { y: { formatter: v => `${v}백만원` } }
    }).render();

    // 인원 도넛 차트
    const hc = AppData.management.headcount;
    new ApexCharts(document.getElementById('chart-headcount'), {
      series: [hc.dev, hc.mgmt, hc.design, hc.other],
      labels: ['개발', '경영지원', '디자인', '기타'],
      chart: { type: 'donut', height: 240, background: 'transparent' },
      colors: ['#2563EB', '#059669', '#7C3AED', '#94a3b8'],
      legend: { position: 'bottom' },
      dataLabels: { enabled: true }
    }).render();

    // 가동률 차트
    new ApexCharts(document.getElementById('chart-utilization'), {
      series: [{ name: '가동률', data: AppData.management.utilization.map(u => u.rate) }],
      chart: { type: 'bar', height: 200, toolbar: { show: false }, background: 'transparent' },
      colors: ['#0D9488'],
      xaxis: { categories: AppData.management.utilization.map(u => u.team) },
      yaxis: { min: 0, max: 100, labels: { formatter: v => `${v}%` } },
      plotOptions: { bar: { horizontal: true, borderRadius: 3, dataLabels: { position: 'top' } } },
      dataLabels: { enabled: true, formatter: v => `${v}%`, offsetX: 24 },
      annotations: {
        xaxis: [{ x: 80, borderColor: '#DC2626', strokeDashArray: 4, label: { text: '목표 80%', style: { color: '#DC2626', fontSize: '11px' } } }]
      }
    }).render();
  },

  // =========================================================
  // ER-001 이슈 트래커
  // =========================================================
  renderIssues() {
    const listHtml = AppData.issues.map(issue => `
      <div class="issue-row master-list-item" data-id="${issue.id}" style="flex-direction:column;gap:4px;">
        <div style="display:flex;align-items:center;gap:8px;">
          <span class="issue-id">${issue.id}</span>
          ${Components.badge.status(issue.priority)}
          ${Components.badge.status(issue.status)}
        </div>
        <div class="item-title" style="padding-left:0;">${issue.title}</div>
        <div class="item-meta">
          <span>${issue.project}</span>
          <span>· ${issue.assignee}</span>
          <span style="margin-left:auto;">${issue.created}</span>
        </div>
      </div>`).join('');

    $('#page-issues').html(`
      <div class="page-header">
        <h1><i class="ri-bug-line" style="color:var(--color-primary);margin-right:6px;"></i>이슈 트래커</h1>
        <div style="display:flex;gap:6px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm issue-filter-btn btn--primary" data-filter="all">전체</button>
          <button class="btn btn--ghost btn--sm issue-filter-btn" data-filter="in_progress">진행중</button>
          <button class="btn btn--ghost btn--sm issue-filter-btn" data-filter="todo">예정</button>
          <button class="btn btn--ghost btn--sm issue-filter-btn" data-filter="done">완료</button>
          <button class="btn btn--primary btn--sm"><i class="ri-add-line"></i> 새 이슈</button>
        </div>
      </div>
      <div class="page-body" style="padding:0;overflow:hidden;height:100%;">
        <div class="master-detail" id="issues-split">
          <div class="master-pane">
            <div class="master-pane-header">
              <h3>이슈 목록</h3>
              <span style="font-size:11px;color:var(--color-text-muted);">${AppData.issues.length}건</span>
            </div>
            <div class="master-pane-body" id="issue-list-body">${listHtml}</div>
          </div>
          <div class="detail-pane" id="issue-detail-pane">
            <div class="detail-pane-header"><h3>이슈 상세</h3></div>
            <div class="detail-pane-body">
              <div class="empty-state">
                <div class="empty-state-icon"><i class="ri-bug-line"></i></div>
                <div class="empty-state-title">이슈를 선택하세요</div>
              </div>
            </div>
          </div>
        </div>
      </div>`);

    setTimeout(() => {
      const first = AppData.issues[0];
      if (first) {
        $('.issue-row').first().addClass('selected');
        this.renderIssueDetail(first);
      }
    }, 100);
  },

  renderIssueDetail(issue) {
    $('#issue-detail-pane').html(`
      <div class="detail-pane-header">
        <h3>${issue.id}</h3>
        ${Components.badge.status(issue.priority)}
        ${Components.badge.status(issue.status)}
      </div>
      <div class="detail-pane-body">
        <h2 style="font-size:14px;font-weight:700;margin-bottom:16px;">${issue.title}</h2>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:16px;">
          ${[
            ['담당자', issue.assignee],
            ['프로젝트', issue.project],
            ['등록일', issue.created],
            ['레이블', `<span class="badge badge--default">${issue.label}</span>`]
          ].map(([k, v]) => `
            <div style="background:var(--color-surface);padding:10px;border-radius:7px;">
              <div style="font-size:10px;font-weight:700;color:var(--color-text-muted);margin-bottom:3px;">${k}</div>
              <div style="font-size:13px;">${v}</div>
            </div>`).join('')}
        </div>
        <div style="background:var(--color-surface);border-radius:8px;padding:12px;margin-bottom:16px;">
          <div style="font-size:11px;font-weight:700;color:var(--color-text-muted);margin-bottom:6px;">이슈 설명</div>
          <div style="font-size:13px;color:var(--color-text-secondary);line-height:1.6;">
            해당 이슈에 대한 상세 설명이 여기에 표시됩니다. 재현 방법, 기대 동작, 실제 동작 등을 기록합니다.
          </div>
        </div>
        <div style="display:flex;gap:8px;">
          <button class="btn btn--primary btn--sm"><i class="ri-edit-line"></i> 편집</button>
          <button class="btn btn--ghost btn--sm"><i class="ri-share-line"></i> 공유</button>
          <button class="btn btn--danger btn--sm" style="margin-left:auto;" onclick="Components.toast.warning('이슈가 삭제되었습니다.')"><i class="ri-delete-bin-line"></i></button>
        </div>
      </div>`);
  },

  filterIssues(filter) {
    const filtered = filter === 'all' ? AppData.issues
      : AppData.issues.filter(i => i.status === filter);

    const listHtml = filtered.map(issue => `
      <div class="issue-row master-list-item" data-id="${issue.id}" style="flex-direction:column;gap:4px;">
        <div style="display:flex;align-items:center;gap:8px;">
          <span class="issue-id">${issue.id}</span>
          ${Components.badge.status(issue.priority)}
          ${Components.badge.status(issue.status)}
        </div>
        <div class="item-title" style="padding-left:0;">${issue.title}</div>
        <div class="item-meta"><span>${issue.project}</span><span>· ${issue.assignee}</span><span style="margin-left:auto;">${issue.created}</span></div>
      </div>`).join('');

    $('#issue-list-body').html(listHtml || '<div class="empty-state"><div class="empty-state-icon"><i class="ri-bug-line"></i></div><div class="empty-state-title">이슈가 없습니다</div></div>');
    $('#issue-detail-pane .detail-pane-body').html('<div class="empty-state"><div class="empty-state-icon"><i class="ri-bug-line"></i></div><div class="empty-state-title">이슈를 선택하세요</div></div>');
  },

  // =========================================================
  // VC-001 화상회의
  // =========================================================
  renderMeetings() {
    const today = AppData.meetings.filter(m => m.status === 'today');
    const upcoming = AppData.meetings.filter(m => m.status === 'upcoming');
    const past = AppData.meetings.filter(m => m.status === 'past');

    const renderMeetingCard = (m) => `
      <div class="meeting-card">
        <div class="meeting-time-block">
          <div class="meeting-time">${m.time}</div>
          <div class="meeting-date">${dayjs(m.date).format('M/D')}</div>
        </div>
        <div class="meeting-info">
          <div class="meeting-title">${m.title}</div>
          <div class="meeting-participants">
            <i class="ri-user-line"></i>
            ${m.participants.join(', ')}
            · ${m.duration}분
          </div>
          <div style="font-size:11px;color:var(--color-text-muted);margin-top:3px;">주최: ${m.host}</div>
        </div>
        <div style="display:flex;flex-direction:column;gap:6px;align-items:flex-end;">
          ${m.status === 'today' ? `<button class="btn btn--success btn--sm"><i class="ri-vidicon-line"></i> 참여</button>` : ''}
          ${m.status === 'upcoming' ? `<button class="btn btn--ghost btn--sm"><i class="ri-calendar-line"></i> 일정 확인</button>` : ''}
          ${m.status === 'past' ? `<button class="btn btn--ghost btn--sm" style="opacity:0.5;"><i class="ri-play-circle-line"></i> 녹화</button>` : ''}
        </div>
      </div>`;

    $('#page-meetings').html(`
      <div class="page-header">
        <h1><i class="ri-vidicon-line" style="color:var(--color-primary);margin-right:6px;"></i>화상회의</h1>
        <button class="btn btn--primary btn--sm" style="margin-left:auto;"><i class="ri-add-line"></i> 회의 예약</button>
      </div>
      <div class="page-body">
        ${today.length ? `
        <div style="margin-bottom:16px;">
          <div class="section-divider">오늘 예정된 회의</div>
          <div style="display:flex;flex-direction:column;gap:10px;">${today.map(renderMeetingCard).join('')}</div>
        </div>` : ''}
        ${upcoming.length ? `
        <div style="margin-bottom:16px;">
          <div class="section-divider">예정된 회의</div>
          <div style="display:flex;flex-direction:column;gap:10px;">${upcoming.map(renderMeetingCard).join('')}</div>
        </div>` : ''}
        ${past.length ? `
        <div>
          <div class="section-divider">지난 회의</div>
          <div style="display:flex;flex-direction:column;gap:10px;">${past.map(renderMeetingCard).join('')}</div>
        </div>` : ''}
      </div>`);
  },

  // =========================================================
  // BB-001 게시판 허브
  // =========================================================
  renderBoards() {
    const colors = ['#DBEAFE','#F3E8FF','#FEF3C7','#DCFCE7','#FEE2E2','#E0F2FE'];

    const cardsHtml = AppData.boards.map(b => `
      <div class="board-hub-card" onclick="Components.toast.info('${b.name} 게시판으로 이동합니다.')">
        <div class="board-hub-icon" style="background:${b.color};">${b.icon}</div>
        <div class="board-hub-name">${b.name}</div>
        <div class="board-hub-desc">${b.desc}</div>
        <div class="board-hub-count">
          <i class="ri-file-list-line"></i>
          ${b.postCount}개 글
          ${b.newCount > 0 ? `<span class="badge badge--danger" style="font-size:9px;margin-left:4px;">+${b.newCount}</span>` : ''}
        </div>
      </div>`).join('');

    $('#page-boards').html(`
      <div class="page-header">
        <h1><i class="ri-layout-2-line" style="color:var(--color-primary);margin-right:6px;"></i>게시판 허브</h1>
      </div>
      <div class="page-body">
        <div class="board-hub-grid">${cardsHtml}</div>
      </div>`);
  },

  // =========================================================
  // WS-002 개인 설정
  // =========================================================
  renderSettings() {
    $('#page-settings').html(`
      <div class="page-header">
        <h1><i class="ri-settings-3-line" style="color:var(--color-primary);margin-right:6px;"></i>개인 설정</h1>
        <button class="btn btn--primary btn--sm" style="margin-left:auto;" onclick="Components.toast.success('설정이 저장되었습니다.')">
          <i class="ri-save-line"></i> 저장
        </button>
      </div>
      <div class="page-body">
        <div style="max-width:640px;">

          <!-- 프로필 -->
          <div class="settings-section">
            <div class="settings-section-title">프로필 정보</div>
            <div style="display:flex;align-items:center;gap:16px;padding:12px 0;border-bottom:1px solid var(--color-divider);">
              <div style="width:56px;height:56px;border-radius:50%;background:linear-gradient(135deg,#38BDF8,#2563EB);display:flex;align-items:center;justify-content:center;color:#fff;font-size:22px;font-weight:800;flex-shrink:0;">이</div>
              <div style="flex:1;">
                <div style="font-size:15px;font-weight:700;">${AppData.currentUser.name}</div>
                <div style="font-size:12px;color:var(--color-text-muted);">${AppData.currentUser.email}</div>
              </div>
              <button class="btn btn--ghost btn--sm"><i class="ri-edit-line"></i> 수정</button>
            </div>
            <div class="settings-row">
              <div><div class="settings-label">이름</div></div>
              <input type="text" value="${AppData.currentUser.name}" style="padding:6px 10px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;width:200px;">
            </div>
            <div class="settings-row">
              <div><div class="settings-label">부서/직책</div></div>
              <input type="text" value="${AppData.currentUser.role}" style="padding:6px 10px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;width:200px;">
            </div>
            <div class="settings-row">
              <div><div class="settings-label">연락처</div></div>
              <input type="text" value="${AppData.currentUser.phone}" style="padding:6px 10px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;width:200px;">
            </div>
          </div>

          <!-- 알림 -->
          <div class="settings-section">
            <div class="settings-section-title">알림 설정</div>
            ${[
              ['결재 요청 알림', '새 결재 문서가 도착하면 알림', true],
              ['채팅 메시지 알림', '새 채팅 메시지 알림', true],
              ['프로젝트 알림', '프로젝트 마일스톤/변경 알림', true],
              ['이메일 알림', '중요 알림을 이메일로도 발송', false],
              ['소리 알림', '알림 소리 재생', false]
            ].map(([label, desc, checked]) => `
              <div class="settings-row">
                <div>
                  <div class="settings-label">${label}</div>
                  <div class="settings-desc">${desc}</div>
                </div>
                <label class="toggle-switch">
                  <input type="checkbox" class="settings-toggle" data-label="${label}" ${checked ? 'checked' : ''}>
                  <span class="toggle-slider"></span>
                </label>
              </div>`).join('')}
          </div>

          <!-- 화면/테마 -->
          <div class="settings-section">
            <div class="settings-section-title">화면 설정</div>
            <div class="settings-row">
              <div>
                <div class="settings-label">다크모드</div>
                <div class="settings-desc">어두운 배경 테마로 전환</div>
              </div>
              <label class="toggle-switch">
                <input type="checkbox" id="dark-mode-toggle" class="settings-toggle" data-label="다크모드">
                <span class="toggle-slider"></span>
              </label>
            </div>
            <div class="settings-row">
              <div><div class="settings-label">언어</div></div>
              <select style="padding:6px 10px;border:1px solid var(--color-border);border-radius:6px;font-size:13px;">
                <option selected>한국어</option><option>English</option>
              </select>
            </div>
          </div>

        </div>
      </div>`);

    // 다크모드 토글 연동
    const isDark = document.documentElement.classList.contains('dark');
    $('#dark-mode-toggle').prop('checked', isDark);
    $('#dark-mode-toggle').on('change', function() {
      if ($(this).is(':checked')) {
        document.documentElement.classList.add('dark');
        localStorage.setItem('fde-theme', 'dark');
        Components.toast.info('다크모드가 활성화되었습니다.');
      } else {
        document.documentElement.classList.remove('dark');
        localStorage.setItem('fde-theme', 'light');
        Components.toast.info('라이트모드로 전환되었습니다.');
      }
    });
  },

  // =========================================================
  // WS-003 알림 센터
  // =========================================================
  renderNotifications() {
    const itemsHtml = AppData.notifications.map(n => `
      <div class="notification-item ${n.unread ? 'unread' : ''}" data-id="${n.id}">
        <div class="notification-icon ${n.type}">
          <i class="ri-${n.type === 'approval' ? 'file-list-3' : n.type === 'message' ? 'chat-3' : n.type === 'project' ? 'folder-3' : n.type === 'alert' ? 'alarm-warning' : 'notification-3'}-line"></i>
        </div>
        <div class="notification-content">
          <div class="notification-title">${n.title}</div>
          <div class="notification-body">${n.body}</div>
        </div>
        <div class="notification-time">${n.time}</div>
      </div>`).join('');

    $('#page-notifications').html(`
      <div class="page-header">
        <h1><i class="ri-notification-3-line" style="color:var(--color-primary);margin-right:6px;"></i>알림 센터</h1>
        <div style="display:flex;gap:8px;margin-left:auto;">
          <button class="btn btn--ghost btn--sm" onclick="Components.toast.success('모든 알림을 읽음 처리했습니다.')">
            <i class="ri-check-double-line"></i> 모두 읽음
          </button>
        </div>
      </div>
      <div class="page-body" style="padding:0;">
        <div style="background:var(--color-surface-elevated);border:1px solid var(--color-border);border-radius:10px;overflow:hidden;">
          ${itemsHtml}
        </div>
      </div>`);

    // 클릭 시 읽음 처리
    $(document).on('click', '.notification-item', function() {
      $(this).removeClass('unread');
    });
  },

  // =========================================================
  // pending 페이지 (ap-draft 등 아직 라우팅 안된 화면)
  // =========================================================
  renderApDraftProxy() {
    Interactions.navigateTo('ap-draft') || this.renderApDraft();
  }
};

// =========================================================
// DOM 준비 후 앱 시작
// =========================================================
$(document).ready(function() {
  App.init();
});
