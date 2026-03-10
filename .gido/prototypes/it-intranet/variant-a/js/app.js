/**
 * IT 인트라넷 통합 플랫폼 - 앱 진입점 & 라우팅
 * SPA 방식: data-page 섹션 전환
 */

'use strict';

// =========================================================
// 라우팅 (화면 전환)
// =========================================================
window.navigateTo = function(page) {
  const prevPage = window.APP_STATE.currentPage;
  window.APP_STATE.currentPage = page;

  // 모든 섹션 숨기기
  $('.page-section').removeClass('is-active');

  // 대상 섹션 표시
  const $target = $(`[data-page="${page}"]`);
  if ($target.length) {
    $target.addClass('is-active');
  }

  // 탑바 breadcrumb 업데이트
  updateBreadcrumb(page);

  // 사이드바 레일 활성 업데이트
  updateSidebarActive(page);

  // 사이드 패널 닫기 (화면 전환 시)
  if (page !== prevPage) closeSidePanel();

  // 페이지별 초기화
  initPage(page);
};

const breadcrumbMap = {
  'ws-001': ['내공간', '통합 대시보드'],
  'td-001': ['내할일', '칸반 보드'],
  'td-002': ['내할일', '목록 뷰'],
  'dl-001': ['업무일지', '목록'],
  'dl-002': ['업무일지', '작성/편집'],
  'dl-003': ['업무일지', '상세 보기'],
  'ws-010': ['업무현황', '팀/전사 현황판'],
  'ap-001': ['전자결재', '결재함'],
  'ap-002': ['전자결재', '문서 상세'],
  'ap-003': ['전자결재', '기안 작성'],
  'ap-006': ['전자결재', '감사 로그'],
  'pj-001': ['프로젝트', '포트폴리오 현황'],
  'oc-001': ['조직도', '전사 트리 뷰'],
  'oc-002': ['조직도', '구성원 프로필'],
  'ms-001': ['메신저', '채팅 목록'],
  'ca-001': ['캘린더', '월간 뷰'],
  'dr-001': ['드라이브', '파일 탐색기'],
  'ct-001': ['계약내역', '계약 목록'],
  'mg-001': ['경영지원', '경영 대시보드'],
  'er-001': ['이슈트래커', '이슈 목록'],
  'vc-001': ['화상회의', '회의 목록'],
  'bb-001': ['게시판', '게시판 허브'],
  'ws-002': ['내공간', '개인 설정'],
  'ws-003': ['내공간', '알림 센터']
};

const sectionRailMap = {
  'ws-001': 'workspace', 'ws-002': 'workspace', 'ws-003': 'workspace',
  'td-001': 'todos', 'td-002': 'todos',
  'dl-001': 'worklogs', 'dl-002': 'worklogs', 'dl-003': 'worklogs',
  'ws-010': 'workstatus',
  'ap-001': 'approval', 'ap-002': 'approval', 'ap-003': 'approval', 'ap-006': 'approval',
  'pj-001': 'project',
  'oc-001': 'org', 'oc-002': 'org',
  'ms-001': 'messenger',
  'ca-001': 'calendar',
  'dr-001': 'drive',
  'ct-001': 'contract',
  'mg-001': 'management',
  'er-001': 'issues',
  'vc-001': 'video',
  'bb-001': 'board'
};

function updateBreadcrumb(page) {
  const crumbs = breadcrumbMap[page];
  if (!crumbs) return;
  const html = `
    <span>${crumbs[0]}</span>
    <i class="ri ri-arrow-right-s-line"></i>
    <span class="topbar__breadcrumb-current">${crumbs[1]}</span>
  `;
  $('#topbar-breadcrumb').html(html);
}

function updateSidebarActive(page) {
  const section = sectionRailMap[page];
  if (!section) return;
  if (section !== window.APP_STATE.activeSidebarItem) {
    window.APP_STATE.activeSidebarItem = section;
    $('.rail-item').removeClass('is-active');
    $(`.rail-item[data-section="${section}"]`).addClass('is-active');
    loadSidebarPanel(section);
    $('#sidebar-panel').removeClass('is-closed');
    window.APP_STATE.sidebarPanelOpen = true;
  }
}

// =========================================================
// 페이지별 초기화 (데이터 렌더링)
// =========================================================
function initPage(page) {
  switch (page) {
    case 'ws-001': renderDashboard(); break;
    case 'td-001': renderKanban(); setTimeout(initKanban, 100); break;
    case 'td-002': renderTodoList(); break;
    case 'dl-001': renderWorkLogList(); break;
    case 'dl-002': renderWorkLogForm(); break;
    case 'dl-003': renderWorkLogDetail(); break;
    case 'ws-010': renderWorkStatus(); break;
    case 'ap-001': renderApprovalList(); break;
    case 'ap-002': renderApprovalDetail(); break;
    case 'ap-003': renderApprovalForm(); break;
    case 'ap-006': renderAuditLog(); break;
    case 'pj-001': renderProjects(); break;
    case 'oc-001': renderOrgChart(); break;
    case 'oc-002': renderMemberProfile(); break;
    case 'ms-001': renderMessenger(); break;
    case 'ca-001': renderCalendar(); break;
    case 'dr-001': renderDrive(); break;
    case 'ct-001': renderContracts(); break;
    case 'mg-001': renderManagement(); break;
    case 'er-001': renderIssues(); break;
    case 'vc-001': renderVideoMeetings(); break;
    case 'bb-001': renderBoards(); break;
    case 'ws-002': renderSettings(); break;
    case 'ws-003': renderNotifications(); break;
  }
}

