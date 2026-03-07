/* components.js - Reusable UI components */
'use strict';

const UIComponents = {

  /* ===== Toast notifications ===== */
  notyf: null,

  initNotyf() {
    this.notyf = new Notyf({
      duration: 3000,
      position: { x: 'right', y: 'bottom' },
      types: [
        {
          type: 'success',
          background: '#10B981',
          icon: { className: 'ri ri-check-line', tagName: 'i', color: '#fff' }
        },
        {
          type: 'error',
          background: '#EF4444',
          icon: { className: 'ri ri-close-line', tagName: 'i', color: '#fff' }
        },
        {
          type: 'warning',
          background: '#F59E0B',
          icon: { className: 'ri ri-alert-line', tagName: 'i', color: '#fff' }
        }
      ]
    });
  },

  toast(type, message) {
    if (!this.notyf) this.initNotyf();
    if (type === 'warning') {
      this.notyf.open({ type: 'warning', message });
    } else {
      this.notyf[type](message);
    }
  },

  /* ===== Confirm dialog ===== */
  async confirm(opts = {}) {
    const result = await Swal.fire({
      title: opts.title || '확인',
      text: opts.text || '계속하시겠습니까?',
      icon: opts.icon || 'question',
      showCancelButton: true,
      confirmButtonText: opts.confirmText || '확인',
      cancelButtonText: opts.cancelText || '취소',
      confirmButtonColor: opts.danger ? '#EF4444' : '#10B981',
      background: '#1E293B',
      color: '#F1F5F9',
      iconColor: opts.danger ? '#EF4444' : '#10B981',
      customClass: {
        popup: 'swal-dark',
        confirmButton: 'swal-btn-confirm',
        cancelButton: 'swal-btn-cancel'
      }
    });
    return result.isConfirmed;
  },

  /* ===== Badge HTML ===== */
  statusBadge(status) {
    const map = {
      pending:  { cls: 'badge-pending',  text: '심사대기' },
      active:   { cls: 'badge-active',   text: '처리중' },
      done:     { cls: 'badge-done',     text: '완료' },
      rejected: { cls: 'badge-rejected', text: '반려' },
      draft:    { cls: 'badge-draft',    text: '초안' },
      available:{ cls: 'badge-done',     text: '가용' },
      assigned: { cls: 'badge-active',   text: '배정완료' }
    };
    const s = map[status] || { cls: 'badge-draft', text: status };
    return `<span class="badge ${s.cls}">${s.text}</span>`;
  },

  statusBadgeFT(status) {
    const map = {
      pending: { cls: 'badge-pending', text: '배정대기' },
      active:  { cls: 'badge-active',  text: '배정완료' },
      done:    { cls: 'badge-done',    text: '처리완료' }
    };
    const s = map[status] || { cls: 'badge-draft', text: status };
    return `<span class="badge ${s.cls}">${s.text}</span>`;
  },

  /* ===== Avatar color by name ===== */
  avatarColor(name) {
    const colors = [
      '#10B981', '#06B6D4', '#8B5CF6', '#F59E0B',
      '#EF4444', '#3B82F6', '#EC4899', '#14B8A6'
    ];
    let hash = 0;
    for (const c of name) hash = hash * 31 + c.charCodeAt(0);
    return colors[Math.abs(hash) % colors.length];
  },

  /* ===== Render KPI bar ===== */
  renderKpiBar(counts) {
    const items = [
      { key: 'pending',  label: '대기',  dot: 'pending' },
      { key: 'active',   label: '처리중', dot: 'active' },
      { key: 'done',     label: '완료',  dot: 'done' },
      { key: 'rejected', label: '반려',  dot: 'rejected' }
    ];
    const bar = $('#kpi-bar');
    bar.html('');
    items.forEach(item => {
      bar.append(`
        <div class="kpi-item">
          <span class="kpi-dot ${item.dot}"></span>
          <span class="kpi-label">${item.label}</span>
          <span class="kpi-value" data-countup="${counts[item.key]}" id="kpi-${item.key}">0</span>
          <span class="kpi-label">건</span>
        </div>
      `);
    });
  },

  /* ===== CountUp animation ===== */
  animateCountUp(selector) {
    $(selector).each(function() {
      const target = parseInt($(this).data('countup'), 10);
      const el = $(this)[0];
      const CU = window.CountUp || (window.countUp && window.countUp.CountUp);
      if (!CU) return;
      const cu = new CU(el, target, {
        duration: 1.2,
        separator: ',',
        useGrouping: true
      });
      if (!cu.error) cu.start();
    });
  },

  /* ===== Instructor detail panel ===== */
  renderInstructorDetail(inst) {
    const colorBg = UIComponents.avatarColor(inst.name);
    const panel = $('#detail-panel');

    panel.html(`
      <div class="panel-header">
        <div>
          <div class="panel-title">${inst.name} <span style="font-size:12px;color:var(--color-text-muted);">${inst.id}</span></div>
          <div class="panel-subtitle">${inst.field}</div>
        </div>
        <div style="display:flex;gap:8px;align-items:center;">
          ${this.statusBadge(inst.status)}
          <button class="btn btn-ghost btn-sm" id="close-detail-btn" aria-label="패널 닫기">
            <i class="ri-close-line"></i>
          </button>
        </div>
      </div>
      <nav class="tab-nav" role="tablist" aria-label="강사 상세 탭">
        <button class="tab-btn active" data-tab="info"  role="tab" aria-selected="true">기본정보</button>
        <button class="tab-btn"        data-tab="files" role="tab" aria-selected="false">첨부서류</button>
        <button class="tab-btn"        data-tab="hist"  role="tab" aria-selected="false">처리이력</button>
      </nav>
      <div class="tab-content active scroll-area" data-tab-content="info">
        <div class="field-grid">
          <div class="field-item">
            <span class="field-label">이름</span>
            <span class="field-value">${inst.name}</span>
          </div>
          <div class="field-item">
            <span class="field-label">전문분야</span>
            <span class="field-value">${inst.field}</span>
          </div>
          <div class="field-item">
            <span class="field-label">연락처</span>
            <span class="field-value">${inst.phone}</span>
          </div>
          <div class="field-item">
            <span class="field-label">이메일</span>
            <span class="field-value">${inst.email}</span>
          </div>
          <div class="field-item">
            <span class="field-label">등록일</span>
            <span class="field-value">${inst.registeredAt}</span>
          </div>
          <div class="field-item">
            <span class="field-label">상태</span>
            <span class="field-value">${this.statusBadge(inst.status)}</span>
          </div>
          <div class="field-item full">
            <span class="field-label">프로그램 내용</span>
            <span class="field-value">${inst.program}</span>
          </div>
          <div class="field-item full">
            <span class="field-label">주요 경력</span>
            <span class="field-value">${inst.career}</span>
          </div>
          <div class="field-item full">
            <span class="field-label">학력</span>
            <span class="field-value">${inst.education}</span>
          </div>
        </div>
      </div>
      <div class="tab-content scroll-area" data-tab-content="files">
        <div class="file-list">
          ${inst.files.map(f => `
            <div class="file-item">
              <i class="ri-file-pdf-2-line file-icon"></i>
              <div class="file-info">
                <div class="file-name">${f.name}</div>
                <div class="file-meta">${f.size} · ${f.date}</div>
              </div>
              <button class="btn btn-secondary btn-sm" onclick="UIComponents.toast('success', '${f.name} 다운로드 완료')">
                <i class="ri-download-line"></i> 다운로드
              </button>
            </div>
          `).join('')}
        </div>
      </div>
      <div class="tab-content scroll-area" data-tab-content="hist">
        <div class="timeline">
          ${inst.history.map(h => `
            <div class="timeline-item">
              <div class="timeline-line">
                <div class="timeline-dot ${h.status}"></div>
                <div class="timeline-connector"></div>
              </div>
              <div class="timeline-content">
                <div class="timeline-title">${h.step}</div>
                <div class="timeline-time">${h.date} · ${h.actor}</div>
                <div class="timeline-desc">${h.desc}</div>
              </div>
            </div>
          `).join('')}
        </div>
      </div>
      <div class="detail-action-bar">
        ${inst.status === 'pending' || inst.status === 'active' ? `
          <button class="btn btn-primary" data-action="approve" data-id="${inst.id}">
            <i class="ri-check-line"></i> 승인
          </button>
          <button class="btn btn-warning" data-action="supplement" data-id="${inst.id}">
            <i class="ri-edit-line"></i> 보완요청
          </button>
          <button class="btn btn-danger" data-action="reject" data-id="${inst.id}">
            <i class="ri-close-line"></i> 반려
          </button>
        ` : `
          <span class="field-label" style="padding:0 8px;">
            <i class="ri-lock-line"></i> 심사 완료된 건입니다
          </span>
        `}
      </div>
    `);

    panel.addClass('open');
    panel.find('.detail-panel-empty').remove();
  },

  /* ===== Kanban card modal ===== */
  renderTripModal(trip) {
    $('#kanban-modal-title').text(`${trip.school} 수학여행`);
    $('#kanban-modal-body').html(`
      <div class="field-grid">
        <div class="field-item">
          <span class="field-label">학교명</span>
          <span class="field-value">${trip.school}</span>
        </div>
        <div class="field-item">
          <span class="field-label">여행지</span>
          <span class="field-value">${trip.dest}</span>
        </div>
        <div class="field-item">
          <span class="field-label">일정</span>
          <span class="field-value">${trip.dateRange}</span>
        </div>
        <div class="field-item">
          <span class="field-label">담당자</span>
          <span class="field-value">${trip.manager}</span>
        </div>
        <div class="field-item">
          <span class="field-label">접수번호</span>
          <span class="field-value">${trip.id}</span>
        </div>
      </div>
    `);
    $('#kanban-modal').addClass('open');
  }
};
