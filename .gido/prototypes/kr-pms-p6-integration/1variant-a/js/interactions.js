/* interactions.js — 철도공단 PMS 통합 플랫폼 인터랙션 */
'use strict';

/* =====================================================
 * SCR-001: 사업 종합 관제 대시보드
 * ===================================================== */
function initDashboard() {
  // CountUp 애니메이션 KPI (v2 API: countUp.CountUp(target, endVal, options))
  if (typeof countUp !== 'undefined' && countUp.CountUp) {
    var CU = countUp.CountUp;
    new CU('kpi-total-projects', AppData.kpiSummary.totalProjects, { duration: 1.2 }).start();
    new CU('kpi-critical-projects', AppData.kpiSummary.criticalProjects, { duration: 1.2 }).start();
    new CU('kpi-pending-approvals', AppData.kpiSummary.pendingApprovals, { duration: 1.2 }).start();
    new CU('kpi-monthly-giseong', AppData.kpiSummary.monthlyGiseong / 100000000, { duration: 1.2, decimalPlaces: 0, suffix: '억원' }).start();
  } else {
    // fallback: 직접 숫자 삽입
    $('#kpi-total-projects').text(AppData.kpiSummary.totalProjects);
    $('#kpi-critical-projects').text(AppData.kpiSummary.criticalProjects);
    $('#kpi-pending-approvals').text(AppData.kpiSummary.pendingApprovals);
    $('#kpi-monthly-giseong').text(Math.round(AppData.kpiSummary.monthlyGiseong / 100000000) + '억원');
  }

  // ApexCharts - 사업 현황 도넛 차트
  const donutOptions = {
    chart: { type: 'donut', height: 200, fontFamily: 'Pretendard Variable, sans-serif' },
    series: [
      AppData.kpiSummary.onTrackProjects,
      AppData.projects.filter(p => p.status === 'warning').length,
      AppData.kpiSummary.criticalProjects
    ],
    labels: ['정상', '주의', '부진'],
    colors: ['#059669', '#D97706', '#DC2626'],
    legend: { position: 'bottom', fontSize: '12px' },
    dataLabels: { enabled: true, style: { fontSize: '12px' } },
    plotOptions: { pie: { donut: { size: '65%', labels: {
      show: true, total: { show: true, label: '전체', fontSize: '14px', fontWeight: 600 }
    }}}}
  };
  const donutEl = document.getElementById('chart-project-status');
  if (donutEl) {
    new ApexCharts(donutEl, donutOptions).render();
  }

  // ApexCharts - 기성 집행 트렌드
  const barOptions = {
    chart: { type: 'bar', height: 180, toolbar: { show: false }, fontFamily: 'Pretendard Variable, sans-serif' },
    series: [{ name: '기성지급액(억원)', data: [189, 215, 234, 198, 247, 262, 249] }],
    xaxis: { categories: ['9월', '10월', '11월', '12월', '1월', '2월', '3월'], labels: { style: { fontSize: '11px' } } },
    colors: ['#1E3A5F'],
    plotOptions: { bar: { borderRadius: 3, columnWidth: '55%' } },
    dataLabels: { enabled: false },
    grid: { strokeDashArray: 4, borderColor: '#E5E7EB' },
    yaxis: { labels: { style: { fontSize: '10px' } } }
  };
  const barEl = document.getElementById('chart-giseong-trend');
  if (barEl) {
    new ApexCharts(barEl, barOptions).render();
  }
}

/* =====================================================
 * SCR-002: 기성관리 내역 Tabulator
 * ===================================================== */