// =========================================================
// 대시보드 렌더링 (WS-001)
// =========================================================
function renderDashboard() {
  const d = APP_DATA;
  const user = d.currentUser;
  const kpi = d.kpi;

  // KPI 카드 CountUp 애니메이션
  setTimeout(() => {
    if (window.CountUp) {
      new CountUp.CountUp('kpi-pending', kpi.pendingApproval, { duration: 1 }).start();
      new CountUp.CountUp('kpi-schedule', kpi.todaySchedules, { duration: 1 }).start();
      new CountUp.CountUp('kpi-progress', kpi.projectProgress, { suffix: '%', duration: 1.2 }).start();
      new CountUp.CountUp('kpi-expiring', kpi.expiringContracts, { duration: 1 }).start();
    }
  }, 200);

  // 결재 대기 목록 렌더링
  const approvalHtml = d.pendingApprovals.map(ap => `
    <div class="approval-item ${ap.urgent ? 'approval-item--urgent' : ''}" data-id="${ap.id}">
      <div class="approval-item__icon">
        <i class="ri ri-file-text-line"></i>
      </div>
      <div class="approval-item__info">
        <div class="approval-item__title">${ap.title}</div>
        <div class="approval-item__meta">${ap.author} (${ap.dept}) · ${ap.type}${ap.amount ? ' · ' + ap.amount : ''}</div>
      </div>
      <div class="approval-item__time">${ap.urgent ? '<span class="badge badge--error">긴급</span>' : ap.createdAt.split(' ')[1]}</div>
    </div>
  `).join('');
  $('#approval-queue').html(approvalHtml);

  // 오늘 일정 렌더링
  const todayEvents = APP_DATA.calendarEvents.slice(0, 4);
  const scheduleHtml = todayEvents.map(ev => `
    <div class="schedule-item">
      <div class="schedule-item__time">${ev.time || '종일'}</div>
      <div class="schedule-item__dot schedule-item__dot--${ev.type === 'primary' ? '' : ev.type === 'warning' ? 'warning' : 'secondary'}"></div>
      <div class="schedule-item__content">
        <div class="schedule-item__title">${ev.title}</div>
        <div class="schedule-item__sub">${ev.location || ''}</div>
      </div>
    </div>
  `).join('');
  $('#today-schedule').html(scheduleHtml);

  // 프로젝트 위험 현황 차트 (ApexCharts)
  setTimeout(() => {
    const el = document.querySelector('#dash-project-chart');
    if (el && el.children.length === 0 && window.ApexCharts) {
      const chart = new ApexCharts(el, {
        chart: { type: 'donut', height: 180, sparkline: { enabled: false } },
        series: [3, 1, 2],
        labels: ['정상', '위험', '완료'],
        colors: ['#059669', '#DC2626', '#9CA3AF'],
        legend: { position: 'bottom', fontSize: '12px' },
        dataLabels: { enabled: false },
        plotOptions: { pie: { donut: { size: '65%' } } }
      });
      chart.render();
    }
  }, 100);

  // 업무 완료율 차트
  setTimeout(() => {
    const el = document.querySelector('#dash-task-chart');
    if (el && el.children.length === 0 && window.ApexCharts) {
      const chart = new ApexCharts(el, {
        chart: { type: 'radialBar', height: 180, sparkline: { enabled: false } },
        series: [Math.round(kpi.completedTasks / kpi.totalTasks * 100)],
        labels: ['완료율'],
        colors: ['#4F46E5'],
        plotOptions: {
          radialBar: {
            hollow: { size: '65%' },
            dataLabels: {
              name: { show: true, fontSize: '12px', offsetY: -4 },
              value: { show: true, fontSize: '20px', fontWeight: '700', offsetY: 4 }
            }
          }
        }
      });
      chart.render();
    }
  }, 100);
}

// =========================================================
// 칸반 보드 렌더링 (TD-001)
// =========================================================
function renderKanban() {
  const cols = [
    { key: 'todo', label: '할일', color: '#6B7280' },
    { key: 'inprogress', label: '진행 중', color: '#4F46E5' },
    { key: 'review', label: '검토', color: '#D97706' },
    { key: 'done', label: '완료', color: '#059669' }
  ];

  const priorityColors = { high: '#DC2626', medium: '#D97706', low: '#6B7280', critical: '#DC2626' };

  const html = cols.map(col => {
    const cards = (APP_DATA.todos[col.key] || []).map(t => `
      <div class="kanban-card" data-id="${t.id}">
        <div class="kanban-card__title">${t.title}</div>
        <div class="kanban-card__meta">
          ${priorityBadge(t.priority)}
          <span class="kanban-card__due ${dayjs(t.due).isBefore(dayjs(), 'day') ? 'kanban-card__due--overdue' : ''}">
            <i class="ri ri-calendar-line"></i> ${formatDate(t.due)}
          </span>
        </div>
        <div style="margin-top: 8px; display:flex; flex-wrap:wrap; gap:4px;">
          ${t.tags.map(tag => `<span class="badge">${tag}</span>`).join('')}
        </div>
      </div>
    `).join('');

    return `
      <div class="kanban-column">
        <div class="kanban-column__header">
          <span style="width:8px;height:8px;border-radius:50%;background:${col.color};flex-shrink:0;"></span>
          <span>${col.label}</span>
          <span class="kanban-column__count">${APP_DATA.todos[col.key].length}</span>
        </div>
        <div class="kanban-column__body" data-col="${col.key}">
          ${cards}
          <button class="kanban-add-btn" onclick="toast('할일 추가 기능입니다.', 'success')">
            <i class="ri ri-add-line"></i> 태스크 추가
          </button>
        </div>
      </div>
    `;
  }).join('');

  $('#kanban-board').html(html);
}

