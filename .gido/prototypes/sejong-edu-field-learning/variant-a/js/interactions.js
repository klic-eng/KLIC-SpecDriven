/* interactions.js - 인터랙션 (호버, 클릭, 상태 변경) */

/* =============================================
   수학여행 신청 (SCR-TOUR-APPLY) - 4단계 스텝 폼
   ============================================= */

let tourStep = 0;
const TOUR_STEPS = [
  { label: '기본정보',   sub: '학교·담당자',   date: null, desc: '기본 정보 입력 단계' },
  { label: '일정 선택',  sub: '날짜·여행지',   date: null, desc: '출발/도착 일정 선택' },
  { label: '참가 인원',  sub: '학생·교사 수',   date: null, desc: '인원 정보 입력' },
  { label: '최종 확인',  sub: '검토·제출',      date: null, desc: '내용 확인 후 제출' },
];

function initTourApply() {
  tourStep = 0;
  renderTourStepper();
  showTourStep(0);

  // 이전/다음 버튼
  $(document).on('click', '#btn-tour-next', function() {
    if (!validateTourStep(tourStep)) return;
    if (tourStep < TOUR_STEPS.length - 1) {
      tourStep++;
      renderTourStepper();
      showTourStep(tourStep);
    }
  });

  $(document).on('click', '#btn-tour-prev', function() {
    if (tourStep > 0) {
      tourStep--;
      renderTourStepper();
      showTourStep(tourStep);
    }
  });

  // 최종 제출
  $(document).on('click', '#btn-tour-submit', function() {
    confirmDialog({
      icon: 'question',
      title: '수학여행 컨설팅 신청',
      html: '<p>입력한 내용으로 신청을 완료하시겠습니까?</p>',
      confirmText: '신청 완료',
      cancelText: '다시 확인',
    }).then(result => {
      if (result.isConfirmed) {
        showSuccess('신청이 완료되었습니다. 신청번호: TR-2026-0052');
        // 완료 화면 표시
        showTourComplete();
      }
    });
  });

  // 요약에서 수정 버튼 클릭
  $(document).on('click', '.js-step-edit', function() {
    const targetStep = parseInt($(this).attr('data-step'), 10);
    tourStep = targetStep;
    renderTourStepper();
    showTourStep(targetStep);
  });

  // Tom Select 초기화
  if (window.TomSelect && !$('#tour-school')[0]?.tomselect) {
    new TomSelect('#tour-school', {
      options: MOCK.schools,
      valueField: 'value',
      labelField: 'label',
      searchField: 'label',
      placeholder: '학교명 검색...',
      maxOptions: 10,
    });
  }

  // Flatpickr 날짜 선택
  if (window.flatpickr) {
    flatpickr('#tour-date-depart', {
      locale: 'ko',
      dateFormat: 'Y-m-d',
      minDate: 'today',
      defaultDate: '2026-05-12',
    });
    flatpickr('#tour-date-return', {
      locale: 'ko',
      dateFormat: 'Y-m-d',
      minDate: 'today',
      defaultDate: '2026-05-14',
    });
  }

  // iMask 전화번호
  if (window.IMask && document.getElementById('tour-phone')) {
    IMask(document.getElementById('tour-phone'), {
      mask: '000-0000-0000',
    });
  }
}

function renderTourStepper() {
  renderStatusStepper(TOUR_STEPS, tourStep, 'tour-stepper');
}

function showTourStep(step) {
  $('.step-panel').removeClass('is-active');
  $(`#tour-step-${step}`).addClass('is-active');

  // 이전/다음/제출 버튼 제어
  $('#btn-tour-prev').prop('disabled', step === 0);
  const isLast = step === TOUR_STEPS.length - 1;
  $('#btn-tour-next').toggle(!isLast);
  $('#btn-tour-submit').toggle(isLast);

  // 마지막 단계: 요약 생성
  if (isLast) {
    buildTourSummary();
  }
}

function validateTourStep(step) {
  // Step 0 검증
  if (step === 0) {
    const school = $('#tour-school').val();
    const manager = $('#tour-manager').val().trim();
    if (!school || !manager) {
      showError('학교명과 담당자명을 입력해주세요.');
      return false;
    }
  }
  return true;
}