function initGiseongTable() {
  const el = document.getElementById('tabulator-giseong');
  if (!el) return;

  new Tabulator(el, {
    data: AppData.giseong,
    layout: 'fitColumns',
    rowHeight: 40,
    selectable: true,
    placeholder: '데이터가 없습니다',
    columns: [
      { title: '기성번호', field: 'id', width: 130, formatter: cell => `<span class="text-primary font-medium">${cell.getValue()}</span>` },
      { title: '사업명', field: 'project', minWidth: 160 },
      { title: '기성월', field: 'month', width: 90 },
      { title: '시공사', field: 'contractor', minWidth: 130 },
      { title: '기성금액', field: 'amount', width: 140, hozAlign: 'right',
        formatter: cell => formatAmountCell(cell.getValue()) },
      { title: '상태', field: 'status', width: 110,
        formatter: cell => renderGiseongStatus(cell.getValue()) },
      { title: '제출일', field: 'submitDate', width: 95, formatter: cell => formatDate(cell.getValue()) },
      { title: '확정일', field: 'confirmDate', width: 95, formatter: cell => formatDate(cell.getValue()) },
      { title: '지급일', field: 'payDate', width: 95, formatter: cell => formatDate(cell.getValue()) },
      { title: '', width: 80, hozAlign: 'center', formatter: () => '<button class="btn btn--sm btn--ghost" onclick="viewGiseongDetail()"><i class="ri-eye-line"></i></button>' }
    ]
  });
}

/* =====================================================
 * SCR-003: 기성 신청 상세 - 첨부 강제 및 결재
 * ===================================================== */
function initGiseongForm() {
  // 첨부 업로드 시뮬레이션
  $(document).on('click', '#btn-attach-upload', async function() {
    $(this).html('<i class="ri-loader-2-line"></i> 업로드 중..').prop('disabled', true);
    await sleep(1500);
    $('#attachment-guard').removeClass('attachment-guard--missing-block').addClass('attachment-guard--attached');
    $('#attachment-guard-icon').text('✅');
    $('#attachment-guard-title').text('퇴직자 고용현황 확인서 첨부 완료');
    $('#attachment-guard-desc').text('파일명: 퇴직자고용현황_2026년2월_현대건설.pdf (1.2MB)');
    $('#btn-giseong-submit').prop('disabled', false);
    Toast.success('첨부파일이 등록되었습니다');
    $(this).html('<i class="ri-check-line"></i> 업로드 완료').prop('disabled', true);
  });

  // 기성 확정 이중 확인
  $(document).on('click', '#btn-giseong-submit', async function() {
    const confirmed = await Confirm.legal(
      '기성 확정을 진행하시겠습니까?',
      '기성 신청서 <strong>G-2026-0303</strong>을 확정합니다.<br>기성금액: <strong>32억 8,000만원</strong><br>대상 기간: 2026년 3월<br><br>확정 후에는 수정이 불가합니다.',
      '기성 확정'
    );
    if (confirmed) {
      Toast.success('기성이 확정되었습니다. 결재라인에 상정됩니다.');
      navigateTo('scr-002');
    }
  });
}

/* =====================================================
 * SCR-004: 설계변경 대장
 * ===================================================== */
function initDesignChangeTable() {
  const el = document.getElementById('tabulator-design-change');
  if (!el) return;

  new Tabulator(el, {
    data: AppData.designChanges,
    layout: 'fitColumns',
    rowHeight: 40,
    selectable: true,
    rowClick: function(e, row) {
      const data = row.getData();
      showDiffTableModal(data);
    },
    columns: [
      { title: '변경번호', field: 'id', width: 130 },
      { title: '사업명', field: 'project', minWidth: 140 },
      { title: '변경내용', field: 'title', minWidth: 200 },
      { title: '유형', field: 'type', width: 100,
        formatter: cell => {
          const v = cell.getValue();
          const cls = v === '공사비증가' ? 'badge badge--error' : 'badge badge--success';
          return `<span class="${cls}">${v}</span>`;
        }
      },
      { title: '변경금액', field: 'changeAmount', width: 140, hozAlign: 'right',
        formatter: cell => {
          const v = cell.getValue();
          const sign = v > 0 ? '+' : '';
          const cls = v > 0 ? 'color:#DC2626' : 'color:#059669';
          return `<span style="${cls};font-weight:600">${sign}${formatAmount(v)}</span>`;
        }
      },
      { title: '결재상태', field: 'status', width: 90,
        formatter: cell => {
          const v = cell.getValue();
          const map = { '결재완료': 'success', '결재중': 'info', '검토중': 'warning', '보완요청': 'error' };
          return `<span class="badge badge--${map[v] || 'default'}">${v}</span>`;
        }
      },
      { title: '등록일', field: 'date', width: 95, formatter: cell => formatDate(cell.getValue()) }
    ]
  });
}