// =========================================================
// 할일 목록 뷰 (TD-002)
// =========================================================
function renderTodoList() {
  const allTodos = [
    ...APP_DATA.todos.todo.map(t => ({ ...t, status: 'todo' })),
    ...APP_DATA.todos.inprogress.map(t => ({ ...t, status: 'inprogress' })),
    ...APP_DATA.todos.review.map(t => ({ ...t, status: 'review' })),
    ...APP_DATA.todos.done.map(t => ({ ...t, status: 'done' }))
  ];

  const statusLabel = { todo: '할일', inprogress: '진행 중', review: '검토', done: '완료' };
  const statusClass = { todo: '', inprogress: 'badge--info', review: 'badge--warning', done: 'badge--success' };

  const rows = allTodos.map(t => `
    <tr class="table__row">
      <td class="table__cell"><input type="checkbox" class="row-checkbox"></td>
      <td class="table__cell">
        <div style="font-weight:500;font-size:13px;">${t.title}</div>
        <div style="font-size:11px;color:var(--color-text-muted);margin-top:2px;">${t.tags.join(', ')}</div>
      </td>
      <td class="table__cell">${priorityBadge(t.priority)}</td>
      <td class="table__cell"><span class="badge ${statusClass[t.status]}">${statusLabel[t.status]}</span></td>
      <td class="table__cell" style="font-size:13px;">${formatDate(t.due)}</td>
      <td class="table__cell">
        <button class="btn btn--ghost btn--sm btn--icon" data-tippy-content="수정"><i class="ri ri-edit-2-line"></i></button>
        <button class="btn btn--ghost btn--sm btn--icon" data-tippy-content="삭제"><i class="ri ri-delete-bin-line"></i></button>
      </td>
    </tr>
  `).join('');

  $('#todo-list-tbody').html(rows);
  initTippy();
}

// =========================================================
// 업무일지 목록 (DL-001)
// =========================================================
function renderWorkLogList() {
  const rows = APP_DATA.workLogs.map(wl => `
    <tr class="table__row">
      <td class="table__cell"><input type="checkbox" class="row-checkbox"></td>
      <td class="table__cell">${formatDate(wl.date)}</td>
      <td class="table__cell worklog-title-cell" style="cursor:pointer;font-weight:500;">${wl.title}</td>
      <td class="table__cell">${wl.workHours}시간</td>
      <td class="table__cell">${statusBadge(wl.status)}</td>
      <td class="table__cell">
        <button class="btn btn--ghost btn--sm" onclick="navigateTo('dl-003')"><i class="ri ri-eye-line"></i> 보기</button>
        <button class="btn btn--ghost btn--sm" onclick="navigateTo('dl-002')"><i class="ri ri-edit-2-line"></i> 수정</button>
      </td>
    </tr>
  `).join('');
  $('#worklog-tbody').html(rows);
}

// =========================================================
// 업무일지 작성 폼 (DL-002)
// =========================================================
function renderWorkLogForm() {
  const today = dayjs().format('YYYY-MM-DD');
  $('#worklog-date').val(today);

  if (window.flatpickr && !$('#worklog-date')[0]._flatpickr) {
    flatpickr('#worklog-date', {
      locale: 'ko',
      dateFormat: 'Y-m-d'
    });
  }
}

// =========================================================
// 업무일지 상세 (DL-003)
// =========================================================
function renderWorkLogDetail() {
  const wl = APP_DATA.workLogs[0];
  $('#wl-detail-date').text(formatDate(wl.date));
  $('#wl-detail-title').text(wl.title);
  $('#wl-detail-hours').text(wl.workHours + '시간');
  $('#wl-detail-status').html(statusBadge(wl.status));
  $('#wl-detail-summary').text(wl.summary);
}

// =========================================================
// 업무현황 (WS-010)
// =========================================================
function renderWorkStatus() {
  const rows = APP_DATA.teamStatus.map(m => `
    <tr class="table__row">
      <td class="table__cell">
        <div style="display:flex;align-items:center;gap:8px;">
          <div class="avatar avatar--sm">${m.name.slice(0, 2)}</div>
          <div>
            <div style="font-weight:500;font-size:13px;">${m.name}</div>
            <div style="font-size:11px;color:var(--color-text-muted);">${m.dept}</div>
          </div>
        </div>
      </td>
      <td class="table__cell">${m.position}</td>
      <td class="table__cell">${workStatusBadge(m.status)}</td>
      <td class="table__cell">
        <div style="display:flex;align-items:center;gap:8px;">
          <div class="progress" style="width:80px;">
            <div class="progress__bar ${m.totalTasks ? (m.completedTasks/m.totalTasks >= 0.8 ? 'progress__bar--success' : m.completedTasks/m.totalTasks >= 0.5 ? '' : 'progress__bar--warning') : ''}"
              style="width:${m.totalTasks ? Math.round(m.completedTasks/m.totalTasks*100) : 0}%"></div>
          </div>
          <span style="font-size:12px;color:var(--color-text-secondary);">${m.completedTasks}/${m.totalTasks}</span>
        </div>
      </td>
      <td class="table__cell">
        ${m.logSubmitted
          ? '<span class="badge badge--success"><i class="ri ri-check-line"></i> 제출</span>'
          : '<span class="badge badge--warning"><i class="ri ri-time-line"></i> 미제출</span>'}
      </td>
    </tr>
  `).join('');
  $('#work-status-tbody').html(rows);

  // 전사 현황 요약 차트
  setTimeout(() => {
    const el = document.querySelector('#work-status-chart');
    if (el && el.children.length === 0 && window.ApexCharts) {
      const submitted = APP_DATA.teamStatus.filter(m => m.logSubmitted).length;
      const total = APP_DATA.teamStatus.length;
      const chart = new ApexCharts(el, {
        chart: { type: 'radialBar', height: 200 },
        series: [Math.round(submitted / total * 100)],
        labels: ['일지 제출률'],
        colors: ['#4F46E5'],
        plotOptions: {
          radialBar: {
            hollow: { size: '65%' },
            dataLabels: {
              name: { fontSize: '13px' },
              value: { fontSize: '22px', fontWeight: '700' }
            }
          }
        }
      });
      chart.render();
    }
  }, 100);
}