function buildTourSummary() {
  const school = $('#tour-school option:selected').text() || MOCK.schools[0].label;
  const manager = $('#tour-manager').val() || '이상원';
  const phone = $('#tour-phone').val() || '010-1234-5678';
  const grade = $('#tour-grade').val() || '6학년';
  const depart = $('#tour-date-depart').val() || '2026-05-12';
  const returnD = $('#tour-date-return').val() || '2026-05-14';
  const dest = $('#tour-dest').val() || '경주';
  const students = $('#tour-students').val() || '142';
  const teachers = $('#tour-teachers').val() || '8';
  const notes = $('#tour-notes').val() || '없음';

  $('#tour-summary').html(`
    <div class="summary-card">
      <div class="summary-section">
        <div class="summary-section__title">
          기본정보
          <button class="btn btn--ghost btn--sm js-step-edit" data-step="0">
            <i class="ri-edit-line"></i> 수정
          </button>
        </div>
        <div class="info-list">
          <div class="info-item"><span class="info-item__label">학교명</span><span class="info-item__value">${school}</span></div>
          <div class="info-item"><span class="info-item__label">담당자</span><span class="info-item__value">${manager}</span></div>
          <div class="info-item"><span class="info-item__label">연락처</span><span class="info-item__value">${phone}</span></div>
          <div class="info-item"><span class="info-item__label">학년</span><span class="info-item__value">${grade}</span></div>
        </div>
      </div>
      <div class="summary-section">
        <div class="summary-section__title">
          일정·여행지
          <button class="btn btn--ghost btn--sm js-step-edit" data-step="1">
            <i class="ri-edit-line"></i> 수정
          </button>
        </div>
        <div class="info-list">
          <div class="info-item"><span class="info-item__label">출발일</span><span class="info-item__value">${depart}</span></div>
          <div class="info-item"><span class="info-item__label">귀교일</span><span class="info-item__value">${returnD}</span></div>
          <div class="info-item"><span class="info-item__label">여행지</span><span class="info-item__value">${dest}</span></div>
        </div>
      </div>
      <div class="summary-section">
        <div class="summary-section__title">
          참가 인원
          <button class="btn btn--ghost btn--sm js-step-edit" data-step="2">
            <i class="ri-edit-line"></i> 수정
          </button>
        </div>
        <div class="info-list">
          <div class="info-item"><span class="info-item__label">학생 수</span><span class="info-item__value">${students}명</span></div>
          <div class="info-item"><span class="info-item__label">교사 수</span><span class="info-item__value">${teachers}명</span></div>
          <div class="info-item"><span class="info-item__label">특이사항</span><span class="info-item__value">${notes}</span></div>
        </div>
      </div>
    </div>
    <div class="info-banner info-banner--info" style="margin-top:16px">
      <i class="ri-information-line info-banner__icon"></i>
      <span>개인정보 수집·이용에 동의합니다. 입력하신 정보는 수학여행 컨설팅 업무에만 사용됩니다.</span>
    </div>
  `);
}

function showTourComplete() {
  const appNo = 'TR-2026-0052';
  $('#scr-tour-apply .step-form-main').html(`
    <div class="completion-card card">
      <div class="completion-icon"><i class="ri-check-fill"></i></div>
      <h2 style="font-size:22px;font-weight:700;margin-bottom:8px">신청이 완료되었습니다</h2>
      <p style="color:#6B7280;font-size:14px">담당자 검토 후 순차적으로 처리됩니다. (영업일 기준 3~5일)</p>
      <div class="completion-number">신청번호: ${appNo}</div>
      <div style="display:flex;gap:12px;justify-content:center;margin-top:16px">
        <button class="btn btn--secondary" onclick="navigateTo('tour-status')">
          <i class="ri-list-check"></i> 신청 현황 보기
        </button>
        <button class="btn btn--primary" onclick="navigateTo('home')">
          <i class="ri-home-4-line"></i> 홈으로
        </button>
      </div>
    </div>
  `);
}

/* =============================================
   수학여행 현황 (SCR-TOUR-STATUS) - Tabulator
   ============================================= */

let tourTable;

function initTourStatus() {
  if (tourTable) {
    tourTable.replaceData(MOCK.tourApplications);
    return;
  }

  tourTable = new Tabulator('#tour-table', {
    data: MOCK.tourApplications,
    layout: 'fitColumns',
    responsiveLayout: 'collapse',
    pagination: true,
    paginationSize: 8,
    locale: 'ko',
    columns: [
      { title: '신청번호',  field: 'id',          width: 150, frozen: true },
      { title: '학교명',    field: 'school',      minWidth: 160 },
      { title: '학년',      field: 'grade',       width: 80  },
      { title: '여행지',    field: 'dest',        width: 100 },
      { title: '신청일',    field: 'applyDate',   width: 120 },
      { title: '출발예정',  field: 'travelDate',  width: 120 },
      { title: '학생 수',   field: 'students',    width: 90,  hozAlign: 'right',
        formatter: (cell) => cell.getValue() + '명' },
      {
        title: '상태', field: 'status', width: 110, hozAlign: 'center',
        formatter: (cell) => {
          const row = cell.getRow().getData();
          return renderStatusBadge(row.status, row.statusLabel);
        }
      },
    ],
    rowClick: function(e, row) {
      const data = row.getData();
      showTourDetail(data);
    },
  });

  // 필터 - 상태별
  $(document).on('change', '#tour-filter-status', function() {
    const val = $(this).val();
    if (val === 'all') {
      tourTable.clearFilter();
    } else {
      tourTable.setFilter('status', '=', val);
    }
  });
}

