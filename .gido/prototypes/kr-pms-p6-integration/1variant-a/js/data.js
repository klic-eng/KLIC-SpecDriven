/* data.js — 철도공단 PMS 통합 플랫폼 목업 데이터 */
'use strict';

const AppData = {

  /* ====================================================
   * 프로젝트 목록
   * ==================================================== */
  projects: [
    { id: 'P-2024-001', name: '수도권 광역급행철도(GTX-B) 1공구', status: 'critical', progress: 38.2, planProgress: 44.1, pm: '박준혁', budget: 284500000000 },
    { id: 'P-2024-002', name: '경부고속철도 2단계 대구도심구간', status: 'warning', progress: 61.7, planProgress: 64.3, pm: '김영수', budget: 156800000000 },
    { id: 'P-2024-003', name: '서해선 복선전철 2공구', status: 'on-track', progress: 77.4, planProgress: 76.2, pm: '이정훈', budget: 98200000000 },
    { id: 'P-2024-004', name: '중앙선 복선전철 안동-영천', status: 'warning', progress: 45.1, planProgress: 49.8, pm: '최수영', budget: 127300000000 },
    { id: 'P-2024-005', name: '호남고속철도 2단계 광주송정-목포', status: 'critical', progress: 22.8, planProgress: 31.5, pm: '정민기', budget: 213600000000 },
    { id: 'P-2024-006', name: '동해선 포항-삼척 전철화', status: 'on-track', progress: 88.3, planProgress: 87.1, pm: '오성철', budget: 67400000000 },
    { id: 'P-2024-007', name: '신안산선 복선전철 1공구', status: 'on-track', progress: 54.6, planProgress: 53.9, pm: '한미래', budget: 185200000000 }
  ],

  /* ====================================================
   * 기성관리 내역
   * ==================================================== */
  giseong: [
    { id: 'G-2026-0301', project: 'GTX-B 1공구', month: '2026-03', contractor: '현대건설(주)', amount: 4850000000, status: '기성확정', submitDate: '2026-03-02', confirmDate: '2026-03-08', payDate: '2026-03-18', isOverdue: false },
    { id: 'G-2026-0302', project: 'GTX-B 1공구', month: '2026-02', contractor: '현대건설(주)', amount: 5120000000, status: '기성지급완료', submitDate: '2026-02-01', confirmDate: '2026-02-07', payDate: '2026-02-17', isOverdue: false },
    { id: 'G-2026-0303', project: '경부고속 대구', month: '2026-03', contractor: '삼성물산(주)', amount: 3280000000, status: '기성신청', submitDate: '2026-03-05', confirmDate: null, payDate: null, isOverdue: false },
    { id: 'G-2026-0304', project: '서해선 2공구', month: '2026-03', contractor: '대우건설(주)', amount: 2140000000, status: '기성확정', submitDate: '2026-03-01', confirmDate: '2026-03-06', payDate: null, isOverdue: false },
    { id: 'G-2026-0305', project: '중앙선 안동-영천', month: '2026-03', contractor: 'GS건설(주)', amount: 1890000000, status: '기성신청', submitDate: '2026-02-28', confirmDate: null, payDate: null, isOverdue: true },
    { id: 'G-2026-0306', project: '호남고속 2단계', month: '2026-03', contractor: '롯데건설(주)', amount: 2560000000, status: '기성신청', submitDate: '2026-03-04', confirmDate: null, payDate: null, isOverdue: false },
    { id: 'G-2026-0307', project: '동해선 전철화', month: '2026-02', contractor: 'SK에코플랜트', amount: 1320000000, status: '기성지급완료', submitDate: '2026-02-03', confirmDate: '2026-02-10', payDate: '2026-02-20', isOverdue: false },
    { id: 'G-2026-0308', project: '신안산선 1공구', month: '2026-03', contractor: '포스코이앤씨', amount: 3750000000, status: '기성확정', submitDate: '2026-03-03', confirmDate: '2026-03-09', payDate: null, isOverdue: false },
    { id: 'G-2026-0309', project: 'GTX-B 1공구', month: '2026-01', contractor: '현대건설(주)', amount: 4970000000, status: '기성지급완료', submitDate: '2026-01-02', confirmDate: '2026-01-09', payDate: '2026-01-19', isOverdue: false }
  ],

  /* ====================================================
   * 설계변경 대장
   * ==================================================== */
  designChanges: [
    { id: 'DC-2026-0041', project: 'GTX-B 1공구', title: '지반조건 변경에 따른 기초공법 변경', type: '공사비증가', origAmount: 284500000000, changeAmount: 8750000000, status: '결재완료', date: '2026-02-20', weeks: 0 },
    { id: 'DC-2026-0040', project: '경부고속 대구', title: '터널 단면 확대 및 방재시설 보강', type: '공사비증가', origAmount: 156800000000, changeAmount: 4120000000, status: '결재중', date: '2026-03-01', weeks: 0 },
    { id: 'DC-2026-0039', project: '서해선 2공구', title: '교량 상부구조 형식 변경', type: '공사비감소', origAmount: 98200000000, changeAmount: -980000000, status: '결재완료', date: '2026-02-15', weeks: 0 },
    { id: 'DC-2026-0038', project: '중앙선 안동-영천', title: '선로 선형 조정으로 인한 토공량 증가', type: '공사비증가', origAmount: 127300000000, changeAmount: 3250000000, status: '검토중', date: '2026-03-05', weeks: 0 },
    { id: 'DC-2026-0037', project: '호남고속 2단계', title: '역사 규모 축소 및 설비 간소화', type: '공사비감소', origAmount: 213600000000, changeAmount: -6800000000, status: '결재중', date: '2026-03-03', weeks: 0 },
    { id: 'DC-2026-0036', project: 'GTX-B 1공구', title: '소음방지시설 추가 설치', type: '공사비증가', origAmount: 284500000000, changeAmount: 1560000000, status: '결재완료', date: '2026-01-28', weeks: 0 },
    { id: 'DC-2026-0035', project: '신안산선 1공구', title: '궤도 노반 보강 공사', type: '공사비증가', origAmount: 185200000000, changeAmount: 2100000000, status: '보완요청', date: '2026-02-25', weeks: 0 }
  ],

  /* ====================================================
   * 사업자료관리 (결재라인 추적)
   * ==================================================== */
  documents: [
    { id: 'DOC-2026-1021', title: '2026년 3월 공정 현황 보고서', project: 'GTX-B 1공구', type: '공정보고', submitDate: '2026-03-05', status: 'in-review', step: 2, totalStep: 4, overdue: false },
    { id: 'DOC-2026-1020', title: '설계변경 검토의견서 (DC-040)', project: '경부고속 대구', type: '설계변경', submitDate: '2026-03-03', status: 'overdue', step: 1, totalStep: 3, overdue: true },
    { id: 'DOC-2026-1019', title: '2월 기성 확인서', project: '서해선 2공구', type: '기성', submitDate: '2026-02-28', status: 'approved', step: 4, totalStep: 4, overdue: false },
    { id: 'DOC-2026-1018', title: '하도급 계약 승인 요청', project: '중앙선 안동-영천', type: '하도급', submitDate: '2026-03-04', status: 'pending', step: 0, totalStep: 3, overdue: false },
    { id: 'DOC-2026-1017', title: '휴일공사 사전승인 신청서', project: '호남고속 2단계', type: '휴일공사', submitDate: '2026-03-06', status: 'in-review', step: 1, totalStep: 3, overdue: false },
    { id: 'DOC-2026-1016', title: '안전관리 이행계획서', project: 'GTX-B 1공구', type: '안전', submitDate: '2026-03-01', status: 'approved', step: 3, totalStep: 3, overdue: false },
    { id: 'DOC-2026-1015', title: '준공도서 제출 계획서', project: '동해선 전철화', type: '준공', submitDate: '2026-03-02', status: 'in-review', step: 2, totalStep: 4, overdue: false },
    { id: 'DOC-2026-1014', title: '감리 결과 보고서 (2월)', project: '신안산선 1공구', type: '감리', submitDate: '2026-03-01', status: 'overdue', step: 1, totalStep: 3, overdue: true }
  ],

  /* ====================================================
   * 공정관리 (P6 연계)
   * ==================================================== */
  wbsItems: [
    { id: 'WBS-001', code: '1.1', name: '토공', planPct: 85.2, actualPct: 82.1, gap: -3.1, status: 'behind', startDate: '2024-03-01', endDate: '2026-06-30' },
    { id: 'WBS-002', code: '1.2', name: '기초공', planPct: 71.4, actualPct: 68.9, gap: -2.5, status: 'behind', startDate: '2024-06-01', endDate: '2026-09-30' },
    { id: 'WBS-003', code: '1.3', name: '터널공', planPct: 48.0, actualPct: 38.7, gap: -9.3, status: 'critical', startDate: '2024-09-01', endDate: '2027-12-31' },
    { id: 'WBS-004', code: '1.4', name: '교량상부공', planPct: 62.3, actualPct: 61.8, gap: -0.5, status: 'on-track', startDate: '2025-01-01', endDate: '2026-12-31' },
    { id: 'WBS-005', code: '2.1', name: '노반정리공', planPct: 34.5, actualPct: 33.2, gap: -1.3, status: 'on-track', startDate: '2025-06-01', endDate: '2027-06-30' },
    { id: 'WBS-006', code: '2.2', name: '궤도공', planPct: 12.0, actualPct: 8.4, gap: -3.6, status: 'behind', startDate: '2026-01-01', endDate: '2028-03-31' },
    { id: 'WBS-007', code: '3.1', name: '전기통신공', planPct: 28.7, actualPct: 27.9, gap: -0.8, status: 'on-track', startDate: '2025-09-01', endDate: '2027-09-30' },
    { id: 'WBS-008', code: '3.2', name: '신호제어공', planPct: 18.3, actualPct: 14.2, gap: -4.1, status: 'behind', startDate: '2026-01-01', endDate: '2028-06-30' }
  ],

  /* ====================================================
   * 하도급 관리
   * ==================================================== */
  subcontracts: [
    { id: 'SC-2024-0156', project: 'GTX-B 1공구', contractor: '현대건설(주)', sub: '강남굴착(주)', work: '터널굴착 및 가설공사', amount: 28500000000, payDeadline: '2026-03-18', payStatus: '지급완료', compliance: '준수' },
    { id: 'SC-2024-0157', project: 'GTX-B 1공구', contractor: '현대건설(주)', sub: '경기콘크리트(주)', work: '콘크리트 타설 전문', amount: 12800000000, payDeadline: '2026-03-15', payStatus: '지급완료', compliance: '준수' },
    { id: 'SC-2024-0158', project: '경부고속 대구', contractor: '삼성물산(주)', sub: '대성철강(주)', work: '철근 가공 및 조립', amount: 8400000000, payDeadline: '2026-03-10', payStatus: '미지급', compliance: '위반' },
    { id: 'SC-2024-0159', project: '서해선 2공구', contractor: '대우건설(주)', sub: '한양도로(주)', work: '도로 및 접속부 공사', amount: 6750000000, payDeadline: '2026-03-22', payStatus: '예정', compliance: '준수' },
    { id: 'SC-2024-0160', project: '중앙선 안동-영천', contractor: 'GS건설(주)', sub: '남부토건(주)', work: '토사 절취 및 성토', amount: 9230000000, payDeadline: '2026-03-19', payStatus: '예정', compliance: '확인중' },
    { id: 'SC-2024-0161', project: '호남고속 2단계', contractor: '롯데건설(주)', sub: '서해교량(주)', work: '교량 가설 공사', amount: 15600000000, payDeadline: '2026-03-25', payStatus: '예정', compliance: '준수' },
    { id: 'SC-2024-0162', project: '신안산선 1공구', contractor: '포스코이앤씨', sub: '금강토건(주)', work: '지하구조물 방수공사', amount: 4280000000, payDeadline: '2026-03-20', payStatus: '미지급', compliance: '위반' }
  ],

  /* ====================================================
   * 민자사업 목록
   * ==================================================== */
  privateSectors: [
    { id: 'PPP-001', name: '서울-문산 고속도로(BTO)', type: 'BTO', phase: '운영', spc: '서울문산고속도로(주)', concessionStart: '2014-08-01', concessionEnd: '2044-07-31', totalBudget: 895000000000 },
    { id: 'PPP-002', name: '인덕원-동탄 복선전철(BTL)', type: 'BTL', phase: '시공', spc: '인덕원동탄철도(주)', concessionStart: '2021-12-01', concessionEnd: '2051-11-30', totalBudget: 623000000000 },
    { id: 'PPP-003', name: '신분당선 연장(BTO)', type: 'BTO', phase: '운영', spc: '경기도민철도(주)', concessionStart: '2016-01-30', concessionEnd: '2046-01-29', totalBudget: 421000000000 }
  ],

  /* ====================================================
   * 준공도서 OCR 목록
   * ==================================================== */
  completionDocs: [
    { id: 'CD-001', title: '토공 준공도면 Vol.1-10', category: '도면', subCategory: '토공', files: 10, ocrStatus: 'confirmed', pincode: 'PIN-8821', completedDate: '2026-02-15' },
    { id: 'CD-002', title: '터널 준공도면 Vol.1-25', category: '도면', subCategory: '터널', files: 25, ocrStatus: 'success', pincode: null, completedDate: '2026-03-01' },
    { id: 'CD-003', title: '교량 구조계산서', category: '계산서', subCategory: '교량', files: 8, ocrStatus: 'loading', pincode: null, completedDate: null },
    { id: 'CD-004', title: '전기통신 시방서', category: '시방서', subCategory: '전기', files: 12, ocrStatus: 'failed', pincode: null, completedDate: null },
    { id: 'CD-005', title: '궤도 준공도면 Vol.1-15', category: '도면', subCategory: '궤도', files: 15, ocrStatus: 'confirmed', pincode: 'PIN-9031', completedDate: '2026-02-20' },
    { id: 'CD-006', title: '신호제어 설비 매뉴얼', category: '매뉴얼', subCategory: '신호', files: 5, ocrStatus: 'success', pincode: null, completedDate: '2026-03-03' },
    { id: 'CD-007', title: '준공 전경 사진첩', category: '사진', subCategory: '현장', files: 150, ocrStatus: 'confirmed', pincode: 'PIN-7742', completedDate: '2026-02-10' }
  ],

  /* ====================================================
   * 코드체계 (CPMS/EPMS)
   * ==================================================== */
  codeSystems: {
    cpms: [
      { code: 'C-001', name: '공종코드', desc: '공사 공종 분류체계', subCount: 48, pinLinked: 42, lastUpdate: '2026-02-20' },
      { code: 'C-002', name: '계약코드', desc: '계약 유형 및 방식', subCount: 12, pinLinked: 12, lastUpdate: '2026-01-15' },
      { code: 'C-003', name: '문서코드', desc: '사업자료 분류체계', subCount: 35, pinLinked: 28, lastUpdate: '2026-03-01' },
      { code: 'C-004', name: '기성코드', desc: '기성 신청 유형', subCount: 8, pinLinked: 8, lastUpdate: '2025-12-10' }
    ],
    epms: [
      { code: 'E-001', name: 'WBS코드', desc: '작업분류체계 (P6 연계)', subCount: 156, pinLinked: 143, lastUpdate: '2026-03-05' },
      { code: 'E-002', name: '자원코드', desc: '인력/장비/자재 분류', subCount: 84, pinLinked: 79, lastUpdate: '2026-02-28' },
      { code: 'E-003', name: '원가코드', desc: '원가 계정과목 체계', subCount: 62, pinLinked: 58, lastUpdate: '2026-02-15' }
    ]
  },

  /* ====================================================
   * 계정/권한 관리
   * ==================================================== */
  accounts: [
    { id: 'U-001', name: '박준혁', dept: '수도권사업처', role: '사업담당자', project: 'GTX-B 1공구', lastLogin: '2026-03-07 09:12', status: 'active' },
    { id: 'U-002', name: '김영수', dept: '호남사업처', role: '사업담당자', project: '경부고속 대구', lastLogin: '2026-03-07 08:47', status: 'active' },
    { id: 'U-003', name: '이정훈', dept: '서해사업처', role: '사업담당자', project: '서해선 2공구', lastLogin: '2026-03-06 17:33', status: 'active' },
    { id: 'U-004', name: '최수영', dept: '중부사업처', role: '감리원', project: '중앙선 안동-영천', lastLogin: '2026-03-07 09:55', status: 'active' },
    { id: 'U-005', name: '정민기', dept: '호남사업처', role: '공단PM', project: '호남고속 2단계', lastLogin: '2026-03-05 14:21', status: 'active' },
    { id: 'U-006', name: '오성철', dept: '동부사업처', role: '사업담당자', project: '동해선 전철화', lastLogin: '2026-03-07 10:08', status: 'active' },
    { id: 'U-007', name: '한미래', dept: '수도권사업처', role: '감리원', project: '신안산선 1공구', lastLogin: '2026-03-06 16:40', status: 'active' },
    { id: 'U-008', name: '윤석준', dept: '시스템관리팀', role: '시스템관리자', project: '전체', lastLogin: '2026-03-07 08:30', status: 'active' },
    { id: 'U-009', name: '강다은', dept: '계약관리팀', role: '계약담당자', project: '전체', lastLogin: '2026-02-28 11:15', status: 'inactive' },
    { id: 'U-010', name: '황태호', dept: '수도권사업처', role: '사업담당자', project: 'GTX-B 1공구', lastLogin: '2026-03-04 09:22', status: 'active' }
  ],

  /* ====================================================
   * 휴일공사 목록
   * ==================================================== */
  holidayWorks: [
    { id: 'HW-2026-041', project: 'GTX-B 1공구', date: '2026-03-15', type: '주말(토)', reason: '콘크리트 타설 연속공정', status: '사전승인', elapsed: 0 },
    { id: 'HW-2026-040', project: '경부고속 대구', date: '2026-03-01', type: '공휴일(삼일절)', reason: '터널 굴착 긴급공정', status: '긴급사후', elapsed: 54 },
    { id: 'HW-2026-039', project: '서해선 2공구', date: '2026-02-29', type: '주말(일)', reason: '교량 상부구조 거치', status: '시행후보고', elapsed: 0 },
    { id: 'HW-2026-038', project: '중앙선 안동-영천', date: '2026-03-22', type: '주말(일)', reason: '지반 그라우팅 연속시공', status: '사전승인대기', elapsed: 0 },
    { id: 'HW-2026-037', project: '호남고속 2단계', date: '2026-02-22', type: '주말(토)', reason: '강우 예보 전 토공 마감', status: '긴급사후', elapsed: 72 }
  ],

  /* ====================================================
   * KPI 요약 (대시보드)
   * ==================================================== */
  kpiSummary: {
    totalProjects: 7,
    criticalProjects: 2,
    behindProjects: 2,
    onTrackProjects: 3,
    pendingApprovals: 8,
    overdueApprovals: 3,
    monthlyGiseong: 24890000000,
    pendingGiseong: 4,
    syncErrorCount: 2
  }
};

// 금액 포맷터
function formatAmount(amount) {
  if (amount >= 100000000) {
    return (amount / 100000000).toFixed(1) + '억원';
  }
  if (amount >= 10000) {
    return (amount / 10000).toFixed(0) + '만원';
  }
  return amount.toLocaleString('ko-KR') + '원';
}

function formatAmountFull(amount) {
  return amount.toLocaleString('ko-KR') + '원';
}

// 날짜 포맷터 (dayjs 사용)
function formatDate(dateStr) {
  if (!dateStr) return '-';
  return dayjs(dateStr).format('YYYY.MM.DD');
}

// 공정 갭 상태
function getGapStatus(gap) {
  if (gap >= -1) return 'on-track';
  if (gap >= -5) return 'behind';
  return 'critical';
}

// 프로젝트 상태 한글
function getStatusLabel(status) {
  const map = { 'on-track': '정상', 'warning': '주의', 'critical': '부진', 'behind': '지연' };
  return map[status] || status;
}