// =========================================================
// 전자결재 결재함 (AP-001)
// =========================================================
function renderApprovalList() {
  const rows = APP_DATA.approvals.map(ap => `
    <tr class="table__row approval-row" data-id="${ap.id}" style="cursor:pointer;">
      <td class="table__cell"><input type="checkbox" class="row-checkbox" onclick="event.stopPropagation()"></td>
      <td class="table__cell" style="font-size:12px;color:var(--color-text-muted);">${ap.id}</td>
      <td class="table__cell">
        <div style="font-weight:500;font-size:13px;">${ap.title}${ap.urgent ? ' <span class="badge badge--error" style="font-size:10px;">긴급</span>' : ''}</div>
        <div style="font-size:11px;color:var(--color-text-muted);margin-top:2px;">${ap.type}</div>
      </td>
      <td class="table__cell">${ap.author} <span style="color:var(--color-text-muted);font-size:11px;">(${ap.dept})</span></td>
      <td class="table__cell">${statusBadge(ap.status)}</td>
      <td class="table__cell" style="font-size:13px;">${formatDate(ap.createdAt)}</td>
      <td class="table__cell" style="font-size:13px;">${formatDate(ap.dueDate)}</td>
      <td class="table__cell">
        ${ap.status === 'pending' ? `
          <button class="btn btn--success btn--sm" onclick="event.stopPropagation(); showApprovalModal('approve','${ap.id}','${ap.title}')">승인</button>
          <button class="btn btn--danger btn--sm" onclick="event.stopPropagation(); showApprovalModal('reject','${ap.id}','${ap.title}')">반려</button>
        ` : `<button class="btn btn--ghost btn--sm" onclick="event.stopPropagation(); navigateTo('ap-002')">상세</button>`}
      </td>
    </tr>
  `).join('');
  $('#approval-tbody').html(rows);
}

// =========================================================
// 결재 문서 상세 (AP-002)
// =========================================================
function renderApprovalDetail() {
  const detail = APP_DATA.approvalDetail;

  $('#ap-detail-title').text(detail.title);
  $('#ap-detail-id').text(detail.id);
  $('#ap-detail-type').text(detail.type);
  $('#ap-detail-author').text(`${detail.author.name} (${detail.author.dept} ${detail.author.position})`);
  $('#ap-detail-date').text(detail.createdAt);
  if (detail.amount) $('#ap-detail-amount').text(detail.amount);
  $('#ap-detail-purpose').text(detail.purpose);
  $('#ap-detail-content').text(detail.content);

  // 첨부파일
  const attachHtml = detail.attachments.map(f => `
    <div style="display:flex;align-items:center;gap:8px;padding:8px 12px;background:var(--color-surface-sunken);border-radius:6px;margin-bottom:6px;">
      <i class="ri ri-file-line" style="color:var(--color-primary);"></i>
      <span style="font-size:13px;flex:1;">${f.name}</span>
      <span style="font-size:12px;color:var(--color-text-muted);">${f.size}</span>
      <button class="btn btn--ghost btn--sm btn--icon" data-tippy-content="다운로드"><i class="ri ri-download-line"></i></button>
    </div>
  `).join('');
  $('#ap-detail-attachments').html(attachHtml);

  // 결재선
  const lineHtml = detail.approvalLine.map(step => `
    <div class="approval-step ${step.status === 'completed' ? 'is-completed' : step.status === 'current' ? 'is-current' : ''}">
      <div class="approval-step__avatar">${step.avatar}</div>
      <div class="approval-step__name">${step.name}</div>
      <div class="approval-step__role">${step.role}</div>
      <div class="approval-step__status" style="font-size:10px;margin-top:4px;">
        ${step.status === 'completed' ? `<span class="badge badge--success">완료</span>` : step.status === 'current' ? `<span class="badge badge--warning">대기</span>` : `<span class="badge">미결</span>`}
      </div>
    </div>
  `).join('');
  $('#ap-detail-line').html(lineHtml);

  // 타임라인
  const timelineHtml = detail.history.map(h => `
    <div class="timeline-item">
      <div class="timeline-item__dot ${h.actor === '시스템' ? '' : 'timeline-item__dot--completed'}">
        <i class="ri ri-check-line" style="font-size:9px;"></i>
      </div>
      <div class="timeline-item__header">${h.actor} — ${h.action}</div>
      <div class="timeline-item__time">${h.date}</div>
      ${h.comment ? `<div class="timeline-item__comment">${h.comment}</div>` : ''}
    </div>
  `).join('');
  $('#ap-detail-timeline').html(timelineHtml);

  initTippy();
}

// =========================================================
// 기안 작성 (AP-003)
// =========================================================
function renderApprovalForm() {
  if (window.flatpickr && !$('#ap-form-date')[0]._flatpickr) {
    flatpickr('#ap-form-date', {
      locale: 'ko',
      dateFormat: 'Y-m-d',
      defaultDate: dayjs().format('YYYY-MM-DD')
    });
  }
}

// =========================================================
// 감사 로그 (AP-006)
// =========================================================
function renderAuditLog() {
  const rows = APP_DATA.auditLogs.map(log => `
    <div class="audit-log__row">
      <span>${log.timestamp}</span>
      <span style="color:${log.result === 'fail' ? 'var(--color-error)' : 'var(--color-success)'};">${log.result === 'fail' ? '실패' : '성공'}</span>
      <span>${log.user}</span>
      <span>${log.action} — ${log.target}</span>
      <span style="color:var(--color-text-muted);">${log.ip}</span>
    </div>
  `).join('');
  $('#audit-log-body').html(rows);
}

