/* app.js - Page renderers & app initialization */
'use strict';

/* ===== Page Renderers ===== */
const PageRenderers = {

  /* ===== OPS-DASH ===== */
  renderOpsDash() {
    const kpi = AppData.kpi;
    UIComponents.renderKpiBar(kpi);
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    // Module grid
    const grid = $('#ops-module-grid');
    grid.html('');
    AppData.moduleSummary.forEach(m => {
      grid.append(`
        <div class="ops-module-card" data-goto="${m.id}" tabindex="0" role="button" aria-label="${m.label}로 이동">
          <div class="ops-module-card-header">
            <div class="ops-module-icon ${m.color}"><i class="${m.icon}"></i></div>
            <span class="ops-module-count" data-countup="${m.count}">0</span>
          </div>
          <div class="ops-module-label">${m.label}</div>
          <div class="ops-module-sub">
            <i class="ri-arrow-right-line"></i>
            <span>${m.unit} · ${m.sub}</span>
          </div>
        </div>
      `);
    });

    setTimeout(() => UIComponents.animateCountUp('.ops-module-count'), 200);

    // Deadline table
    const tbody = $('#deadline-tbody');
    tbody.html('');
    AppData.deadlines.forEach(d => {
      const urgentCls = d.daysLeft <= 2 ? 'style="color:var(--color-danger)"' : '';
      tbody.append(`
        <tr>
          <td><span class="log-meta-chip"><i class="ri-tag-line"></i> ${d.module}</span></td>
          <td style="font-size:13px;color:var(--color-text-primary);">${d.title}</td>
          <td style="font-size:12px;${urgentCls ? 'color:var(--color-danger)' : 'color:var(--color-text-secondary)'};">${d.due}</td>
          <td><span ${urgentCls} style="font-size:12px;font-weight:600;">D-${d.daysLeft}</span></td>
          <td>${UIComponents.statusBadge(d.status)}</td>
        </tr>
      `);
    });

    // Module card click
    $(document).off('click', '.ops-module-card').on('click', '.ops-module-card', function() {
      const goto = $(this).data('goto');
      Interactions.navigateTo(goto);
    });

    Interactions.reinitTippy();
  },

  /* ===== AFT-LIST ===== */
  renderAftList() {
    UIComponents.renderKpiBar({
      pending: AppData.instructors.filter(i => i.status === 'pending').length,
      active:  AppData.instructors.filter(i => i.status === 'active').length,
      done:    AppData.instructors.filter(i => i.status === 'done').length,
      rejected:AppData.instructors.filter(i => i.status === 'rejected').length
    });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    this._renderInstructorList(AppData.instructors);

    // Search filter
    $(document).off('input', '#aft-search').on('input', '#aft-search', function() {
      const q = $(this).val().toLowerCase();
      const statusVal = $('#aft-status-filter').val();
      PageRenderers._filterInstructors(q, statusVal);
    });

    $(document).off('change', '#aft-status-filter').on('change', '#aft-status-filter', function() {
      const q = $('#aft-search').val().toLowerCase();
      PageRenderers._filterInstructors(q, $(this).val());
    });

    // Row click
    $(document).off('click', '.aft-list-item').on('click', '.aft-list-item', function() {
      const id = $(this).data('id');
      const inst = AppData.instructors.find(i => i.id === id);
      if (!inst) return;

      $('.aft-list-item').removeClass('active');
      $(this).addClass('active');
      UIComponents.renderInstructorDetail(inst);
    });

    // Detail action buttons
    $(document).off('click', '[data-action]').on('click', '[data-action]', function() {
      const action = $(this).data('action');
      const id = $(this).data('id');
      Interactions.handleInstructorAction(action, id);
    });

    // Close detail
    $(document).off('click', '#close-detail-btn').on('click', '#close-detail-btn', function() {
      Interactions.closeDetailPanel();
    });

    // Bulk actions
    $(document).off('click', '.bulk-approve-btn').on('click', '.bulk-approve-btn', async function() {
      const count = $('.aft-list-item input[type="checkbox"]:checked').length;
      const confirmed = await UIComponents.confirm({
        title: `${count}건을 일괄 승인하시겠습니까?`,
        text: '선택한 강사 신청을 모두 승인합니다.',
        icon: 'success', confirmText: '일괄 승인'
      });
      if (confirmed) {
        UIComponents.toast('success', `${count}건이 일괄 승인되었습니다.`);
        $('.aft-list-item input[type="checkbox"]:checked').each(function() {
          const id = $(this).closest('.aft-list-item').data('id');
          const inst = AppData.instructors.find(i => i.id === id);
          if (inst) inst.status = 'done';
        });
        PageRenderers.renderAftList();
      }
    });

    // Excel upload sub-tab
    this._renderExcelUpload();
  },

  _renderInstructorList(list) {
    const ul = $('#aft-list-ul');
    ul.html('');
    if (!list.length) {
      ul.html('<div class="empty-state"><i class="ri-user-search-line"></i><p>검색 결과가 없습니다</p></div>');
      return;
    }
    list.forEach(inst => {
      const bg = UIComponents.avatarColor(inst.name);
      ul.append(`
        <div class="master-list-item aft-list-item" data-id="${inst.id}" tabindex="0" role="listitem" aria-label="${inst.name} ${inst.field}">
          <div class="list-item-avatar" style="background:${bg}">${inst.name[0]}</div>
          <div class="list-item-info">
            <div class="list-item-name">${inst.name} ${UIComponents.statusBadge(inst.status)}</div>
            <div class="list-item-sub">${inst.field} · ${inst.registeredAt}</div>
          </div>
        </div>
      `);
    });
  },

  _filterInstructors(q, status) {
    let list = AppData.instructors;
    if (q) list = list.filter(i => i.name.includes(q) || i.field.includes(q));
    if (status && status !== 'all') list = list.filter(i => i.status === status);
    this._renderInstructorList(list);
  },

  _renderExcelUpload() {
    const container = $('#aft-excel-container');
    if (!container.length) return;
    container.html(`
      <div style="padding:24px;text-align:center;color:var(--color-text-secondary);">
        <i class="ri-file-excel-line" style="font-size:48px;color:var(--color-accent);display:block;margin-bottom:12px;"></i>
        <p style="font-size:14px;margin-bottom:16px;">강사 목록 엑셀 파일을 업로드하세요</p>
        <button class="btn btn-secondary" id="excel-upload-btn">
          <i class="ri-upload-line"></i> 파일 선택
        </button>
        <p style="font-size:11px;color:var(--color-text-muted);margin-top:12px;">.xlsx, .xls 파일만 지원 · 최대 5MB</p>
      </div>
    `);

    $(document).off('click', '#excel-upload-btn').on('click', '#excel-upload-btn', function() {
      UIComponents.toast('success', '엑셀 업로드 기능은 시연용 프로토타입입니다.');
    });
  },

  /* ===== FT-LIST ===== */
  renderFtList() {
    UIComponents.renderKpiBar({
      pending:  AppData.fieldTrips.filter(f => f.status === 'pending').length,
      active:   AppData.fieldTrips.filter(f => f.status === 'active').length,
      done:     AppData.fieldTrips.filter(f => f.status === 'done').length,
      rejected: 0
    });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    const ul = $('#ft-list-ul');
    ul.html('');
    AppData.fieldTrips.forEach(ft => {
      ul.append(`
        <div class="master-list-item ft-list-item" data-id="${ft.id}" tabindex="0">
          <div style="flex:1;min-width:0;">
            <div class="list-item-name">${ft.school} ${UIComponents.statusBadgeFT(ft.status)}</div>
            <div class="list-item-sub">${ft.destination} · ${ft.date} · ${ft.students}명</div>
          </div>
        </div>
      `);
    });

    $(document).off('click', '.ft-list-item').on('click', '.ft-list-item', function() {
      const id = $(this).data('id');
      const ft = AppData.fieldTrips.find(f => f.id === id);
      if (!ft) return;
      $('.ft-list-item').removeClass('active');
      $(this).addClass('active');
      PageRenderers._renderFtDetail(ft);
    });
  },

  _renderFtDetail(ft) {
    const panel = $('#ft-detail-panel');
    panel.html(`
      <div class="panel-header">
        <div>
          <div class="panel-title">${ft.school}</div>
          <div class="panel-subtitle">${ft.id}</div>
        </div>
        ${UIComponents.statusBadgeFT(ft.status)}
      </div>
      <div class="scroll-area" style="flex:1;">
        <div class="field-grid">
          <div class="field-item"><span class="field-label">학교</span><span class="field-value">${ft.school}</span></div>
          <div class="field-item"><span class="field-label">학년</span><span class="field-value">${ft.grade}</span></div>
          <div class="field-item"><span class="field-label">목적지</span><span class="field-value">${ft.destination}</span></div>
          <div class="field-item"><span class="field-label">일정</span><span class="field-value">${ft.date}</span></div>
          <div class="field-item"><span class="field-label">학생 수</span><span class="field-value">${ft.students}명</span></div>
          <div class="field-item"><span class="field-label">안전요원</span><span class="field-value">${ft.safetyCount}명 배정</span></div>
        </div>
        <div style="padding:0 16px 16px;">
          <h4 style="font-size:12px;color:var(--color-text-muted);text-transform:uppercase;letter-spacing:0.4px;margin-bottom:8px;">배정 가능 안전요원</h4>
          ${AppData.safetyStaff.filter(s => s.status === 'available').map(s => `
            <div style="display:flex;align-items:center;gap:8px;padding:8px;background:var(--color-bg-base);border-radius:4px;margin-bottom:6px;">
              <i class="ri-shield-user-line" style="color:var(--color-accent)"></i>
              <div style="flex:1;">
                <div style="font-size:13px;font-weight:500;">${s.name}</div>
                <div style="font-size:11px;color:var(--color-text-muted);">${s.cert} · 경력 ${s.career}</div>
              </div>
              <button class="btn btn-primary btn-sm" onclick="PageRenderers.assignSafety('${s.id}','${ft.id}')">배정</button>
            </div>
          `).join('')}
        </div>
      </div>
    `);
    panel.addClass('open');
  },

  assignSafety(staffId, ftId) {
    const staff = AppData.safetyStaff.find(s => s.id === staffId);
    const ft = AppData.fieldTrips.find(f => f.id === ftId);
    if (!staff || !ft) return;
    staff.status = 'assigned';
    staff.assignedTo = ftId;
    ft.safetyCount++;
    ft.status = 'active';
    UIComponents.toast('success', `${staff.name} 안전요원이 배정되었습니다.`);
    this._renderFtDetail(ft);
  },

  /* ===== TR-LIST: Kanban ===== */
  renderTrKanban() {
    UIComponents.renderKpiBar({
      pending:  AppData.schoolTrips['접수'].length,
      active:   AppData.schoolTrips['배정'].length + AppData.schoolTrips['컨설팅'].length,
      done:     AppData.schoolTrips['완료'].length,
      rejected: 0
    });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    const board = $('#kanban-board');
    board.html('');

    ['접수', '배정', '컨설팅', '완료'].forEach(col => {
      const cards = AppData.schoolTrips[col] || [];
      const colHtml = `
        <div class="kanban-column" data-column="${col}">
          <div class="kanban-column-header">
            <span class="kanban-column-title">${col}</span>
            <span class="kanban-column-count">${cards.length}건</span>
          </div>
          <div class="kanban-cards" data-column="${col}">
            ${cards.map(card => `
              <div class="kanban-card" data-id="${card.id}">
                <div class="kanban-card-school">${card.school}</div>
                <div class="kanban-card-dest"><i class="ri-map-pin-line"></i>${card.dest}</div>
                <div class="kanban-card-date"><i class="ri-calendar-line"></i>${card.dateRange}</div>
                <div class="kanban-card-footer">
                  <div class="kanban-card-manager"><i class="ri-user-line"></i>${card.manager}</div>
                  <span class="badge badge-draft" style="font-size:10px;">${card.id}</span>
                </div>
              </div>
            `).join('')}
          </div>
        </div>
      `;
      board.append(colHtml);
    });

    // Click to open modal
    $(document).off('click', '.kanban-card').on('click', '.kanban-card', function(e) {
      if (e.target.closest('.sortable-drag')) return;
      const id = $(this).data('id');
      let trip = null;
      Object.values(AppData.schoolTrips).forEach(arr => {
        const found = arr.find(t => t.id === id);
        if (found) trip = found;
      });
      if (trip) UIComponents.renderTripModal(trip);
    });

    // Init sortable after DOM is ready
    setTimeout(() => Interactions.initKanban(), 100);
  },

  /* ===== EQ-STOCK ===== */
  renderEqStock() {
    UIComponents.renderKpiBar({
      pending:  AppData.equipmentRentals.filter(r => r.status === 'pending').length,
      active:   AppData.equipmentStock.filter(e => e.available > 0 && (e.available / e.total) <= 0.3).length,
      done:     AppData.equipmentRentals.filter(r => r.status === 'done').length,
      rejected: AppData.equipmentStock.filter(e => e.available === 0).length
    });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    // Stock gauges
    const grid = $('#stock-gauge-grid');
    grid.html('');
    AppData.equipmentStock.forEach(eq => {
      grid.append(Interactions.renderStockGauge(eq));
    });

    // Rental table via Tabulator
    if (Interactions.tables.eq) {
      Interactions.tables.eq.destroy();
    }

    Interactions.tables.eq = new Tabulator('#eq-rental-table', {
      data: AppData.equipmentRentals,
      layout: 'fitColumns',
      pagination: 'local',
      paginationSize: 10,
      columns: [
        { title: '학교명',  field: 'school',    widthGrow: 2 },
        { title: '품목',    field: 'item',      widthGrow: 1 },
        { title: '수량',    field: 'qty',       width: 60, hozAlign: 'right', formatter: (cell) => `${cell.getValue()}개` },
        { title: '대여 시작', field: 'startDate', widthGrow: 1.5 },
        { title: '반납 예정', field: 'endDate',   widthGrow: 1.5 },
        {
          title: '상태',
          field: 'status',
          widthGrow: 1,
          formatter: (cell) => UIComponents.statusBadge(cell.getValue())
        },
        {
          title: '작업',
          formatter: (cell) => {
            const status = cell.getRow().getData().status;
            if (status === 'pending') {
              return `<button class="btn btn-primary btn-sm" onclick="PageRenderers.approveRental('${cell.getRow().getData().id}')"><i class="ri-check-line"></i> 승인</button>
                      <button class="btn btn-danger btn-sm" onclick="PageRenderers.rejectRental('${cell.getRow().getData().id}')" style="margin-left:4px;"><i class="ri-close-line"></i> 반려</button>`;
            }
            return '<span class="badge badge-done">완료</span>';
          },
          widthGrow: 2,
          hozAlign: 'center'
        }
      ]
    });

    Interactions.reinitTippy();
  },

  async approveRental(id) {
    const rental = AppData.equipmentRentals.find(r => r.id === id);
    if (!rental) return;

    const eq = AppData.equipmentStock.find(e => e.name === rental.item);
    if (eq && eq.available < rental.qty) {
      UIComponents.toast('error', `재고 부족: ${rental.item} ${eq.available}개만 가용합니다.`);
      return;
    }

    const confirmed = await UIComponents.confirm({
      title: '대여 승인',
      text: `${rental.school}의 ${rental.item} ${rental.qty}개 대여를 승인합니다.`,
      icon: 'success', confirmText: '승인'
    });
    if (!confirmed) return;

    rental.status = 'done';
    if (eq) { eq.available -= rental.qty; eq.rented += rental.qty; }
    UIComponents.toast('success', '대여 승인 완료');
    this.renderEqStock();
  },

  async rejectRental(id) {
    const rental = AppData.equipmentRentals.find(r => r.id === id);
    if (!rental) return;
    const confirmed = await UIComponents.confirm({
      title: '대여 반려', text: `${rental.school}의 대여 신청을 반려합니다.`,
      icon: 'error', confirmText: '반려', danger: true
    });
    if (!confirmed) return;
    rental.status = 'rejected';
    UIComponents.toast('success', '반려 처리되었습니다.');
    this.renderEqStock();
  },

  /* ===== CARE-SLOT ===== */
  renderCareCalendar() {
    UIComponents.renderKpiBar({
      pending:  2,
      active:   12,
      done:     AppData.careCalendar.blocked.length,
      rejected: 0
    });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);
    Interactions.initCalendar();
  },

  /* ===== ADMIN-USER ===== */
  renderAdminUser() {
    UIComponents.renderKpiBar({
      pending:  AppData.users.filter(u => u.status === 'pending').length,
      active:   AppData.users.filter(u => u.status === 'active').length,
      done:     0,
      rejected: 0
    });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    // User table via Tabulator
    if (Interactions.tables.users) {
      Interactions.tables.users.destroy();
    }

    Interactions.tables.users = new Tabulator('#user-table', {
      data: AppData.users,
      layout: 'fitColumns',
      pagination: 'local',
      paginationSize: 10,
      rowFormatter: (row) => {
        if (row.getData().status === 'pending') {
          row.getElement().classList.add('pending-highlight');
        }
      },
      columns: [
        { title: '이름',  field: 'name',   widthGrow: 1 },
        { title: '이메일',field: 'email',  widthGrow: 3, formatter: (cell) => `<span style="font-size:11px;color:var(--color-text-secondary);">${cell.getValue()}</span>` },
        { title: '역할',  field: 'role',   widthGrow: 1.5 },
        { title: '상태',  field: 'status', widthGrow: 1, formatter: (cell) => UIComponents.statusBadge(cell.getValue()) },
        { title: '가입일',field: 'joined', widthGrow: 1.5 },
        {
          title: '작업',
          formatter: (cell) => {
            const status = cell.getRow().getData().status;
            return status === 'pending'
              ? `<button class="btn btn-primary btn-sm" onclick="PageRenderers.approveUser('${cell.getRow().getData().id}')"><i class="ri-check-line"></i> 승인</button>`
              : `<button class="btn btn-ghost btn-sm"><i class="ri-settings-line"></i></button>`;
          },
          widthGrow: 1, hozAlign: 'center'
        }
      ]
    });

    // Role matrix
    this._renderRoleMatrix();
  },

  _renderRoleMatrix() {
    const modules = [
      { key: 'aft',   label: '방과후' },
      { key: 'ft',    label: '현장체험' },
      { key: 'tr',    label: '수학여행' },
      { key: 'eq',    label: '교구대여' },
      { key: 'care',  label: '돌봄' },
      { key: 'admin', label: '관리' }
    ];
    const activeUsers = AppData.users.filter(u => u.status === 'active');

    let html = `<thead><tr><th>이름</th>${modules.map(m => `<th>${m.label}</th>`).join('')}</tr></thead><tbody>`;
    activeUsers.forEach(u => {
      html += `<tr><td class="user-name">${u.name}</td>`;
      modules.forEach(m => {
        html += `<td><input type="checkbox" ${u.perms[m.key] ? 'checked' : ''} onchange="PageRenderers.togglePerm('${u.id}','${m.key}',this.checked)" aria-label="${u.name} ${m.label} 권한"></td>`;
      });
      html += '</tr>';
    });
    html += '</tbody>';
    $('#role-matrix-table').html(html);
  },

  async approveUser(id) {
    const user = AppData.users.find(u => u.id === id);
    if (!user) return;
    const confirmed = await UIComponents.confirm({
      title: '회원 승인',
      text: `${user.name}(${user.email}) 가입을 승인합니다.`,
      icon: 'success', confirmText: '승인'
    });
    if (!confirmed) return;
    user.status = 'active';
    user.role = '열람자';
    UIComponents.toast('success', `${user.name} 회원이 승인되었습니다.`);
    this.renderAdminUser();
  },

  togglePerm(userId, module, val) {
    const user = AppData.users.find(u => u.id === userId);
    if (user) {
      user.perms[module] = val;
      UIComponents.toast('success', `권한이 수정되었습니다.`);
    }
  },

  /* ===== ADMIN-LOG ===== */
  renderAdminLog() {
    UIComponents.renderKpiBar({ pending: 0, active: 0, done: AppData.auditLog.length, rejected: 0 });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    if (Interactions.tables.log) {
      Interactions.tables.log.destroy();
    }

    Interactions.tables.log = new Tabulator('#audit-log-table', {
      data: AppData.auditLog,
      layout: 'fitColumns',
      pagination: 'local',
      paginationSize: 10,
      columns: [
        { title: '일시',   field: 'datetime', widthGrow: 2 },
        { title: '사용자', field: 'user',     widthGrow: 1 },
        { title: '파일명', field: 'file',     widthGrow: 4, formatter: (cell) => `<span style="font-size:12px;">${cell.getValue()}</span>` },
        { title: '모듈',   field: 'module',   widthGrow: 1, formatter: (cell) => `<span class="log-meta-chip">${cell.getValue()}</span>` },
        { title: 'IP',     field: 'ip',       widthGrow: 1.5, formatter: (cell) => `<span style="font-family:monospace;font-size:11px;color:var(--color-text-muted);">${cell.getValue()}</span>` }
      ]
    });
  },

  /* ===== ADMIN-CONF ===== */
  renderAdminConf() {
    UIComponents.renderKpiBar({ pending: 0, active: 0, done: 0, rejected: 0 });
    const rows = $('#config-rows');
    rows.html('');
    AppData.sysConfig.forEach(cfg => {
      rows.append(`
        <div class="config-inline-row" data-key="${cfg.key}">
          <span class="config-key">${cfg.label}</span>
          <span class="config-val" id="cfgval-${cfg.key}">${cfg.value}</span>
          <button class="btn btn-secondary btn-sm config-edit-btn" data-key="${cfg.key}">
            <i class="ri-pencil-line"></i> 수정
          </button>
        </div>
      `);
    });

    $(document).off('click', '.config-edit-btn').on('click', '.config-edit-btn', function() {
      const key = $(this).data('key');
      const cfg = AppData.sysConfig.find(c => c.key === key);
      const valEl = $(`#cfgval-${key}`);
      const current = cfg.value;
      valEl.html(`<input class="input" style="max-width:320px;" value="${current}" id="cfg-input-${key}">`);
      $(this).text('저장').off('click').on('click', async function() {
        const newVal = $(`#cfg-input-${key}`).val().trim();
        cfg.value = newVal;
        valEl.text(newVal);
        $(this).html('<i class="ri-pencil-line"></i> 수정').off('click');
        // Re-bind
        PageRenderers.renderAdminConf();
        UIComponents.toast('success', '설정이 저장되었습니다.');
      });
    });
  },

  /* ===== FT-SAFETY ===== */
  renderFtSafety() {
    UIComponents.renderKpiBar({
      pending:  AppData.safetyStaff.filter(s => s.status === 'available').length,
      active:   AppData.safetyStaff.filter(s => s.status === 'assigned').length,
      done:     0, rejected: 0
    });
    setTimeout(() => UIComponents.animateCountUp('.kpi-value'), 100);

    if (Interactions.tables.safety) {
      Interactions.tables.safety.destroy();
    }

    Interactions.tables.safety = new Tabulator('#safety-table', {
      data: AppData.safetyStaff,
      layout: 'fitColumns',
      columns: [
        { title: '이름',   field: 'name',           widthGrow: 1 },
        { title: '자격',   field: 'cert',           widthGrow: 2 },
        { title: '경력',   field: 'career',         widthGrow: 1 },
        { title: '가용일', field: 'availableDates',  widthGrow: 1.5 },
        {
          title: '배정 상태',
          field: 'status',
          widthGrow: 1.5,
          formatter: (cell) => {
            const row = cell.getRow().getData();
            const opts = AppData.fieldTrips.filter(f => f.status !== 'done')
              .map(f => `<option value="${f.id}" ${row.assignedTo === f.id ? 'selected' : ''}>${f.school}</option>`)
              .join('');
            return `<select class="safety-inline-select" data-staffid="${row.id}">
              <option value="">-- 미배정 --</option>
              ${opts}
            </select>`;
          }
        }
      ]
    });

    $(document).off('change', '.safety-inline-select').on('change', '.safety-inline-select', function() {
      const staffId = $(this).data('staffid');
      const ftId = $(this).val();
      const staff = AppData.safetyStaff.find(s => s.id === staffId);
      if (!staff) return;
      staff.assignedTo = ftId || null;
      staff.status = ftId ? 'assigned' : 'available';
      UIComponents.toast('success', ftId
        ? `배정 완료: ${AppData.fieldTrips.find(f => f.id === ftId)?.school || ftId}`
        : '배정 해제되었습니다.'
      );
    });
  }
};