function showDiffTableModal(data) {
  const html = `
    <div style="padding:16px">
      <h4 style="margin-bottom:12px;font-size:14px;font-weight:600">${data.title}</h4>
      <table class="diff-table" style="width:100%">
        <thead><tr><th>항목</th><th>원 계약</th><th>변경 후</th></tr></thead>
        <tbody>
          <tr class="changed"><td>계약금액</td><td class="diff-old">${formatAmount(data.origAmount)}</td><td class="diff-new">${formatAmount(data.origAmount + data.changeAmount)}</td></tr>
          <tr class="changed"><td>증감액</td><td>-</td><td class="diff-new">${data.changeAmount > 0 ? '+' : ''}${formatAmount(data.changeAmount)}</td></tr>
          <tr><td>변경유형</td><td colspan="2">${data.type}</td></tr>
          <tr><td>결재상태</td><td colspan="2">${data.status}</td></tr>
        </tbody>
      </table>
    </div>`;
  openSlideover(html, '설계변경 상세 비교');
}

/* =====================================================
 * SCR-005: 사업자료관리
 * ===================================================== */
function initDocumentTable() {
  const el = document.getElementById('tabulator-documents');
  if (!el) return;

  new Tabulator(el, {
    data: AppData.documents,
    layout: 'fitColumns',
    rowHeight: 40,
    selectable: true,
    columns: [
      { title: '문서번호', field: 'id', width: 120 },
      { title: '제목', field: 'title', minWidth: 180 },
      { title: '사업명', field: 'project', minWidth: 130 },
      { title: '유형', field: 'type', width: 80,
        formatter: cell => `<span class="badge badge--info">${cell.getValue()}</span>` },
      { title: '제출일', field: 'submitDate', width: 95, formatter: cell => formatDate(cell.getValue()) },
      { title: '결재현황', field: 'status', minWidth: 220,
        formatter: cell => {
          const row = cell.getRow().getData();
          const steps = [
            { name: '담당자', role: '제출', status: row.step >= 1 ? 'approved' : 'pending' },
            { name: '과장', role: '검토', status: row.status === 'overdue' ? 'overdue' : (row.step >= 2 ? 'approved' : (row.step === 1 ? 'in-review' : 'pending')) },
            { name: '처장', role: '확인', status: row.step >= 3 ? 'approved' : (row.step === 2 ? 'in-review' : 'pending') },
            { name: '본부장', role: '최종결재', status: row.status === 'approved' ? 'approved' : 'pending' }
          ];
          return renderApprovalPipeline(steps);
        }
      },
      { title: '기한', width: 90, formatter: cell => {
        const row = cell.getRow().getData();
        return row.overdue ? '<span class="dday-counter dday-counter--overdue" style="font-size:10px">기한초과</span>' : '-';
      }}
    ]
  });
}

/* =====================================================
 * SCR-008: 공정관리 (P6 연계) - Gantt
 * ===================================================== */
function initProcessManagement() {
  const el = document.getElementById('tabulator-wbs');
  if (!el) return;

  new Tabulator(el, {
    data: AppData.wbsItems,
    layout: 'fitColumns',
    rowHeight: 40,
    selectable: true,
    columns: [
      { title: 'WBS 코드', field: 'code', width: 80 },
      { title: '공종', field: 'name', minWidth: 110 },
      { title: '계획(%)', field: 'planPct', width: 80, hozAlign: 'center',
        formatter: cell => `<strong>${cell.getValue()}</strong>` },
      { title: '실적(%)', field: 'actualPct', width: 80, hozAlign: 'center',
        formatter: cell => `<strong>${cell.getValue()}</strong>` },
      { title: '갭', field: 'gap', width: 110, hozAlign: 'center',
        formatter: cell => renderGapIndicator(cell.getValue()) },
      { title: '상태', field: 'status', width: 80,
        formatter: cell => {
          const map = { 'on-track': ['green', '정상'], 'behind': ['orange', '지연'], 'critical': ['red', '부진'] };
          const [color, label] = map[cell.getValue()] || ['green', '정상'];
          return renderStatusIndicator(cell.getValue(), label);
        }
      }
    ]
  });

  // P6 동기화 버튼
  $(document).on('click', '#btn-p6-sync', async function() {
    $(this).html('<i class="ri-refresh-line"></i> 동기화 중...').prop('disabled', true);
    await sleep(2000);
    $(this).html('<i class="ri-checkbox-circle-line"></i> 동기화 완료').prop('disabled', false);
    Toast.success('P6 EPS 데이터가 최신화되었습니다. (2026-03-07 10:32)');
  });
}