// =========================================================
// 프로젝트 포트폴리오 (PJ-001)
// =========================================================
function renderProjects() {
  const riskIcon = { low: 'ri-checkbox-circle-line', medium: 'ri-alert-line', high: 'ri-error-warning-line' };
  const riskColor = { low: 'var(--color-success)', medium: 'var(--color-warning)', high: 'var(--color-error)' };

  const cards = APP_DATA.projects.map(pj => `
    <div class="project-card">
      <div class="project-card__header">
        <div class="project-card__icon" style="background:${pj.color}22;color:${pj.color};">
          <i class="ri ri-folder-chart-line"></i>
        </div>
        <div style="flex:1;min-width:0;">
          <div class="project-card__title">${pj.name}</div>
          <div class="project-card__client">${pj.client}</div>
        </div>
        ${statusBadge(pj.status)}
      </div>
      <div class="project-card__progress">
        <div class="project-card__progress-label">
          <span>진행률</span>
          <span>${pj.progress}%</span>
        </div>
        <div class="progress">
          <div class="progress__bar ${pj.progress >= 80 ? 'progress__bar--success' : pj.risk === 'high' ? 'progress__bar--error' : ''}"
            style="width:${pj.progress}%"></div>
        </div>
      </div>
      <div class="project-card__footer">
        <div class="project-card__members">
          ${pj.members.slice(0, 4).map(m => `<div class="avatar avatar--sm">${m}</div>`).join('')}
          ${pj.members.length > 4 ? `<div class="avatar avatar--sm" style="background:var(--color-border);color:var(--color-text-muted);">+${pj.members.length-4}</div>` : ''}
        </div>
        <span style="font-size:11px;color:var(--color-text-muted);margin-left:auto;">PM: ${pj.pm}</span>
        <i class="ri ${riskIcon[pj.risk]}" style="color:${riskColor[pj.risk]};" data-tippy-content="위험도: ${pj.risk === 'low' ? '낮음' : pj.risk === 'medium' ? '보통' : '높음'}"></i>
      </div>
      <div style="font-size:11px;color:var(--color-text-muted);margin-top:8px;">
        ${formatDate(pj.startDate)} ~ ${formatDate(pj.endDate)}
        ${pj.budget ? ` · ${pj.budget}` : ''}
      </div>
    </div>
  `).join('');

  $('#project-grid').html(cards);
  initTippy();

  // 포트폴리오 차트
  setTimeout(() => {
    const el = document.querySelector('#project-status-chart');
    if (el && el.children.length === 0 && window.ApexCharts) {
      const active = APP_DATA.projects.filter(p => p.status === 'active').length;
      const planning = APP_DATA.projects.filter(p => p.status === 'planning').length;
      const completed = APP_DATA.projects.filter(p => p.status === 'completed').length;
      const chart = new ApexCharts(el, {
        chart: { type: 'bar', height: 160, toolbar: { show: false }, sparkline: { enabled: false } },
        series: [{ name: '프로젝트 수', data: [active, planning, completed] }],
        xaxis: { categories: ['진행 중', '계획', '완료'] },
        colors: ['#4F46E5'],
        dataLabels: { enabled: false },
        plotOptions: { bar: { borderRadius: 4 } },
        yaxis: { labels: { style: { fontSize: '11px' } } }
      });
      chart.render();
    }
  }, 100);
}

// =========================================================
// 조직도 (OC-001)
// =========================================================
function renderOrgChart() {
  const html = `
    <div style="overflow:auto;padding:24px;min-height:400px;display:flex;justify-content:center;">
      <div class="org-node" style="display:inline-flex;flex-direction:column;align-items:center;">
        <div class="org-node__card org-node__card--root">
          <div class="org-node__name">㈜테크코프</div>
          <div class="org-node__title">전체 87명</div>
        </div>
        <div style="width:2px;height:24px;background:var(--color-border);"></div>
        <div style="display:flex;gap:32px;position:relative;">
          <div style="position:absolute;top:0;left:50px;right:50px;height:2px;background:var(--color-border);"></div>
          ${[
            { name: '최병철', title: 'CEO', count: '87명', color: 'var(--color-primary)', sub: [] },
            { name: '박태준', title: '기술본부장', count: '45명', color: '#0EA5E9', sub: ['플랫폼개발팀', '인프라팀', 'QA팀'] },
            { name: '김수진', title: '인사팀장', count: '8명', color: '#059669', sub: [] },
            { name: '오세훈', title: '경영지원팀장', count: '12명', color: '#D97706', sub: [] }
          ].map(node => `
            <div style="display:flex;flex-direction:column;align-items:center;padding-top:2px;">
              <div class="org-node__card" style="border-color:${node.color};min-width:130px;" data-name="${node.name}">
                <div class="org-node__name">${node.name}</div>
                <div class="org-node__title">${node.title} · ${node.count}</div>
              </div>
              ${node.sub.length ? `
                <div style="width:2px;height:20px;background:var(--color-border);"></div>
                <div style="display:flex;gap:16px;position:relative;">
                  <div style="position:absolute;top:0;left:25%;right:25%;height:2px;background:var(--color-border);"></div>
                  ${node.sub.map(s => `
                    <div style="padding-top:2px;">
                      <div class="org-node__card" style="min-width:110px;font-size:12px;">
                        <div style="font-size:12px;font-weight:500;">${s}</div>
                      </div>
                    </div>
                  `).join('')}
                </div>
              ` : ''}
            </div>
          `).join('')}
        </div>
      </div>
    </div>
  `;
  $('#org-tree').html(html);
}