function showTourDetail(data) {
  const history = MOCK.tourHistory[data.id] || [
    { date: data.applyDate + ' 10:00', status: '신청', desc: '온라인 신청이 접수되었습니다.', done: true },
    { date: '-', status: '접수 검토', desc: '담당자 배정 후 검토가 시작됩니다.', done: false },
    { date: '-', status: '컨설팅 진행', desc: '여행 일정 협의가 진행됩니다.', done: false },
    { date: '-', status: '최종 완료', desc: '처리가 완료됩니다.', done: false },
  ];

  const steps = [
    { label: '신청', sub: '', date: history[0].date, desc: history[0].desc },
    { label: '접수', sub: '', date: history[1]?.date, desc: history[1]?.desc || '' },
    { label: '처리중', sub: '', date: history[2]?.date, desc: history[2]?.desc || '' },
    { label: '완료', sub: '', date: history[3]?.date, desc: history[3]?.desc || '' },
  ];
  const currentStep = history.filter(h => h.done).length - 1;

  $('#tour-detail').html(`
    <div class="detail-panel is-open" id="tour-detail-inner">
      <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:16px">
        <h3 style="font-size:16px;font-weight:700">${data.id} · ${data.school}</h3>
        <button class="btn btn--ghost btn--sm" id="btn-close-detail">
          <i class="ri-close-line"></i> 닫기
        </button>
      </div>
      <div id="tour-detail-stepper"></div>
      <div class="info-list" style="margin-top:16px">
        <div class="info-item"><span class="info-item__label">여행지</span><span class="info-item__value">${data.dest}</span></div>
        <div class="info-item"><span class="info-item__label">출발예정</span><span class="info-item__value">${data.travelDate}</span></div>
        <div class="info-item"><span class="info-item__label">학생 수</span><span class="info-item__value">${data.students}명</span></div>
        <div class="info-item"><span class="info-item__label">상태</span><span class="info-item__value">${renderStatusBadge(data.status, data.statusLabel)}</span></div>
      </div>
      <div style="margin-top:20px">
        <div class="section-title" style="font-size:14px">처리 이력</div>
        <div id="tour-detail-timeline"></div>
      </div>
    </div>
  `);

  renderStatusStepper(steps, Math.max(0, currentStep), 'tour-detail-stepper');
  renderTimeline(history, '#tour-detail-timeline');

  // 닫기
  $(document).on('click', '#btn-close-detail', function() {
    $('#tour-detail').html('');
  });
}

/* =============================================
   강사 인력풀 (SCR-INST-LIST) - Tabulator
   ============================================= */

let instTable;

function initInstList() {
  if (instTable) {
    instTable.replaceData(MOCK.instructors);
    return;
  }

  instTable = new Tabulator('#inst-table', {
    data: MOCK.instructors,
    layout: 'fitColumns',
    pagination: true,
    paginationSize: 8,
    columns: [
      { title: '이름',       field: 'name',       width: 100 },
      { title: '전문분야',   field: 'field',      minWidth: 100 },
      { title: '세부분야',   field: 'subfield',   minWidth: 140 },
      { title: '출강 요일',  field: 'days',       width: 120 },
      { title: '등록일',     field: 'regDate',    width: 120 },
      {
        title: '심사상태', field: 'status', width: 110, hozAlign: 'center',
        formatter: (cell) => {
          const row = cell.getRow().getData();
          return renderStatusBadge(row.status, row.statusLabel);
        }
      },
    ],
    rowClick: function(e, row) {
      const d = row.getData();
      showSuccess(`${d.name} 강사 정보를 확인했습니다.`);
    },
  });

  // 상태 필터
  $(document).on('change', '#inst-filter-status', function() {
    const val = $(this).val();
    if (val === 'all') {
      instTable.clearFilter();
    } else {
      instTable.setFilter('status', '=', val);
    }
  });

  // 검색
  $(document).on('input', '#inst-search', function() {
    const q = $(this).val().trim();
    if (!q) {
      instTable.clearFilter();
    } else {
      instTable.setFilter([
        [
          { field: 'name',     type: 'like', value: q },
          { field: 'field',    type: 'like', value: q },
          { field: 'subfield', type: 'like', value: q },
        ]
      ]);
    }
  });

  // 공지 게시판 렌더
  renderNoticeList([
    { id: 10, title: '[모집] 2026년 1학기 늘봄학교 개인위탁 강사 모집 공고', date: '2026-03-05', author: '방과후팀', views: 1432, pinned: true, category: '모집' },
    { id: 11, title: '강사 등록 서류 안내 (이력서 양식 첨부)', date: '2026-03-01', author: '방과후팀', views: 742, pinned: false, category: '안내' },
    { id: 12, title: '심사 결과 개별 통보 방법 안내', date: '2026-02-25', author: '방과후팀', views: 364, pinned: false, category: '안내' },
  ], '#inst-notice');
}

/* =============================================
   강사 제안서 (SCR-INST-FORM)
   ============================================= */

let isReviewed = false; // 심사완료 여부 시뮬레이션