/* =====================================================
 * SCR-009: 휴일공사 승인
 * ===================================================== */
function initHolidayWork() {
  const el = document.getElementById('tabulator-holiday');
  if (!el) return;

  new Tabulator(el, {
    data: AppData.holidayWorks,
    layout: 'fitColumns',
    rowHeight: 40,
    columns: [
      { title: '신청번호', field: 'id', width: 130 },
      { title: '사업명', field: 'project', minWidth: 150 },
      { title: '시공일', field: 'date', width: 100, formatter: cell => formatDate(cell.getValue()) },
      { title: '유형', field: 'type', width: 120 },
      { title: '사유', field: 'reason', minWidth: 160 },
      { title: '상태', field: 'status', width: 100,
        formatter: cell => {
          const v = cell.getValue();
          const map = { '사전승인': ['success', 'ri-check-line'], '긴급사후': ['error', 'ri-alarm-warning-line'], '시행후보고': ['warning', 'ri-file-text-line'], '사전승인대기': ['info', 'ri-time-line'] };
          const [cls, icon] = map[v] || ['default', 'ri-question-line'];
          return `<span class="badge badge--${cls}"><i class="${icon}"></i> ${v}</span>`;
        }
      },
      { title: '긴급사후 경과', field: 'elapsed', width: 110,
        formatter: cell => {
          const v = cell.getValue();
          if (!v) return '-';
          return v > 48
            ? `<span class="badge badge--error">${v}h (기한초과)</span>`
            : `<span class="badge badge--warning">${v}h</span>`;
        }
      }
    ]
  });
}

/* =====================================================
 * SCR-010: 계약 대장 (KR 전자조달)
 * ===================================================== */
function initContractTable() {
  const el = document.getElementById('tabulator-contracts');
  if (!el) return;

  const contractData = AppData.projects.map((p, i) => ({
    ...p,
    contractNum: `KR-${2024+i}-${String(i+1).padStart(4,'0')}`,
    contractor: ['현대건설(주)', '삼성물산(주)', '대우건설(주)', 'GS건설(주)', '롯데건설(주)', 'SK에코플랜트', '포스코이앤씨'][i],
    sync: ['synced', 'mismatch', 'synced', 'error', 'synced', 'synced', 'syncing'][i]
  }));

  new Tabulator(el, {
    data: contractData,
    layout: 'fitColumns',
    rowHeight: 40,
    columns: [
      { title: '계약번호', field: 'contractNum', width: 130 },
      { title: '사업명', field: 'name', minWidth: 200 },
      { title: '시공사', field: 'contractor', minWidth: 120 },
      { title: '계약금액', field: 'budget', width: 140, hozAlign: 'right',
        formatter: cell => formatAmountCell(cell.getValue()) },
      { title: 'KR전자조달', field: 'sync', width: 130,
        formatter: cell => renderSyncBadge(cell.getValue()) },
      { title: '', width: 90, hozAlign: 'center',
        formatter: () => `<button class="btn btn--sm btn--ghost" onclick="Toast.info('KR 전자조달 시스템으로 이동합니다')"><i class="ri-external-link-line"></i></button>` }
    ]
  });
}

/* =====================================================
 * SCR-011: 하도급 관리
 * ===================================================== */