// =========================================================
// 구성원 프로필 (OC-002)
// =========================================================
function renderMemberProfile() {
  const m = APP_DATA.orgMembers[2]; // 이준혁
  $('#member-avatar').text(m.avatar);
  $('#member-name').text(m.name);
  $('#member-position').text(`${m.position} · ${m.team}`);
  $('#member-email').text(m.email);
  $('#member-phone').text(m.phone);
  $('#member-join').text(formatDate(m.joinDate));
  $('#member-skills').html(m.skills.map(s => `<span class="chip">${s}</span>`).join(''));
  $('#member-projects').text(m.projects);
  $('#member-task-rate').text(m.taskRate + '%');
}

// =========================================================
// 메신저 (MS-001)
// =========================================================
function renderMessenger() {
  const roomHtml = APP_DATA.chatRooms.map((room, idx) => {
    const typeIcon = { group: 'ri-group-line', direct: 'ri-user-line', project: 'ri-folder-line', announce: 'ri-megaphone-line' };
    return `
      <div class="chat-item ${idx === 1 ? 'is-active' : ''}" data-room="${room.id}">
        <div class="avatar" style="background:${['#4F46E5','#0EA5E9','#059669','#D97706','#DC2626','#7C3AED'][idx % 6]};">
          <i class="ri ${typeIcon[room.type] || 'ri-chat-1-line'}" style="font-size:14px;"></i>
        </div>
        <div class="chat-item__info">
          <div class="chat-item__name">
            ${room.name}
            <span class="chat-item__time">${room.lastTime}</span>
          </div>
          <div class="chat-item__preview">${room.lastMsg}</div>
        </div>
        ${room.unread > 0 ? `<div class="chat-item__unread">${room.unread}</div>` : ''}
      </div>
    `;
  }).join('');
  $('#chat-room-list').html(roomHtml);

  const msgHtml = APP_DATA.chatMessages.map(msg => `
    <div class="chat-msg ${msg.mine ? 'chat-msg--mine' : ''}">
      ${!msg.mine ? `<div class="avatar avatar--sm">${msg.avatar}</div>` : ''}
      <div>
        ${!msg.mine ? `<div style="font-size:11px;color:var(--color-text-muted);margin-bottom:3px;">${msg.sender}</div>` : ''}
        <div class="chat-msg__bubble">${msg.content}</div>
      </div>
      <div class="chat-msg__time">${msg.time}</div>
    </div>
  `).join('');
  $('#chat-messages').html(msgHtml);

  setTimeout(() => {
    const $body = $('#chat-messages');
    if ($body.length) $body.scrollTop($body[0].scrollHeight);
  }, 100);
}

// =========================================================
// 캘린더 (CA-001)
// =========================================================
function renderCalendar() {
  const today = dayjs();
  const firstDay = today.startOf('month').day();
  const daysInMonth = today.daysInMonth();
  const cells = [];

  // 이전 달 빈 셀
  for (let i = 0; i < firstDay; i++) {
    cells.push({ day: today.startOf('month').subtract(firstDay - i, 'day').date(), other: true, date: null });
  }
  // 현재 달
  for (let d = 1; d <= daysInMonth; d++) {
    cells.push({ day: d, other: false, date: today.format(`YYYY-MM-${String(d).padStart(2,'0')}`) });
  }

  const eventsByDate = {};
  APP_DATA.calendarEvents.forEach(ev => {
    const d = ev.date;
    if (!eventsByDate[d]) eventsByDate[d] = [];
    eventsByDate[d].push(ev);
  });

  const cellHtml = cells.map(cell => {
    const isToday = cell.date === today.format('YYYY-MM-DD');
    const events = cell.date ? (eventsByDate[cell.date] || []) : [];
    return `
      <div class="calendar-cell ${isToday ? 'calendar-cell--today' : ''} ${cell.other ? 'calendar-cell--other-month' : ''}" data-date="${cell.date || ''}">
        <div class="calendar-cell__date">${cell.day}</div>
        ${events.slice(0, 2).map(ev => `
          <div class="calendar-event calendar-event--${ev.type}" data-tippy-content="${ev.time ? ev.time + ' ' : ''}${ev.title}${ev.location ? ' · ' + ev.location : ''}">
            ${ev.title}
          </div>
        `).join('')}
      </div>
    `;
  }).join('');

  $('#calendar-cells').html(cellHtml);

  // 다가오는 일정 사이드바
  const upcomingHtml = APP_DATA.calendarEvents.slice(0, 5).map(ev => `
    <div class="schedule-item">
      <div class="schedule-item__time">${ev.time || '종일'}</div>
      <div class="schedule-item__dot ${ev.type === 'warning' ? 'schedule-item__dot--warning' : ev.type === 'secondary' ? 'schedule-item__dot--secondary' : ''}"></div>
      <div class="schedule-item__content">
        <div class="schedule-item__title">${ev.title}</div>
        <div class="schedule-item__sub">${formatDate(ev.date)}${ev.location ? ' · ' + ev.location : ''}</div>
      </div>
    </div>
  `).join('');
  $('#upcoming-events').html(upcomingHtml);

  initTippy();
}

// =========================================================
// 드라이브 (DR-001)
// =========================================================
function renderDrive() {
  const fileHtml = APP_DATA.driveFiles.map(f => `
    <div class="file-card" data-id="${f.id}" data-type="${f.type}">
      <div class="file-card__icon" style="color:${f.color};">
        <i class="ri ${f.icon}"></i>
      </div>
      <div class="file-card__name">${f.name}</div>
      <div class="file-card__size">${f.size || '폴더'}</div>
    </div>
  `).join('');
  $('#drive-file-grid').html(fileHtml);
}

