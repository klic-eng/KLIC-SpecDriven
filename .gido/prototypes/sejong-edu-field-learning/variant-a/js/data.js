/* data.js - 목업 데이터 (현실적인 한국어) */

const MOCK = {

  /* === 현재 사용자 === */
  currentUser: {
    id: 'U-2026-0182',
    name: '이상원',
    school: '세종한솔초등학교',
    role: 'teacher', // teacher | parent | instructor | admin
    department: '교무부',
    phone: '010-****-5678',
    email: 'sangh****@sejong.go.kr',
    avatarInitial: '이',
  },

  /* === 역할 설정 === */
  roles: {
    teacher:    { label: '교직원',  icon: 'ri-user-star-line',    badge: 'role-badge--teacher',    sidebar: 'teacher' },
    parent:     { label: '학부모',  icon: 'ri-parent-line',       badge: 'role-badge--parent',     sidebar: 'parent' },
    instructor: { label: '강사',    icon: 'ri-briefcase-line',    badge: 'role-badge--instructor', sidebar: 'instructor' },
    admin:      { label: '관리자',  icon: 'ri-shield-user-line',  badge: 'role-badge--admin',      sidebar: 'admin' },
  },

  /* === 공지사항 === */
  notices: [
    { id: 1, title: '[필독] 2026년 1학기 수학여행 컨설팅 신청 안내', date: '2026-03-04', author: '교육지원팀', views: 1284, pinned: true, category: '공지' },
    { id: 2, title: '방과후 학교 강사 인력풀 추가 등록 기간 안내 (3.10~3.24)', date: '2026-03-03', author: '방과후팀', views: 672, pinned: true, category: '공지' },
    { id: 3, title: '현장체험학습 안전요원 배치 기준 변경 안내', date: '2026-02-28', author: '안전관리팀', views: 345, pinned: false, category: '안내' },
    { id: 4, title: '2025년 겨울방학 교구 대여 반납 마감 안내', date: '2026-02-20', author: '시설관리팀', views: 201, pinned: false, category: '안내' },
    { id: 5, title: '늘봄학교 돌봄교실 운영 시간 조정 공지', date: '2026-02-17', author: '늘봄팀', views: 890, pinned: false, category: '공지' },
  ],

  /* === 내 신청 현황 === */
  myApplications: [
    { type: 'tour',  label: '수학여행 컨설팅', status: 'processing', statusLabel: '처리중',  date: '2026-03-01', id: 'TR-2026-0047' },
    { type: 'rent',  label: '교구·악기 대여',  status: 'complete',   statusLabel: '대여중',  date: '2026-02-24', id: 'RN-2026-0133' },
    { type: 'care',  label: '돌봄교실 예약',   status: 'pending',    statusLabel: '신청중',  date: '2026-03-05', id: 'CR-2026-0021' },
    { type: 'field', label: '현장체험 인력',   status: 'complete',   statusLabel: '배정완료', date: '2026-02-15', id: 'FP-2026-0009' },
  ],

  /* === 수학여행 신청 목록 === */
  tourApplications: [
    { id: 'TR-2026-0047', school: '세종한솔초등학교',  grade: '6학년',  dest: '경주',   applyDate: '2026-03-01', travelDate: '2026-05-12', students: 142, status: 'processing', statusLabel: '처리중' },
    { id: 'TR-2026-0038', school: '세종아름초등학교',  grade: '5학년',  dest: '전주',   applyDate: '2026-02-26', travelDate: '2026-05-19', students: 128, status: 'processing', statusLabel: '처리중' },
    { id: 'TR-2026-0031', school: '세종다솜중학교',    grade: '2학년',  dest: '제주도', applyDate: '2026-02-20', travelDate: '2026-05-07', students: 210, status: 'complete',   statusLabel: '완료' },
    { id: 'TR-2026-0029', school: '세종고운중학교',    grade: '1학년',  dest: '부산',   applyDate: '2026-02-18', travelDate: '2026-05-14', students: 178, status: 'complete',   statusLabel: '완료' },
    { id: 'TR-2026-0022', school: '세종나성초등학교',  grade: '6학년',  dest: '강릉',   applyDate: '2026-02-10', travelDate: '2026-04-28', students: 96,  status: 'rejected',   statusLabel: '반려' },
    { id: 'TR-2026-0018', school: '세종연봉초등학교',  grade: '5학년',  dest: '경주',   applyDate: '2026-02-05', travelDate: '2026-05-26', students: 112, status: 'pending',    statusLabel: '신청중' },
    { id: 'TR-2026-0014', school: '세종소담초등학교',  grade: '6학년',  dest: '여수',   applyDate: '2026-01-28', travelDate: '2026-04-21', students: 134, status: 'complete',   statusLabel: '완료' },
    { id: 'TR-2026-0009', school: '세종전동초등학교',  grade: '4학년',  dest: '수원',   applyDate: '2026-01-20', travelDate: '2026-04-14', students: 87,  status: 'complete',   statusLabel: '완료' },
  ],

  /* === 수학여행 상세 처리 이력 === */
  tourHistory: {
    'TR-2026-0047': [
      { date: '2026-03-01 10:24', status: '신청', desc: '온라인 신청이 접수되었습니다.', done: true },
      { date: '2026-03-02 14:10', status: '접수 완료', desc: '담당자 배정 및 서류 검토가 시작되었습니다.', done: true },
      { date: '2026-03-04 09:35', status: '컨설팅 진행 중', desc: '여행사 컨설팅 일정이 협의되고 있습니다.', done: false },
      { date: '-', status: '최종 확인', desc: '담당자 최종 확인 후 완료 처리됩니다.', done: false },
    ]
  },

  /* === 강사 인력풀 === */
  instructors: [
    { id: 'IN-001', name: '박지민', field: '미술·창작', subfield: '수채화, 소조', status: 'complete',  statusLabel: '심사완료', regDate: '2026-02-28', days: '화, 목', school: '세종나성초' },
    { id: 'IN-002', name: '김영희', field: '음악',      subfield: '피아노, 기타',  status: 'complete',  statusLabel: '심사완료', regDate: '2026-02-25', days: '월, 수, 금', school: '세종다솜중' },
    { id: 'IN-003', name: '최준혁', field: '체육',      subfield: '배드민턴, 축구', status: 'pending',  statusLabel: '심사대기', regDate: '2026-03-02', days: '화, 금', school: '-' },
    { id: 'IN-004', name: '윤서연', field: '과학·환경', subfield: '실험, 생태교육', status: 'complete', statusLabel: '심사완료', regDate: '2026-02-20', days: '수, 금', school: '세종한솔초' },
    { id: 'IN-005', name: '정대현', field: '영어',      subfield: '회화, 영어독서',  status: 'complete', statusLabel: '심사완료', regDate: '2026-02-18', days: '월, 목', school: '세종아름초' },
    { id: 'IN-006', name: '한미소', field: '수학',      subfield: '사고력, 연산',    status: 'rejected', statusLabel: '반려',     regDate: '2026-02-10', days: '-', school: '-' },
    { id: 'IN-007', name: '이도훈', field: '코딩·SW',   subfield: '스크래치, 파이썬', status: 'pending', statusLabel: '심사대기', regDate: '2026-03-03', days: '수, 금', school: '-' },
    { id: 'IN-008', name: '강하늘', field: '공예',      subfield: '도예, 목공',       status: 'complete', statusLabel: '심사완료', regDate: '2026-02-15', days: '화, 목', school: '세종고운중' },
  ],

  /* === 현장체험 인력풀 === */
  fieldWorkers: {
    safety: [
      { id: 'SF-001', name: '오민준', phone: '010-****-2341', cert: '생활안전지도사 1급', career: '8년', avail: '2026-03-10 ~ 2026-11-30', region: '세종전역' },
      { id: 'SF-002', name: '배성훈', phone: '010-****-6782', cert: '응급처치 2급, 안전교육사', career: '5년', avail: '2026-03-15 ~ 2026-10-31', region: '세종북부' },
      { id: 'SF-003', name: '조은아', phone: '010-****-8913', cert: '생활안전지도사 2급', career: '3년', avail: '2026-03-01 ~ 2026-12-31', region: '세종전역' },
      { id: 'SF-004', name: '류태영', phone: '010-****-4521', cert: '응급처치 1급, CPR', career: '10년', avail: '2026-04-01 ~ 2026-11-30', region: '세종중부' },
      { id: 'SF-005', name: '심나리', phone: '010-****-7134', cert: '생활안전지도사 1급', career: '6년', avail: '2026-03-10 ~ 2026-12-31', region: '세종전역' },
    ],
    support: [
      { id: 'SP-001', name: '문수진', phone: '010-****-3388', cert: '교육봉사 120시간', career: '2년', avail: '2026-03-15 ~ 2026-07-31', region: '세종전역' },
      { id: 'SP-002', name: '홍재훈', phone: '010-****-9901', cert: '사회복지사 2급', career: '4년', avail: '2026-03-01 ~ 2026-12-31', region: '세종남부' },
      { id: 'SP-003', name: '임가연', phone: '010-****-5572', cert: '보육교사 1급', career: '7년', avail: '2026-04-01 ~ 2026-11-30', region: '세종전역' },
      { id: 'SP-004', name: '남도현', phone: '010-****-1147', cert: '청소년지도사 2급', career: '3년', avail: '2026-03-10 ~ 2026-10-31', region: '세종북부' },
      { id: 'SP-005', name: '송지영', phone: '010-****-6623', cert: '사회복지사 1급', career: '9년', avail: '2026-03-01 ~ 2026-12-31', region: '세종전역' },
      { id: 'SP-006', name: '고태민', phone: '010-****-4490', cert: '교육봉사 80시간', career: '1년', avail: '2026-05-01 ~ 2026-08-31', region: '세종중부' },
    ]
  },

  /* === 정보 공개방 === */
  fieldBoard: {
    pre: [
      { id: 'PB-041', title: '[길라잡이] 현장체험학습 사전 신청 절차 매뉴얼 v3.0', author: '관리자', date: '2026-03-01', views: 2134, pinned: true, locked: false },
      { id: 'PB-040', title: '2026년 봄 현장체험학습 인솔 안전 기준 공지', author: '안전관리팀', date: '2026-02-28', views: 876, pinned: true, locked: false },
      { id: 'PB-039', title: '세종시 추천 현장체험 장소 목록 (2026년 상반기)', author: '교육지원팀', date: '2026-02-25', views: 432, pinned: false, locked: false },
      { id: 'PB-038', title: '현장체험학습 학부모 동의서 양식 안내', author: '행정지원팀', date: '2026-02-20', views: 541, pinned: false, locked: false },
      { id: 'PB-037', title: '체험학습 업체 선정 기준 및 계약 절차 안내', author: '구매팀', date: '2026-02-18', views: 288, pinned: false, locked: true },
      { id: 'PB-036', title: '세종호수공원 생태체험 프로그램 안내 (학교 단체)', author: '교육지원팀', date: '2026-02-15', views: 367, pinned: false, locked: false },
    ],
    post: [
      { id: 'AT-028', title: '세종나성초 5학년 국립중앙박물관 체험 후기 (2026.02)', author: '최담임', date: '2026-02-28', views: 214, pinned: false, locked: false },
      { id: 'AT-027', title: '한솔중 2-3반 국립세종수목원 체험 결과보고', author: '이상원', date: '2026-02-24', views: 178, pinned: false, locked: false },
      { id: 'AT-026', title: '다솜초 전학년 목공체험 사후 만족도 조사 결과', author: '행정지원팀', date: '2026-02-20', views: 302, pinned: false, locked: false },
      { id: 'AT-025', title: '아름초 현장체험 후기 사진 공유 (허가받은 이미지)', author: '김담임', date: '2026-02-14', views: 453, pinned: false, locked: false },
      { id: 'AT-024', title: '2025년 하반기 현장체험 결과 종합 보고서', author: '관리자', date: '2026-01-31', views: 1089, pinned: true, locked: true },
    ]
  },

  /* === 교구·악기 재고 === */
  inventory: [
    { id: 'INV-001', name: '바이올린',  icon: '🎻', total: 12, remaining: 3,  category: '악기' },
    { id: 'INV-002', name: '첼로',      icon: '🎻', total: 8,  remaining: 5,  category: '악기' },
    { id: 'INV-003', name: '플루트',    icon: '🎵', total: 10, remaining: 7,  category: '악기' },
    { id: 'INV-004', name: '클라리넷', icon: '🎵', total: 10, remaining: 4,  category: '악기' },
    { id: 'INV-005', name: '타블렛(학습용)', icon: '💻', total: 20, remaining: 12, category: '교구' },
    { id: 'INV-006', name: '과학실험키트', icon: '🔬', total: 15, remaining: 9,  category: '교구' },
    { id: 'INV-007', name: '이젤+캔버스', icon: '🎨', total: 18, remaining: 0,  category: '교구' },
    { id: 'INV-008', name: '드론(교육용)', icon: '🚁', total: 6,  remaining: 2,  category: '교구' },
  ],

  /* === 대여 현황 === */
  rentals: [
    { id: 'RN-2026-0133', school: '세종한솔초등학교',  item: '바이올린',  qty: 3, from: '2026-02-24', to: '2026-03-14', status: 'renting',  statusLabel: '대여중' },
    { id: 'RN-2026-0121', school: '세종아름초등학교',  item: '타블렛(학습용)', qty: 8, from: '2026-02-20', to: '2026-03-10', status: 'renting', statusLabel: '대여중' },
    { id: 'RN-2026-0114', school: '세종다솜중학교',    item: '플루트',    qty: 4, from: '2026-02-15', to: '2026-03-07', status: 'overdue',  statusLabel: '연체' },
    { id: 'RN-2026-0109', school: '세종나성초등학교',  item: '첼로',      qty: 2, from: '2026-02-10', to: '2026-02-28', status: 'returned', statusLabel: '반납완료' },
    { id: 'RN-2026-0097', school: '세종고운중학교',    item: '과학실험키트', qty: 5, from: '2026-02-05', to: '2026-02-20', status: 'returned', statusLabel: '반납완료' },
    { id: 'RN-2026-0088', school: '세종연봉초등학교',  item: '드론(교육용)', qty: 2, from: '2026-01-28', to: '2026-02-14', status: 'returned', statusLabel: '반납완료' },
    { id: 'RN-2026-0075', school: '세종소담초등학교',  item: '클라리넷',  qty: 3, from: '2026-03-05', to: '2026-03-21', status: 'renting',  statusLabel: '대여중' },
  ],

  /* === 돌봄교실 예약 불가 날짜 === */
  careUnavailableDates: [
    '2026-03-01', // 삼일절
    '2026-03-02', // 주말
    '2026-03-08', // 주말
    '2026-03-15', // 주말
    '2026-03-20', // 교원 연수일
    '2026-03-21', // 주말
    '2026-03-22', // 주말
    '2026-03-28', // 주말
    '2026-03-29', // 주말
    '2026-04-01', // 학교 행사
  ],

  /* === 돌봄교실 예약 === */
  careReservations: [
    { id: 'CR-2026-0021', student: '박하준', grade: '2학년', date: '2026-03-11', time: '13:00~15:00', status: 'pending', statusLabel: '신청중' },
    { id: 'CR-2026-0019', student: '이서윤', grade: '1학년', date: '2026-03-10', time: '14:00~16:00', status: 'complete', statusLabel: '완료' },
    { id: 'CR-2026-0015', student: '김도현', grade: '3학년', date: '2026-03-06', time: '13:00~17:00', status: 'complete', statusLabel: '완료' },
  ],

  /* === 관리자 KPI === */
  adminKpi: {
    totalApps:    { value: 847,  label: '총 신청 건수',   icon: 'ri-file-list-3-line', color: '#EBF2FC', iconColor: '#1A5CA8' },
    processing:   { value: 38,   label: '처리 중 건수',   icon: 'ri-loader-4-line',    color: '#FEF3C7', iconColor: '#D97706' },
    todayApprove: { value: 12,   label: '금일 승인 건수', icon: 'ri-check-double-line', color: '#DCFCE7', iconColor: '#15803D' },
    members:      { value: 1243, label: '등록 회원 수',   icon: 'ri-group-line',        color: '#F5F3FF', iconColor: '#7C3AED' },
  },

  /* === 회원 승인 대기 === */
  pendingApprovals: [
    { id: 'U-2026-0243', name: '정수빈', role: '교직원', school: '세종한솔초', applyDate: '2026-03-05', email: 'soobin****@sejong.go.kr' },
    { id: 'U-2026-0242', name: '오지훈', role: '강사',   school: '-',          applyDate: '2026-03-05', email: 'jihoon****@naver.com' },
    { id: 'U-2026-0241', name: '남예린', role: '학부모', school: '세종다솜중', applyDate: '2026-03-04', email: 'yerin****@gmail.com' },
    { id: 'U-2026-0238', name: '백성준', role: '교직원', school: '세종아름초', applyDate: '2026-03-03', email: 'sj****@sejong.go.kr' },
    { id: 'U-2026-0235', name: '전은지', role: '학부모', school: '세종나성초', applyDate: '2026-03-02', email: 'eunji****@kakao.com' },
  ],

  /* === 개인정보 파일 다운로드 이력 === */
  downloadLogs: [
    { id: 'DL-0082', admin: '이관리자', file: '강사인력풀_전체.xlsx',      reason: '업무 처리용',   datetime: '2026-03-05 14:32', ip: '10.1.0.**' },
    { id: 'DL-0081', admin: '김담당자', file: '현장체험_안전요원목록.xlsx', reason: '배치 계획 수립', datetime: '2026-03-04 11:15', ip: '10.1.0.**' },
    { id: 'DL-0080', admin: '이관리자', file: '회원목록_교직원.xlsx',      reason: '연락처 발송',   datetime: '2026-03-03 09:48', ip: '10.1.0.**' },
    { id: 'DL-0079', admin: '박주임',   file: '수학여행신청목록.xlsx',     reason: '현황 보고',     datetime: '2026-03-02 16:05', ip: '10.1.0.**' },
    { id: 'DL-0077', admin: '이관리자', file: '교구대여현황.xlsx',         reason: '재고 점검',     datetime: '2026-03-01 10:20', ip: '10.1.0.**' },
  ],

  /* === 배너 목록 === */
  banners: [
    { id: 'BN-001', title: '2026년 1학기 수학여행 신청 안내', period: '2026-03-01 ~ 2026-03-31', status: 'active',   icon: '🚌' },
    { id: 'BN-002', title: '방과후 강사 모집 공고',            period: '2026-03-10 ~ 2026-03-24', status: 'active',   icon: '📢' },
    { id: 'BN-003', title: '늘봄학교 돌봄교실 운영 안내',      period: '2026-03-01 ~ 2026-06-30', status: 'inactive', icon: '🏫' },
  ],

  /* === 게시판 명칭 === */
  boardNames: [
    { id: 'BD-001', key: 'field_pre',    name: '사전 정보 공개방' },
    { id: 'BD-002', key: 'field_post',   name: '사후 정보 공개방' },
    { id: 'BD-003', key: 'notice',       name: '공지사항' },
    { id: 'BD-004', key: 'instructor',   name: '강사 인력풀 게시판' },
  ],

  /* === 학교 목록 (Tom Select용) === */
  schools: [
    { value: 'HS', label: '세종한솔초등학교' },
    { value: 'AR', label: '세종아름초등학교' },
    { value: 'DS', label: '세종다솜중학교' },
    { value: 'GW', label: '세종고운중학교' },
    { value: 'NS', label: '세종나성초등학교' },
    { value: 'YB', label: '세종연봉초등학교' },
    { value: 'SD', label: '세종소담초등학교' },
    { value: 'JD', label: '세종전동초등학교' },
    { value: 'BR', label: '세종보람중학교' },
    { value: 'SR', label: '세종세종고등학교' },
  ],

  /* === 엑셀 템플릿 미리보기 데이터 === */
  excelPreviewData: [
    { name: '박지민', field: '미술·창작', subfield: '수채화, 소조', days: '화, 목', phone: '010-****-2341', email: 'jimin****@naver.com', career: '8년' },
    { name: '김영희', field: '음악',      subfield: '피아노, 기타',  days: '월, 수, 금', phone: '010-****-5678', email: 'young****@daum.net', career: '5년' },
    { name: '이성호', field: '체육',      subfield: '수영, 요가',    days: '화, 금', phone: '010-****-7890', email: 'sh****@gmail.com', career: '3년' },
  ],
};