function initInstForm() {
  // Tom Select 전문분야
  if (window.TomSelect && !$('#inst-field')[0]?.tomselect) {
    new TomSelect('#inst-field', {
      options: [
        { value: '미술·창작', text: '미술·창작' },
        { value: '음악', text: '음악' },
        { value: '체육', text: '체육' },
        { value: '과학·환경', text: '과학·환경' },
        { value: '영어', text: '영어' },
        { value: '수학', text: '수학' },
        { value: '코딩·SW', text: '코딩·SW' },
        { value: '공예', text: '공예' },
        { value: '댄스·무용', text: '댄스·무용' },
      ],
      placeholder: '전문분야 선택',
    });
  }

  // iMask
  if (window.IMask && document.getElementById('inst-phone')) {
    IMask(document.getElementById('inst-phone'), { mask: '000-0000-0000' });
  }

  // FilePond (엑셀 업로드)
  if (window.FilePond && document.querySelector('.inst-filepond')) {
    const pond = FilePond.create(document.querySelector('.inst-filepond'), {
      labelIdle: '파일을 끌어다 놓거나 <span class="filepond--label-action">클릭하여 선택</span>하세요<br><small>xlsx, xls 형식 지원</small>',
      acceptedFileTypes: ['application/vnd.ms-excel', 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet', '.xlsx', '.xls'],
      credits: false,
      onaddfile: (err, file) => {
        if (!err) {
          // SheetJS로 파싱 시뮬레이션
          setTimeout(() => showExcelPreview(), 500);
        }
      },
    });
  }

  // 심사완료 시뮬레이션 토글
  $(document).on('click', '#toggle-review-state', function() {
    isReviewed = !isReviewed;
    applyReviewState(isReviewed);
    $(this).text(isReviewed ? '심사대기 상태로 변경' : '심사완료 상태로 변경');
  });

  applyReviewState(false);
}

function applyReviewState(reviewed) {
  if (reviewed) {
    // 제안서 내용: ReadonlyField로 변경
    $('#inst-program, #inst-grade, #inst-duration, #inst-content').prop('readonly', true)
      .addClass('form-control--readonly');
    $('#inst-review-badge').show();
    $('#inst-edit-notice').show();
  } else {
    $('#inst-program, #inst-grade, #inst-duration, #inst-content').prop('readonly', false)
      .removeClass('form-control--readonly');
    $('#inst-review-badge').hide();
    $('#inst-edit-notice').hide();
  }
}

function showExcelPreview() {
  const data = MOCK.excelPreviewData;
  const rows = data.map(d => `
    <tr>
      <td>${d.name}</td>
      <td>${d.field}</td>
      <td>${d.subfield}</td>
      <td>${d.days}</td>
      <td>${d.phone}</td>
      <td>${d.email}</td>
      <td>${d.career}</td>
    </tr>
  `).join('');
  $('#excel-preview').html(`
    <div class="preview-table-wrap">
      <table class="preview-table">
        <thead>
          <tr><th>이름</th><th>전문분야</th><th>세부분야</th><th>출강요일</th><th>연락처</th><th>이메일</th><th>경력</th></tr>
        </thead>
        <tbody>${rows}</tbody>
      </table>
    </div>
    <div style="margin-top:12px;display:flex;gap:8px;justify-content:flex-end">
      <button class="btn btn--primary btn--sm" id="btn-excel-submit">
        <i class="ri-upload-line"></i> ${data.length}건 최종 등록
      </button>
    </div>
  `);

  $(document).on('click', '#btn-excel-submit', function() {
    confirmDialog({
      title: '엑셀 데이터 등록',
      html: `<p>${data.length}건의 강사 정보를 등록하시겠습니까?</p>`,
      confirmText: '등록',
    }).then(r => {
      if (r.isConfirmed) showSuccess(`${data.length}건이 등록되었습니다.`);
    });
  });
}

/* =============================================
   현장체험 인력풀 (SCR-FIELD-POOL) - Tabulator
   ============================================= */

let fieldSafetyTable, fieldSupportTable;

function initFieldPool() {
  const safetyColumns = [
    { title: '이름',   field: 'name',   width: 100 },
    { title: '연락처', field: 'phone',  width: 130 },
    { title: '자격',   field: 'cert',   minWidth: 180 },
    { title: '경력',   field: 'career', width: 80 },
    { title: '가용 기간', field: 'avail', minWidth: 200 },
    { title: '활동 지역', field: 'region', width: 100 },
  ];

  if (!fieldSafetyTable) {
    fieldSafetyTable = new Tabulator('#field-safety-table', {
      data: MOCK.fieldWorkers.safety,
      layout: 'fitColumns',
      columns: safetyColumns,
    });
  }

  if (!fieldSupportTable) {
    fieldSupportTable = new Tabulator('#field-support-table', {
      data: MOCK.fieldWorkers.support,
      layout: 'fitColumns',
      columns: safetyColumns,
    });
  }
}

/* =============================================
   정보 공개방 (SCR-FIELD-BOARD)
   ============================================= */

function initFieldBoard() {
  renderNoticeList(MOCK.fieldBoard.pre, '#field-board-pre');
  renderNoticeList(MOCK.fieldBoard.post, '#field-board-post');

  // 게시글 클릭 상세 보기
  $(document).on('click', '#field-board-pre .notice-item, #field-board-post .notice-item', function() {
    const title = $(this).find('.notice-item__title').text();
    const author = $(this).find('.notice-item__meta span:first').text();
    const date = $(this).find('.notice-item__meta span:eq(2)').text();

    Swal.fire({
      title: title,
      html: `
        <div style="text-align:left">
          <p style="font-size:13px;color:#6B7280;margin-bottom:16px">${author} · ${date}</p>
          <p style="color:#111827;line-height:1.7">
            안녕하십니까? 세종특별자치시 교육지원청입니다.<br><br>
            현장체험학습 관련 안내사항을 공지드립니다.<br>
            추가 문의사항은 담당 부서로 연락 바랍니다.<br><br>
            감사합니다.
          </p>
        </div>
      `,
      confirmButtonText: '닫기',
      confirmButtonColor: 'var(--color-primary)',
      width: '640px',
    });
  });

  // 글쓰기 버튼 (교직원만)
  if (MOCK.currentUser.role === 'teacher' || MOCK.currentUser.role === 'admin') {
    $('.board-write-btn-wrap').show();
  } else {
    $('.board-write-btn-wrap').hide();
  }
}

/* =============================================
   교구 대여 신청 (SCR-RENT-APPLY) - 3단계
   ============================================= */

let rentStep = 0;
let selectedInventory = null;

function initRentApply() {
  rentStep = 0;
  renderInventoryCards(MOCK.inventory, '#rent-inventory');

  // 재고 카드 선택
  $(document).on('click', '.inventory-card:not(.is-empty)', function() {
    $('.inventory-card').removeClass('is-selected');
    $(this).addClass('is-selected');
    selectedInventory = $(this).attr('data-id');
  });

  // Step 이동 버튼
  $(document).on('click', '#btn-rent-next', function() {
    if (rentStep === 0 && !selectedInventory) {
      showError('품목을 선택해주세요.');
      return;
    }
    if (rentStep < 2) {
      rentStep++;
      showRentStep(rentStep);
    }
  });

  $(document).on('click', '#btn-rent-prev', function() {
    if (rentStep > 0) {
      rentStep--;
      showRentStep(rentStep);
    }
  });

  $(document).on('click', '#btn-rent-submit', function() {
    confirmDialog({
      title: '교구·악기 대여 신청',
      html: '<p>대여 신청을 완료하시겠습니까?</p>',
      confirmText: '신청',
    }).then(r => {
      if (r.isConfirmed) {
        showSuccess('대여 신청이 완료되었습니다. RN-2026-0141');
        navigateTo('rent-status');
      }
    });
  });

  // Tom Select - 학교 선택
  if (window.TomSelect && !$('#rent-school')[0]?.tomselect) {
    new TomSelect('#rent-school', {
      options: MOCK.schools,
      valueField: 'value',
      labelField: 'label',
      searchField: 'label',
      placeholder: '학교 검색...',
    });
  }

  // Flatpickr 대여 기간
  if (window.flatpickr) {
    flatpickr('#rent-period', {
      locale: 'ko',
      mode: 'range',
      dateFormat: 'Y-m-d',
      minDate: 'today',
    });
  }

  showRentStep(0);
}

function showRentStep(step) {
  $('.rent-step-panel').removeClass('is-active');
  $(`#rent-step-${step}`).addClass('is-active');

  $('#btn-rent-prev').prop('disabled', step === 0);
  const isLast = step === 2;
  $('#btn-rent-next').toggle(!isLast);
  $('#btn-rent-submit').toggle(isLast);

  if (step === 2) {
    buildRentSummary();
  }
}

function buildRentSummary() {
  const inv = MOCK.inventory.find(i => i.id === selectedInventory) || MOCK.inventory[0];
  const school = $('#rent-school option:selected').text() || MOCK.schools[0].label;
  const period = $('#rent-period').val() || '2026-03-15 ~ 2026-03-28';
  const qty = $('#rent-qty').val() || '2';

  // 충돌 확인 - 샘플: 바이올린이면 경고
  const hasConflict = inv && inv.name === '바이올린';

  $('#rent-summary').html(`
    ${hasConflict ? `
    <div class="conflict-warning">
      <i class="ri-error-warning-line conflict-warning__icon"></i>
      <div>
        <strong>대여 충돌 주의</strong><br>
        <span style="font-size:13px">세종한솔초등학교에서 해당 기간 ${inv.name} 3대를 이미 대여 중입니다.</span>
      </div>
    </div>
    ` : ''}
    <div class="summary-card">
      <div class="summary-section">
        <div class="summary-section__title">대여 정보</div>
        <div class="info-list">
          <div class="info-item"><span class="info-item__label">품목</span><span class="info-item__value">${inv ? inv.icon + ' ' + inv.name : '-'}</span></div>
          <div class="info-item"><span class="info-item__label">학교</span><span class="info-item__value">${school}</span></div>
          <div class="info-item"><span class="info-item__label">대여기간</span><span class="info-item__value">${period}</span></div>
          <div class="info-item"><span class="info-item__label">수량</span><span class="info-item__value">${qty}개</span></div>
        </div>
      </div>
    </div>
    <div class="info-banner info-banner--warning" style="margin-top:12px">
      <i class="ri-information-line info-banner__icon"></i>
      <span>기존 공문 방식 신청은 <strong>교육지원청 시설관리팀</strong>(044-000-0000)으로 문의하세요.</span>
    </div>
  `);
}

/* =============================================
   대여 현황 (SCR-RENT-STATUS) - Tabulator
   ============================================= */

let rentStatusTable;

function initRentStatus() {
  // 재고 카드 렌더
  renderInventoryCards(MOCK.inventory, '#rent-status-inventory');

  if (rentStatusTable) {
    rentStatusTable.replaceData(MOCK.rentals);
    return;
  }

  rentStatusTable = new Tabulator('#rent-status-table', {
    data: MOCK.rentals,
    layout: 'fitColumns',
    pagination: true,
    paginationSize: 8,
    columns: [
      { title: '신청번호', field: 'id',    width: 150, frozen: true },
      { title: '학교',     field: 'school', minWidth: 160 },
      { title: '품목',     field: 'item',   width: 140 },
      { title: '수량',     field: 'qty',    width: 70, hozAlign: 'center',
        formatter: c => c.getValue() + '개' },
      { title: '대여 시작', field: 'from', width: 120 },
      { title: '반납 예정', field: 'to',   width: 120 },
      {
        title: '상태', field: 'status', width: 110, hozAlign: 'center',
        formatter: (cell) => {
          const d = cell.getRow().getData();
          return renderStatusBadge(d.status, d.statusLabel);
        }
      },
    ],
  });
}

/* =============================================
   돌봄교실 예약 (SCR-CARE-RESERVE)
   ============================================= */

let careSelectedDate = null;
let careSelectedTime = null;

function initCareReserve() {
  // 이미 초기화된 경우 스킵
  if ($('#care-flatpickr-wrap .flatpickr-calendar').length > 0) return;

  if (window.flatpickr) {
    // 인라인 캘린더를 위한 더미 input 생성
    const $wrap = $('#care-flatpickr-wrap');
    $wrap.empty();
    const $dummyInput = $('<input type="text" style="height:0;opacity:0;position:absolute;pointer-events:none">');
    $wrap.append($dummyInput);

    flatpickr($dummyInput[0], {
      locale: 'ko',
      inline: true,
      minDate: 'today',
      disable: MOCK.careUnavailableDates,
      disableMobile: true,
      onDayCreate: function(dObj, dStr, fp, dayElem) {
        const dateStr = dayjs(dayElem.dateObj).format('YYYY-MM-DD');
        if (MOCK.careUnavailableDates.includes(dateStr)) {
          dayElem.style.backgroundColor = '#F3F4F6';
          dayElem.style.color = '#9CA3AF';
          if (window.tippy) {
            tippy(dayElem, {
              content: '관리자가 설정한 예약 불가 기간',
              placement: 'top',
            });
          }
        }
      },
      onChange: function(selectedDates, dateStr) {
        careSelectedDate = dateStr;
        $('#care-selected-date').text(dateStr);
        $('#care-time-section').show();
        $('.time-slot-btn').removeClass('is-selected');
        careSelectedTime = null;
        $('#care-reservation-form').hide();
      },
    });
  }

  // 시간대 선택
  $(document).on('click', '.time-slot-btn:not(.is-disabled)', function() {
    $('.time-slot-btn').removeClass('is-selected');
    $(this).addClass('is-selected');
    careSelectedTime = $(this).text();
    $('#care-reservation-form').show();
  });

  // 예약 제출
  $(document).on('click', '#btn-care-submit', function() {
    const student = $('#care-student').val().trim();
    const grade = $('#care-grade').val().trim();
    if (!student || !grade) {
      showError('학생명과 학년을 입력해주세요.');
      return;
    }

    confirmDialog({
      title: '돌봄교실 예약',
      html: `<p><strong>${careSelectedDate}</strong> ${careSelectedTime} 예약을 신청하시겠습니까?</p>`,
      confirmText: '예약 신청',
    }).then(r => {
      if (r.isConfirmed) {
        showSuccess('예약이 신청되었습니다.');
        $('#care-reservation-form').hide();
        $('#care-time-section').hide();
        $('#care-selected-date').text('날짜를 선택해주세요');
      }
    });
  });
}

/* =============================================
   관리자 대시보드 (SCR-ADMIN-DASH)
   ============================================= */

let adminChart;

function initAdminDash() {
  // KPI 카드 렌더 + CountUp
  renderKpiCards(MOCK.adminKpi, '#admin-kpi');
  setTimeout(initCountUp, 100);

  // 회원 승인 큐
  renderApprovalQueue(MOCK.pendingApprovals, '#approval-queue');

  // 다운로드 이력
  renderDownloadLog(MOCK.downloadLogs, '#download-log');

  // 배너 목록
  renderBannerList();

  // ApexCharts 신청 현황 차트
  if (window.ApexCharts && !adminChart) {
    const options = {
      chart: { type: 'bar', height: 260, toolbar: { show: false }, fontFamily: 'Pretendard, sans-serif' },
      series: [{
        name: '신청 건수',
        data: [42, 65, 38, 74, 91, 58, 83, 107, 124, 96, 138, 152],
      }],
      xaxis: {
        categories: ['1월', '2월', '3월', '4월', '5월', '6월', '7월', '8월', '9월', '10월', '11월', '12월'],
      },
      colors: ['#1A5CA8'],
      plotOptions: {
        bar: { borderRadius: 4, columnWidth: '55%' },
      },
      dataLabels: { enabled: false },
      grid: { borderColor: '#E5E7EB' },
      yaxis: { title: { text: '건수', style: { fontFamily: 'Pretendard' } } },
    };
    adminChart = new ApexCharts(document.querySelector('#admin-chart'), options);
    adminChart.render();
  }

  // 도넛 차트 (상태별)
  if (window.ApexCharts && !document.querySelector('#admin-donut')._chart) {
    const donutOptions = {
      chart: { type: 'donut', height: 260, fontFamily: 'Pretendard, sans-serif' },
      series: [38, 15, 421, 373],
      labels: ['처리중', '신청중', '완료', '반려'],
      colors: ['#D97706', '#2B7FD4', '#15803D', '#B91C1C'],
      legend: { position: 'bottom' },
      dataLabels: { style: { fontFamily: 'Pretendard' } },
    };
    const donut = new ApexCharts(document.querySelector('#admin-donut'), donutOptions);
    donut.render();
    document.querySelector('#admin-donut')._chart = donut;
  }
}

function renderBannerList() {
  const html = MOCK.banners.map(b => `
    <div class="banner-list-item">
      <div class="banner-list-item__thumb">${b.icon}</div>
      <div class="banner-list-item__info">
        <div class="banner-list-item__title">${b.title}</div>
        <div class="banner-list-item__period">${b.period}</div>
      </div>
      <span class="status-badge ${b.status === 'active' ? 'status-badge--complete' : 'status-badge--pending'}">${b.status === 'active' ? '게시중' : '비게시'}</span>
      <button class="btn btn--ghost btn--sm js-banner-delete" data-id="${b.id}" aria-label="${b.title} 삭제">
        <i class="ri-delete-bin-line"></i>
      </button>
    </div>
  `).join('');
  $('#banner-list').html(html);
}

// 승인/반려
$(document).on('click', '.js-approve', function() {
  const id = $(this).attr('data-id');
  const $item = $(this).closest('.approval-item');
  const name = $item.find('.approval-item__name').text().split(' ')[0];
  confirmDialog({
    title: '회원 승인',
    html: `<p><strong>${name}</strong>의 가입을 승인하시겠습니까?</p>`,
    confirmText: '승인',
  }).then(r => {
    if (r.isConfirmed) {
      $item.fadeOut(300, () => $item.remove());
      showSuccess(`${name} 회원이 승인되었습니다.`);
    }
  });
});

$(document).on('click', '.js-reject', function() {
  const id = $(this).attr('data-id');
  const $item = $(this).closest('.approval-item');
  const name = $item.find('.approval-item__name').text().split(' ')[0];
  confirmDialog({
    icon: 'warning',
    title: '회원 반려',
    html: `<p><strong>${name}</strong>의 가입을 반려하시겠습니까?</p>`,
    confirmText: '반려',
    danger: true,
  }).then(r => {
    if (r.isConfirmed) {
      $item.fadeOut(300, () => $item.remove());
      showError(`${name} 가입 신청이 반려되었습니다.`);
    }
  });
});

// 배너 삭제
$(document).on('click', '.js-banner-delete', function() {
  const $item = $(this).closest('.banner-list-item');
  const title = $item.find('.banner-list-item__title').text();
  confirmDialog({
    icon: 'warning',
    title: '배너 삭제',
    html: `<p><strong>${title}</strong> 배너를 삭제하시겠습니까?</p>`,
    confirmText: '삭제',
    danger: true,
  }).then(r => {
    if (r.isConfirmed) {
      $item.fadeOut(300, () => $item.remove());
      showSuccess('배너가 삭제되었습니다.');
    }
  });
});

/* =============================================
   관리자 설정 (SCR-ADMIN-SETTINGS)
   ============================================= */

function initAdminSettings() {
  // 게시판 명칭 목록
  const html = MOCK.boardNames.map(b => `
    <div class="board-name-item">
      <span class="board-name-item__label">${b.key}</span>
      <input type="text" class="board-name-item__input" value="${b.name}" data-id="${b.id}">
      <button class="btn btn--secondary btn--sm board-name-item__btn js-save-board-name" data-id="${b.id}">
        <i class="ri-save-line"></i> 저장
      </button>
    </div>
  `).join('');
  $('#board-names-list').html(html);

  // Flatpickr 예약불가 기간
  if (window.flatpickr) {
    flatpickr('#unavailable-period', {
      locale: 'ko',
      mode: 'range',
      dateFormat: 'Y-m-d',
      defaultDate: ['2026-04-01', '2026-04-03'],
    });
  }

  // Tom Select 권한 검색
  if (window.TomSelect && !$('#permission-user-search')[0]?.tomselect) {
    new TomSelect('#permission-user-search', {
      options: MOCK.schools.map(s => ({ value: s.value, text: '교직원 ' + s.label })),
      valueField: 'value',
      labelField: 'text',
      placeholder: '사용자 검색...',
    });
  }

  // 권한 검색 결과 표시
  $(document).on('click', '#btn-search-user', function() {
    const $list = $('#permission-result');
    $list.html(MOCK.pendingApprovals.slice(0, 3).map(u => `
      <div class="permission-result-item">
        <span class="permission-result-item__name">${u.name} (${u.role})</span>
        <div class="permission-result-item__role">
          <select class="permission-role-select">
            <option>교직원</option>
            <option>강사</option>
            <option>심사위원</option>
            <option>관리자</option>
          </select>
        </div>
        <button class="btn btn--primary btn--sm">권한 부여</button>
      </div>
    `).join(''));
  });
}

// 게시판 명칭 저장
$(document).on('click', '.js-save-board-name', function() {
  const $btn = $(this);
  const $input = $btn.closest('.board-name-item').find('input');
  const newName = $input.val().trim();
  if (!newName) return;
  showSuccess(`'${newName}'으로 저장되었습니다.`);
});

// 예약불가 저장
$(document).on('click', '#btn-save-unavailable', function() {
  const period = $('#unavailable-period').val();
  if (!period) {
    showError('기간을 선택해주세요.');
    return;
  }
  showSuccess(`예약 불가 기간이 설정되었습니다. (${period})`);
});

/* =============================================
   챗봇 FAB
   ============================================= */

function initChatbot() {
  // 초기 봇 메시지
  setTimeout(() => {
    appendChatMessage('안녕하세요! 세종 현장체험학습 포털 챗봇입니다. 무엇을 도와드릴까요?', 'bot');
  }, 300);

  $(document).on('click', '#chatbot-fab', function() {
    $('#chatbot-panel').toggleClass('is-open');
    if ($('#chatbot-panel').hasClass('is-open')) {
      $('#chatbot-input').focus();
    }
  });

  $(document).on('keydown', '#chatbot-input', function(e) {
    if (e.key === 'Enter') {
      const text = $(this).val().trim();
      if (!text) return;
      appendChatMessage(text, 'user');
      $(this).val('');
      // 자동 응답
      setTimeout(() => {
        const replies = [
          '수학여행 신청은 상단 메뉴에서 "수학여행 컨설팅"을 클릭하세요.',
          '강사 등록은 강사 인력풀 > 제안서 등록 메뉴를 이용하세요.',
          '담당자에게 연락하시려면 교육지원청(044-000-0000)으로 문의하세요.',
          '처리 현황은 신청 현황 메뉴에서 확인할 수 있습니다.',
        ];
        appendChatMessage(replies[Math.floor(Math.random() * replies.length)], 'bot');
      }, 600);
    }
  });

  $(document).on('click', '#chatbot-send', function() {
    const text = $('#chatbot-input').val().trim();
    if (!text) return;
    appendChatMessage(text, 'user');
    $('#chatbot-input').val('');
    setTimeout(() => {
      appendChatMessage('문의 내용을 확인했습니다. 담당자가 검토 후 답변드리겠습니다.', 'bot');
    }, 600);
  });
}

/* =============================================
   Driver.js 가이드 투어
   ============================================= */

function startTour() {
  if (!window.driver) return;

  const drv = window.driver.js.driver({
    showProgress: true,
    progressText: '{{current}} / {{total}}',
    nextBtnText: '다음',
    prevBtnText: '이전',
    doneBtnText: '완료',
    steps: [
      {
        element: '.app-header__logo',
        popover: {
          title: '세종 통합 포털',
          description: '수학여행, 강사 인력풀, 교구 대여, 돌봄교실을 통합 관리하는 포털입니다.',
          side: 'bottom',
        },
      },
      {
        element: '.role-switcher',
        popover: {
          title: '역할 전환 (시연용)',
          description: '교직원, 학부모, 강사, 관리자 역할을 전환하며 화면을 확인할 수 있습니다.',
          side: 'bottom',
        },
      },
      {
        element: '#sidebar-nav',
        popover: {
          title: '역할별 메뉴',
          description: '로그인한 역할에 따라 사용 가능한 메뉴만 표시됩니다.',
          side: 'right',
        },
      },
      {
        element: '.home-welcome',
        popover: {
          title: '환영 배너',
          description: '현재 날짜와 사용자 정보가 표시됩니다.',
          side: 'bottom',
        },
      },
      {
        element: '.my-status-grid',
        popover: {
          title: '내 신청 현황',
          description: '수학여행, 교구 대여, 돌봄 예약 상태를 한눈에 확인할 수 있습니다.',
          side: 'top',
        },
      },
      {
        element: '.quicklinks-grid',
        popover: {
          title: '빠른 바로가기',
          description: '자주 사용하는 기능으로 빠르게 이동할 수 있습니다.',
          side: 'top',
        },
      },
      {
        element: '#chatbot-fab',
        popover: {
          title: '챗봇 안내',
          description: '궁금한 사항을 챗봇으로 문의할 수 있습니다.',
          side: 'left',
        },
      },
    ],
  });

  drv.drive();
}