// =========================================================
// 계약내역 (CT-001)
// =========================================================
function renderContracts() {
  const rows = APP_DATA.contracts.map(ct => `
    <tr class="table__row">
      <td class="table__cell"><input type="checkbox" class="row-checkbox"></td>
      <td class="table__cell" style="font-size:12px;color:var(--color-text-muted);">${ct.id}</td>
      <td class="table__cell" style="font-weight:500;font-size:13px;">${ct.title}</td>
      <td class="table__cell">${ct.client}</td>
      <td class="table__cell" style="font-weight:600;">${ct.amount}</td>
      <td class="table__cell" style="font-size:12px;">${formatDate(ct.startDate)} ~ ${formatDate(ct.endDate)}</td>
      <td class="table__cell">${statusBadge(ct.status)}</td>
      <td class="table__cell">
        <span style="font-size:12px;color:${ct.daysLeft <= 30 ? 'var(--color-error)' : 'var(--color-text-muted)'};">
          D-${ct.daysLeft}
        </span>
      </td>
      <td class="table__cell">${ct.manager}</td>
    </tr>
  `).join('');
  $('#contract-tbody').html(rows);
}

// =========================================================
// 경영 대시보드 (MG-001)
// =========================================================
function renderManagement() {
  const kpi = APP_DATA.managementKpi;

  // CountUp
  setTimeout(() => {
    if (window.CountUp) {
      new CountUp.CountUp('mgmt-revenue', 1847, { suffix: '백만원', duration: 1.5 }).start();
      new CountUp.CountUp('mgmt-contracts', 6, { suffix: '건', duration: 1 }).start();
      new CountUp.CountUp('mgmt-employees', 87, { suffix: '명', duration: 1 }).start();
    }
  }, 200);

  // 월별 매출 추이 차트
  setTimeout(() => {
    const el = document.querySelector('#mgmt-revenue-chart');
    if (el && el.children.length === 0 && window.ApexCharts) {
      const chart = new ApexCharts(el, {
        chart: { type: 'area', height: 220, toolbar: { show: false } },
        series: [{ name: '매출 (백만원)', data: [1210, 1380, 1450, 1520, 1630, 1590, 1710, 1680, 1780, 1820, 1790, 1847] }],
        xaxis: { categories: ['4월', '5월', '6월', '7월', '8월', '9월', '10월', '11월', '12월', '1월', '2월', '3월'] },
        colors: ['#4F46E5'],
        fill: { type: 'gradient', gradient: { opacityFrom: 0.3, opacityTo: 0 } },
        stroke: { curve: 'smooth', width: 2 },
        dataLabels: { enabled: false },
        yaxis: { labels: { formatter: v => v.toLocaleString() } }
      });
      chart.render();
    }
  }, 100);

  // 프로젝트 진행률 차트
  setTimeout(() => {
    const el = document.querySelector('#mgmt-project-chart');
    if (el && el.children.length === 0 && window.ApexCharts) {
      const chart = new ApexCharts(el, {
        chart: { type: 'bar', height: 220, toolbar: { show: false } },
        series: [{ name: '진행률', data: APP_DATA.projects.filter(p => p.status === 'active').map(p => p.progress) }],
        xaxis: { categories: APP_DATA.projects.filter(p => p.status === 'active').map(p => p.name.slice(0, 8) + '…') },
        colors: APP_DATA.projects.filter(p => p.status === 'active').map(p => p.risk === 'high' ? '#DC2626' : p.risk === 'medium' ? '#D97706' : '#059669'),
        plotOptions: { bar: { borderRadius: 4, distributed: true } },
        legend: { show: false },
        dataLabels: { enabled: true, formatter: v => v + '%' },
        yaxis: { max: 100 }
      });
      chart.render();
    }
  }, 100);
}

// =========================================================
// 이슈트래커 (ER-001)
// =========================================================
function renderIssues() {
  const typeIcon = { bug: 'ri-bug-line', feature: 'ri-add-circle-line', improvement: 'ri-arrow-up-circle-line' };
  const typeColor = { bug: '#DC2626', feature: '#4F46E5', improvement: '#059669' };

  const rows = APP_DATA.issues.map(issue => `
    <tr class="table__row issue-row" style="cursor:pointer;">
      <td class="table__cell">
        <i class="ri ${typeIcon[issue.type]}" style="color:${typeColor[issue.type]};" data-tippy-content="${issue.type}"></i>
      </td>
      <td class="table__cell" style="font-size:12px;color:var(--color-text-muted);">${issue.id}</td>
      <td class="table__cell" style="font-weight:500;font-size:13px;">${issue.title}</td>
      <td class="table__cell" style="font-size:12px;">${issue.project}</td>
      <td class="table__cell">${priorityBadge(issue.priority)}</td>
      <td class="table__cell">${statusBadge(issue.status)}</td>
      <td class="table__cell">
        <div style="display:flex;align-items:center;gap:6px;">
          <div class="avatar avatar--sm">${issue.assignee.slice(0, 2)}</div>
          <span style="font-size:12px;">${issue.assignee}</span>
        </div>
      </td>
      <td class="table__cell" style="font-size:12px;">${formatDate(issue.dueDate)}</td>
    </tr>
  `).join('');
  $('#issues-tbody').html(rows);
  initTippy();
}