function initSubcontractTable() {
  const el = document.getElementById('tabulator-subcontract');
  if (!el) return;

  new Tabulator(el, {
    data: AppData.subcontracts,
    layout: 'fitColumns',
    rowHeight: 40,
    rowFormatter: row => {
      if (row.getData().compliance === '위반') {
        row.getElement().style.background = '#FEF2F2';
      }
    },
    columns: [
      { title: '계약번호', field: 'id', width: 120 },
      { title: '원도급사', field: 'contractor', minWidth: 120 },
      { title: '하도급사', field: 'sub', minWidth: 120 },
      { title: '공종', field: 'work', minWidth: 150 },
      { title: '하도급금액', field: 'amount', width: 140, hozAlign: 'right',
        formatter: cell => formatAmountCell(cell.getValue()) },
      { title: '지급기한', field: 'payDeadline', width: 95, formatter: cell => formatDate(cell.getValue()) },
      { title: '지급상태', field: 'payStatus', width: 90,
        formatter: cell => {
          const v = cell.getValue();
          const map = { '지급완료': 'success', '미지급': 'error', '예정': 'info' };
          return `<span class="badge badge--${map[v] || 'default'}">${v}</span>`;
        }
      },
      { title: '준수여부', field: 'compliance', width: 80,
        formatter: cell => {
          const v = cell.getValue();
          const map = { '준수': 'success', '위반': 'error', '확인중': 'warning' };
          return `<span class="badge badge--${map[v] || 'default'}">${v}</span>`;
        }
      }
    ]
  });
}

/* =====================================================
 * SCR-017: 권한/계정 관리
 * ===================================================== */
function initAccountTable() {
  const el = document.getElementById('tabulator-accounts');
  if (!el) return;

  new Tabulator(el, {
    data: AppData.accounts,
    layout: 'fitColumns',
    rowHeight: 40,
    selectable: true,
    columns: [
      { title: '사용자ID', field: 'id', width: 80 },
      { title: '이름', field: 'name', width: 80 },
      { title: '소속', field: 'dept', minWidth: 120 },
      { title: '역할', field: 'role', width: 110,
        formatter: cell => `<span class="badge badge--info">${cell.getValue()}</span>` },
      { title: '담당사업', field: 'project', minWidth: 130 },
      { title: '최종접속', field: 'lastLogin', width: 140, formatter: cell => `<span style="font-size:11px">${cell.getValue()}</span>` },
      { title: '상태', field: 'status', width: 75,
        formatter: cell => {
          const v = cell.getValue();
          return `<span class="badge badge--${v === 'active' ? 'success' : 'error'}">${v === 'active' ? '활성' : '비활성'}</span>`;
        }
      },
      { title: '', width: 70, hozAlign: 'center',
        formatter: () => `<button class="btn btn--sm btn--ghost"><i class="ri-edit-line"></i></button>` }
    ]
  });
}

/* =====================================================
 * 가이드 투어 (Driver.js)
 * ===================================================== */