/* ===== App Bootstrap ===== */
$(function() {

  // Init notyf
  UIComponents.initNotyf();

  // Init interactions
  Interactions.init();

  // SweetAlert2 dark theme global config
  const SwalDark = Swal.mixin({
    background: '#1E293B',
    color: '#F1F5F9',
    customClass: { popup: 'swal-dark-popup' }
  });

  // Module sub-tab routing within AFT module
  $(document).on('click', '.module-tab-btn', function() {
    const page = $(this).closest('.page-section').attr('id').replace('page-', '');
    const subtab = $(this).data('subtab');

    $(this).siblings('.module-tab-btn').removeClass('active');
    $(this).addClass('active');

    if (page === 'aft') {
      if (subtab === 'list') PageRenderers.renderAftList();
      else if (subtab === 'excel') PageRenderers._renderExcelUpload();
    }
    if (page === 'ft') {
      if (subtab === 'list') PageRenderers.renderFtList();
      else if (subtab === 'safety') PageRenderers.renderFtSafety();
    }
    if (page === 'admin') {
      if (subtab === 'users') PageRenderers.renderAdminUser();
      else if (subtab === 'log') PageRenderers.renderAdminLog();
      else if (subtab === 'conf') PageRenderers.renderAdminConf();
    }
  });

  // Kanban modal close
  $(document).on('click', '#kanban-modal-close, #kanban-modal-backdrop', function(e) {
    if (e.target === this) $('#kanban-modal').removeClass('open');
  });

  // Guide tour button
  $(document).on('click', '#guide-tour-btn', function() {
    Interactions.startTour();
  });

  // Default page: ops-dash
  Interactions.navigateTo('ops-dash');

  // Dayjs locale
  if (window.dayjs) {
    dayjs.locale('ko');
  }
});