// =========================================================
// 화상회의 (VC-001)
// =========================================================
function renderVideoMeetings() {
  const rows = APP_DATA.videoMeetings.map(vm => `
    <tr class="table__row">
      <td class="table__cell">
        <div style="font-weight:500;font-size:13px;">${vm.title}</div>
        <div style="font-size:11px;color:var(--color-text-muted);margin-top:2px;">주관: ${vm.organizer}</div>
      </td>
      <td class="table__cell" style="font-size:13px;">${vm.time}</td>
      <td class="table__cell" style="font-size:13px;">${vm.duration}분</td>
      <td class="table__cell">${vm.participants}명</td>
      <td class="table__cell">${statusBadge(vm.status)}</td>
      <td class="table__cell">
        ${vm.status !== 'ended' ? `<button class="btn btn--primary btn--sm btn-join-meeting"><i class="ri ri-video-line"></i> 입장</button>` : '<span style="color:var(--color-text-muted);font-size:12px;">종료됨</span>'}
      </td>
    </tr>
  `).join('');
  $('#video-tbody').html(rows);
}

// =========================================================
// 게시판 (BB-001)
// =========================================================
function renderBoards() {
  const cards = APP_DATA.boards.map(b => `
    <div class="card board-card card--interactive" data-id="${b.id}" style="cursor:pointer;">
      <div class="card__body" style="display:flex;align-items:flex-start;gap:12px;">
        <div class="stat-card__icon"><i class="ri ${b.icon}"></i></div>
        <div style="flex:1;">
          <div style="font-weight:600;font-size:14px;margin-bottom:4px;">${b.name}</div>
          <div style="font-size:12px;color:var(--color-text-secondary);">${b.description}</div>
          <div style="display:flex;align-items:center;gap:8px;margin-top:8px;">
            <span style="font-size:12px;color:var(--color-text-muted);">게시글 ${b.posts}개</span>
            ${b.unread > 0 ? `<span class="badge badge--error">새글 ${b.unread}</span>` : ''}
          </div>
        </div>
        <i class="ri ri-arrow-right-line" style="color:var(--color-text-muted);margin-top:2px;"></i>
      </div>
    </div>
  `).join('');
  $('#boards-grid').html(cards);
}

// =========================================================
// 개인 설정 (WS-002)
// =========================================================
function renderSettings() {
  const user = APP_DATA.currentUser;
  $('#settings-name').val(user.name);
  $('#settings-email').val(user.email);
  $('#settings-dept').val(user.dept);
  $('#settings-phone').val(user.phone);
}

// =========================================================
// 알림 센터 (WS-003)
// =========================================================
function renderNotifications() {
  const items = APP_DATA.notifications.map(n => `
    <div class="notification-item ${n.read ? '' : 'is-unread'}">
      <div style="width:36px;height:36px;border-radius:8px;background:var(--color-surface-sunken);display:flex;align-items:center;justify-content:center;flex-shrink:0;">
        <i class="ri ${n.icon}" style="font-size:18px;color:${n.iconColor};"></i>
      </div>
      <div class="notification-item__dot"></div>
      <div class="notification-item__content">
        <div class="notification-item__title">${n.title}</div>
        <div class="notification-item__desc">${n.desc}</div>
      </div>
      <div class="notification-item__time">${n.time}</div>
    </div>
  `).join('');
  $('#notification-list').html(items);
}

// =========================================================
// 앱 부트스트랩
// =========================================================
$(function() {
  // Day.js 한국어 & fromNow 설정
  if (window.dayjs && dayjs.locale) {
    dayjs.locale('ko');
  }

  // 컴포넌트 초기화
  initNotyf();
  initTippy();
  initCommandPalette();
  initDropdowns();
  initDarkModeToggle();
  initInteractions();

  // 프로필 정보 세팅
  const user = APP_DATA.currentUser;
  $('#topbar-user-avatar').text(user.avatar);
  $('#topbar-user-name').text(user.name);
  $('#topbar-user-dept').text(user.dept);
  $('#topbar-notif-count').text(user.unreadNotifications);
  $('#topbar-msg-count').text(user.unreadMessages);
  $('#sidebar-rail-badge-approval').text(user.pendingApprovals);

  // 초기 화면 표시
  window.navigateTo('ws-001');

  // 초기 사이드바 패널 열기
  setTimeout(() => {
    loadSidebarPanel('workspace');
    $('#sidebar-panel').removeClass('is-closed');
    window.APP_STATE.sidebarPanelOpen = true;
    window.APP_STATE.activeSidebarItem = 'workspace';
    $('.rail-item[data-section="workspace"]').addClass('is-active');
  }, 100);

  // 반응형: 사이드 패널 닫기 버튼
  $('#btn-close-side-panel').on('click', closeSidePanel);

  // 기안 작성 폼 제출
  $(document).on('submit', '#ap-form', function(e) {
    e.preventDefault();
    toast('기안 문서가 임시 저장되었습니다.', 'success');
  });

  $(document).on('click', '#btn-ap-submit', function() {
    Swal.fire({
      title: '결재 상신',
      text: '작성한 문서를 결재 상신하시겠습니까?',
      icon: 'question',
      showCancelButton: true,
      confirmButtonText: '상신',
      cancelButtonText: '취소',
      confirmButtonColor: 'var(--color-primary)'
    }).then(result => {
      if (result.isConfirmed) {
        toast('문서가 결재 상신되었습니다.', 'success');
        setTimeout(() => navigateTo('ap-001'), 600);
      }
    });
  });

  // 설정 저장
  $(document).on('click', '#btn-save-settings', function() {
    toast('설정이 저장되었습니다.', 'success');
  });

  // 업무일지 임시저장
  $(document).on('click', '#btn-dl-save', function() {
    toast('업무일지가 임시저장되었습니다.', 'success');
  });

  $(document).on('click', '#btn-dl-submit', function() {
    toast('업무일지가 제출되었습니다.', 'success');
    setTimeout(() => navigateTo('dl-001'), 600);
  });
});