function startGuideTour() {
  if (typeof window.driver === 'undefined') {
    Toast.warning('가이드 투어를 불러오는 중입니다. 잠시 후 다시 시도하세요.');
    return;
  }

  const driverObj = window.driver.js.driver;
  const tour = driverObj({
    showProgress: true,
    progressText: '{{current}} / {{total}}',
    nextBtnText: '다음 →',
    prevBtnText: '← 이전',
    doneBtnText: '완료',
    allowClose: true,
    overlayColor: 'rgba(15, 29, 51, 0.75)',
    steps: [
      {
        element: '.alarm-bar',
        popover: {
          title: '전체 경보 알람바',
          description: '시스템 전체의 긴급 상황 — 부진공정, 미결재 기한초과, P6 동기화 오류 — 를 최상단에서 실시간으로 알립니다.',
          side: 'bottom'
        }
      },
      {
        element: '.topbar__project-select',
        popover: {
          title: '사업 선택기',
          description: '담당 사업을 전환하면 모든 화면의 데이터가 해당 사업 기준으로 필터링됩니다.',
          side: 'bottom'
        }
      },
      {
        element: '.sidebar',
        popover: {
          title: '모듈 사이드바',
          description: 'CPMS(건설PMS), EPMS(엔지니어링PMS), 민자관리, 시스템관리 4개 모듈로 구성됩니다. 섹션별로 접기/펼치기가 가능합니다.',
          side: 'right'
        }
      },
      {
        element: '#screen-scr-001',
        popover: {
          title: '사업 종합 관제 대시보드',
          description: 'PM이 30초 안에 전체 사업 현황을 파악할 수 있는 메인 관제 화면입니다. KPI, 부진공정, 미결재, 기성 현황을 한눈에 확인합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-001')
      },
      {
        element: '.kpi-grid',
        popover: {
          title: '핵심 성과 지표 (KPI)',
          description: '전체 사업수, 부진공정 건수, 미결재 건수, 월간 기성지급액 4종을 실시간으로 표시합니다. 위험 수준에 따라 색상이 변경됩니다.',
          side: 'bottom'
        }
      },
      {
        element: '#btn-guide-tour',
        popover: {
          title: '가이드 투어 시작',
          description: '이 버튼으로 언제든 가이드 투어를 시작할 수 있습니다.',
          side: 'bottom'
        }
      },
      {
        element: '[data-nav-item="scr-002"]',
        popover: {
          title: '기성관리',
          description: '기성 신청 → 기성 확정 → 기성 지급 3단계 워크플로우를 추적합니다.',
          side: 'right'
        },
        onHighlighted: () => {}
      },
      {
        element: '#screen-scr-002',
        popover: {
          title: '기성관리 내역',
          description: '인라인 탭으로 신청/확정/지급 현황을 분리하여 조회합니다. Tabulator 테이블로 정렬, 필터, 다중 선택이 가능합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-002')
      },
      {
        element: '.inline-tab',
        popover: {
          title: '기성 단계 탭',
          description: '기성 신청 → 기성 확정 → 기성 지급 3단계를 탭으로 전환합니다. 각 탭의 배지(숫자)는 처리 대기 건수를 나타냅니다.',
          side: 'bottom'
        }
      },
      {
        element: '#screen-scr-003',
        popover: {
          title: '기성 신청 상세 & 첨부 강제',
          description: '기성 신청 시 퇴직자 고용현황 확인서 첨부가 필수입니다. 첨부 없이는 기성 확정 버튼이 비활성화됩니다 (법적 의무사항).',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-003')
      },
      {
        element: '.attachment-guard',
        popover: {
          title: '첨부 강제 (Attachment Guard)',
          description: '퇴직자 고용현황 확인서는 법적 의무 첨부 서류입니다. 첨부 전에는 기성 확정이 불가하며, 빨간 테두리로 미첨부 상태를 경고합니다.',
          side: 'top'
        }
      },
      {
        element: '#screen-scr-004',
        popover: {
          title: '설계변경 대장',
          description: '설계변경 내역, 계약금액 증감 누계, 결재 상태를 관리합니다. 행 클릭 시 원본 vs 현재 비교 패널(Diff Table)이 열립니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-004')
      },
      {
        element: '#screen-scr-005',
        popover: {
          title: '사업자료관리 — 결재라인 추적',
          description: '모든 사업자료의 결재라인 진행 상태를 인라인으로 시각화합니다. 기한을 초과한 결재 건은 빨간색으로 경고합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-005')
      },
      {
        element: '#screen-scr-008',
        popover: {
          title: '공정관리 현황 — P6 연계',
          description: 'Oracle Primavera P6 EPS와 실시간 연동하여 공정률을 관리합니다. 계획 대비 실적 갭과 부진공정 지속기간을 필수로 표시합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-008')
      },
      {
        element: '.summary-banner',
        popover: {
          title: '전체 공정률 요약 배너',
          description: '전체 실적 42.3%, 계획 대비 -5.7%p, 부진 3주 지속을 한눈에 파악합니다. P6 동기화 버튼으로 즉시 데이터를 최신화합니다.',
          side: 'bottom'
        }
      },
      {
        element: '#screen-scr-009',
        popover: {
          title: '휴일공사 승인 프로세스',
          description: '사전승인 / 시행후보고 / 긴급사후승인 3가지 유형을 처리합니다. 긴급사후승인은 시공 후 48시간 내 보고 의무가 있으며, 초과 시 경고가 표시됩니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-009')
      },
      {
        element: '#screen-scr-010',
        popover: {
          title: '계약 대장 — KR 전자조달 연계',
          description: '한국철도공사 전자조달 시스템과의 데이터 일치 여부를 동기화 배지로 표시합니다. 불일치 건은 Diff Table로 상세 비교합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-010')
      },
      {
        element: '#screen-scr-011',
        popover: {
          title: '하도급 관리',
          description: '하도급 대금 지급 기한 준수 여부를 모니터링합니다. 원도급 기성 지급 후 15일 이내 하도급 지급 의무를 D-Day로 추적합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-011')
      },
      {
        element: '#screen-scr-012',
        popover: {
          title: '문서 결재/접수/발송',
          description: '기안결재, 접수, 발송, 임시저장 4개 탭으로 문서 흐름을 관리합니다. 결재라인의 현재 위치와 예상 완료일을 시각화합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-012')
      },
      {
        element: '#screen-scr-013',
        popover: {
          title: '준공도서 분류/OCR 데이터화',
          description: '준공도서를 OCR로 자동 분류하고 핀코드를 연결합니다. 60일 기한 D-Day와 분류체계 완전성 지수를 관리합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-013')
      },
      {
        element: '#screen-scr-006',
        popover: {
          title: '민자사업 생애주기 관리',
          description: '민자사업의 협약~준공~운영~만료까지 30년 생애주기를 수평 타임라인으로 시각화합니다. 핀코드 연결 완전성을 게이지로 표시합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-006')
      },
      {
        element: '#screen-scr-014',
        popover: {
          title: '민자 시공관리 상세',
          description: 'BTO/BTL 유형별 SPC 시공 현황을 관리합니다. 공사현황, 설계변경, 실적관리, 부진공정 4탭으로 구성됩니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-014')
      },
      {
        element: '#screen-scr-015',
        popover: {
          title: '민자 운영관리',
          description: '운영 중인 민자시설의 운영계획, 시장관리, 보수관리, 지원금 산정을 통합 관리합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-015')
      },
      {
        element: '#screen-scr-007',
        popover: {
          title: '준공 후 계정유지 정책',
          description: '준공 후 30일 이내 산출물 이관 완료 의무를 D-Day로 추적합니다. 계정유지 기간 동안의 접근 권한 정책을 설정합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-007')
      },
      {
        element: '#screen-scr-016',
        popover: {
          title: '코드체계 관리',
          description: 'CPMS, EPMS, 민자 코드체계를 통합 관리하고 핀코드 매핑 완전성을 모니터링합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-016')
      },
      {
        element: '#screen-scr-017',
        popover: {
          title: '권한/계정 관리',
          description: '사업담당자, 감리원, 공단PM 역할별 접근 권한을 매트릭스로 관리합니다. 준공유지 계정 현황과 SCR-007 연동 상태를 확인합니다.',
          side: 'top'
        },
        onHighlighted: () => navigateTo('scr-017')
      },
      {
        element: '.permission-matrix',
        popover: {
          title: '접근 제어 매트릭스',
          description: '역할별 메뉴 접근 권한을 셀 단위로 관리합니다. 없음/읽기/편집/전체 4단계로 세분화됩니다.',
          side: 'top'
        }
      },
      {
        popover: {
          title: '투어 완료',
          description: '철도공단 PMS 통합 플랫폼의 주요 기능 투어를 완료했습니다. 사업 종합 관제 대시보드로 돌아갑니다.',
          onNextClick: () => {
            navigateTo('scr-001');
            tour.destroy();
          }
        }
      }
    ]
  });

  tour.drive();
}

/* =====================================================
 * 유틸: sleep
 * ===================================================== */
function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

/* =====================================================
 * 기성 상세 뷰어 (모달)
 * ===================================================== */
function viewGiseongDetail() {
  const html = `
    <div style="padding:16px">
      <div class="form-grid" style="display:grid;grid-template-columns:repeat(2,1fr);gap:16px">
        <div><div class="form-label">기성번호</div><div style="font-size:13px">G-2026-0303</div></div>
        <div><div class="form-label">사업명</div><div style="font-size:13px">경부고속철도 2단계 대구도심구간</div></div>
        <div><div class="form-label">기성월</div><div style="font-size:13px">2026년 3월</div></div>
        <div><div class="form-label">기성금액</div><div style="font-size:13px;font-weight:600;color:#1E3A5F">3,280,000,000원</div></div>
        <div><div class="form-label">시공사</div><div style="font-size:13px">삼성물산(주)</div></div>
        <div><div class="form-label">담당자</div><div style="font-size:13px">김영수 (호남사업처)</div></div>
      </div>
    </div>`;
  openSlideover(html, '기성 신청 상세');
}
